pub mod launcher;
pub mod ludusavi;
pub mod rclone;

use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::AppHandle;
use uuid::Uuid;
use walkdir::WalkDir;

use crate::args;
use crate::config::{self, AppConfig};
use crate::games::Game;
use crate::i18n::{self, Msg};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveLocation {
    pub id: String,
    pub label: String,
    pub path: String,
    pub kind: String,
    pub source: String,
    pub exists: bool,
    pub selected: bool,
    pub file_count: u32,
    pub bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveVersion {
    pub id: String,
    pub game_id: String,
    pub game_name: String,
    pub created_at: String,
    pub label: String,
    pub source: String,
    pub file_count: u32,
    pub bytes: u64,
    pub locations: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
struct VersionIndex {
    schema_version: u32,
    versions: Vec<SaveVersion>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SnapshotRecord {
    version: SaveVersion,
    entries: Vec<SnapshotEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SnapshotEntry {
    location_id: String,
    location_label: String,
    relative: String,
    size: u64,
    sha256: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameSaves {
    pub game_id: String,
    pub game_name: String,
    pub locations: Vec<SaveLocation>,
    pub versions: Vec<SaveVersion>,
    pub manifest_status: String,
    pub manifest_game: Option<String>,
    pub manifest_hint: Option<String>,
    pub proton_prefix: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreReport {
    pub files: u32,
    pub bytes: u64,
    pub version_id: String,
    pub backup_version: Option<SaveVersion>,
    /// Dados do launcher reaplicados nesta máquina, quando houve alguma mudança.
    pub launcher: Option<LauncherOutcome>,
}

/// O que os dados do launcher fizeram ao restaurar em outro computador.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LauncherOutcome {
    pub launcher: String,
    pub shortcut_restored: bool,
    /// Diferenças encontradas e problemas, em texto para o usuário.
    pub notes: Vec<String>,
    /// O que foi ajustado com sucesso.
    pub fixed: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestStatus {
    pub available: bool,
    pub path: String,
    pub game_count: usize,
    pub updated_at: Option<String>,
    pub size: u64,
}

fn data_root(app: &AppHandle) -> Result<PathBuf, String> {
    crate::paths::data_dir(app)
}

pub fn versions_root(app: &AppHandle) -> Result<PathBuf, String> {
    let root = data_root(app)?.join("saves").join("versions");
    fs::create_dir_all(&root).map_err(|error| {
        i18n::t_with(Msg::PathsCreateDirFailed, args![
            "path" => root.display(),
            "error" => error,
        ])
    })?;
    Ok(root)
}

fn index_path(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(data_root(app)?.join("saves").join("index.json"))
}

fn load_index(app: &AppHandle) -> Result<VersionIndex, String> {
    let path = index_path(app)?;
    if !path.exists() {
        return Ok(VersionIndex {
            schema_version: 1,
            versions: Vec::new(),
        });
    }
    let contents = fs::read_to_string(&path)
        .map_err(|error| i18n::t_error(Msg::SavesIndexReadFailed, &error))?;
    serde_json::from_str(&contents).map_err(|error| i18n::t_error(Msg::SavesIndexInvalid, &error))
}

fn save_index(app: &AppHandle, index: &VersionIndex) -> Result<(), String> {
    let path = index_path(app)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            i18n::t_with(Msg::PathsCreateDirFailed, args![
                "path" => parent.display(),
                "error" => error,
            ])
        })?;
    }
    let temp = path.with_extension("json.tmp");
    let contents = serde_json::to_string_pretty(index)
        .map_err(|error| i18n::t_error(Msg::SavesIndexSerializeFailed, &error))?;
    fs::write(&temp, contents).map_err(|error| {
        i18n::t_with(Msg::SavesIndexWriteFailed, args![
            "path" => temp.display(),
            "error" => error,
        ])
    })?;
    if path.exists() {
        fs::remove_file(&path).ok();
    }
    fs::rename(&temp, &path).map_err(|error| {
        i18n::t_with(Msg::SavesIndexSaveFailed, args![
            "path" => path.display(),
            "error" => error,
        ])
    })?;
    Ok(())
}

pub fn list_versions_for(app: &AppHandle, game_id: &str) -> Result<Vec<SaveVersion>, String> {
    let index = load_index(app)?;
    let mut versions: Vec<SaveVersion> = index
        .versions
        .into_iter()
        .filter(|version| version.game_id == game_id)
        .collect();
    versions.sort_by(|left, right| right.created_at.cmp(&left.created_at));
    Ok(versions)
}

fn location_id(path: &Path) -> String {
    let mut hasher = Sha256::new();
    hasher.update(path.to_string_lossy().as_bytes());
    format!("loc-{}", hex::encode(&hasher.finalize()[..8]))
}

fn measure(path: &Path) -> (u32, u64) {
    if path.is_file() {
        return (1, path.metadata().map(|meta| meta.len()).unwrap_or(0));
    }
    let mut files = 0;
    let mut bytes = 0;
    for entry in WalkDir::new(path).follow_links(false).into_iter().flatten() {
        if entry.file_type().is_file() {
            files += 1;
            bytes += entry.metadata().map(|meta| meta.len()).unwrap_or(0);
        }
    }
    (files, bytes)
}

fn location_label(path: &Path) -> String {
    let name = path
        .file_name()
        .map(|value| value.to_string_lossy().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| path.display().to_string());
    if path.is_dir() {
        format!("{name}/")
    } else {
        name
    }
}

pub fn discover_locations(
    app: &AppHandle,
    config: &AppConfig,
    game: &Game,
) -> Result<(Vec<SaveLocation>, Option<String>, String, Option<String>), String> {
    let manifest_path = match config.saves.ludusavi_manifest.as_deref() {
        Some(value) if !value.trim().is_empty() => PathBuf::from(value),
        _ => ludusavi::default_manifest_path(&crate::paths::cache_dir(app)?),
    };
    let context = ludusavi::context_for(game);
    let mut raw: Vec<(String, String)> = Vec::new();
    let mut manifest_game = None;
    let manifest_status;
    let mut manifest_hint: Option<String> = None;
    if manifest_path.exists() {
        match ludusavi::load_manifest_cached(&manifest_path) {
            Ok(manifest) => {
                if let Some((name, patterns)) = manifest.find(&game.name) {
                    manifest_game = Some(name.to_string());
                    raw.extend(
                        patterns
                            .iter()
                            .map(|path| (path.clone(), "ludusavi".to_string())),
                    );
                    manifest_status = i18n::t_with(Msg::SavesManifestStatusGameCount, args![
                        "count" => manifest.game_count(),
                    ]);
                } else {
                    manifest_status = i18n::t(Msg::SavesManifestStatusGameNotFound, &[]);
                    manifest_hint = Some(i18n::t(Msg::SavesManifestStatusAddFolderHint, &[]));
                }
            }
            Err(error) => {
                manifest_status = error;
                manifest_hint = Some(i18n::t(Msg::SavesManifestStatusUpdateHint, &[]));
            }
        }
    } else {
        manifest_status = i18n::t(Msg::SavesManifestStatusNotDownloaded, &[]);
        manifest_hint = Some(i18n::t(Msg::SavesManifestStatusDownloadHint, &[]));
    }
    for path in ludusavi::builtin_locations(game) {
        raw.push((path, "builtin".to_string()));
    }
    if let Some(custom) = config.saves.custom_locations.get(&game.id) {
        for location in custom {
            raw.push((location.path.clone(), "custom".to_string()));
        }
    }
    let mut resolved: Vec<(PathBuf, String, Option<String>)> = Vec::new();
    for (pattern, source) in raw {
        let paths = ludusavi::resolve_paths(game, &[pattern.clone()], &context);
        if paths.is_empty() {
            continue;
        }
        for path in paths {
            let custom_label = config
                .saves
                .custom_locations
                .get(&game.id)
                .and_then(|items| {
                    items
                        .iter()
                        .find(|item| item.path.eq_ignore_ascii_case(&pattern))
                        .map(|item| item.label.clone())
                });
            resolved.push((path, source.clone(), custom_label));
        }
    }
    let mut seen = BTreeMap::<String, SaveLocation>::new();
    for (path, source, custom_label) in resolved {
        let id = location_id(&path);
        if seen.contains_key(&id) {
            continue;
        }
        let (file_count, bytes) = measure(&path);
        let selected = !config
            .saves
            .disabled_locations
            .iter()
            .any(|item| item == &id);
        seen.insert(
            id.clone(),
            SaveLocation {
                id,
                label: custom_label.unwrap_or_else(|| location_label(&path)),
                path: path.display().to_string(),
                kind: if path.is_dir() { "dir" } else { "file" }.to_string(),
                source,
                exists: path.exists(),
                selected,
                file_count,
                bytes,
            },
        );
    }
    let mut locations: Vec<SaveLocation> = seen.into_values().collect();
    locations.sort_by(|left, right| left.label.to_lowercase().cmp(&right.label.to_lowercase()));
    Ok((locations, manifest_game, manifest_status, manifest_hint))
}

pub fn inspect_game(app: &AppHandle, config: &AppConfig, game: &Game) -> Result<GameSaves, String> {
    let (locations, manifest_game, manifest_status, manifest_hint) =
        discover_locations(app, config, game)?;
    Ok(GameSaves {
        game_id: game.id.clone(),
        game_name: game.name.clone(),
        locations,
        versions: list_versions_for(app, &game.id)?,
        manifest_status,
        manifest_game,
        manifest_hint,
        proton_prefix: ludusavi::proton_prefix_for(game).map(|path| path.display().to_string()),
    })
}

fn safe_relative(path: &Path, base: &Path) -> Result<PathBuf, String> {
    let relative = path.strip_prefix(base).map_err(|_| {
        i18n::t_with(Msg::SavesPathOutsideRoot, args![
            "path" => path.display(),
        ])
    })?;
    let mut clean = PathBuf::new();
    for component in relative.components() {
        match component {
            Component::Normal(value) => clean.push(value),
            Component::CurDir => {}
            _ => return Err(i18n::t(Msg::SavesPathInvalid, &[])),
        }
    }
    if clean.as_os_str().is_empty() {
        return Err(i18n::t(Msg::SavesPathEmpty, &[]));
    }
    Ok(clean)
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let mut file = fs::File::open(path).map_err(|error| {
        i18n::t_with(Msg::IoOpenFailed, args![
            "path" => path.display(),
            "error" => error,
        ])
    })?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer).map_err(|error| {
            i18n::t_with(Msg::IoReadError, args![
                "path" => path.display(),
                "error" => error,
            ])
        })?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex::encode(hasher.finalize()))
}

fn new_version_id() -> String {
    format!(
        "{}-{}",
        Utc::now().format("%Y%m%d-%H%M%S"),
        &Uuid::new_v4().simple().to_string()[..6]
    )
}

fn validate_version_id(value: &str) -> Result<(), String> {
    if value.is_empty()
        || value.len() > 64
        || !value.chars().all(|character| {
            character.is_ascii_alphanumeric() || character == '-' || character == '_'
        })
    {
        return Err(i18n::t(Msg::SavesVersionIdInvalid, &[]));
    }
    Ok(())
}

pub fn create_snapshot(
    app: &AppHandle,
    game: &Game,
    config: &AppConfig,
    selected_ids: &[String],
    label: &str,
    source: &str,
) -> Result<SaveVersion, String> {
    if selected_ids.is_empty() {
        return Err(i18n::t(Msg::SavesLocationNoneSelected, &[]));
    }
    let (locations, _, _, _) = discover_locations(app, config, game)?;
    let chosen: Vec<&SaveLocation> = locations
        .iter()
        .filter(|location| selected_ids.iter().any(|id| id == &location.id))
        .collect();
    if chosen.is_empty() {
        return Err(i18n::t(Msg::SavesLocationsGone, &[]));
    }
    let id = new_version_id();
    let version_dir = versions_root(app)?.join(&id);
    let data_dir = version_dir.join("data");
    fs::create_dir_all(&data_dir)
        .map_err(|error| i18n::t_error(Msg::SavesSnapshotCreateFailed, &error))?;
    let location_labels: Vec<String> = chosen.iter().map(|item| item.label.clone()).collect();
    let mut entries = Vec::new();
    let mut total_bytes = 0u64;
    for location in chosen {
        let base = PathBuf::from(&location.path);
        let files: Vec<PathBuf> = if base.is_file() {
            vec![base.clone()]
        } else {
            WalkDir::new(&base)
                .follow_links(false)
                .into_iter()
                .flatten()
                .filter(|entry| entry.file_type().is_file())
                .map(|entry| entry.into_path())
                .collect()
        };
        for file in files {
            let relative = if base.is_file() {
                base.file_name()
                    .map(PathBuf::from)
                    .ok_or_else(|| i18n::t(Msg::SaveFileUnnamed, &[]))?
            } else {
                safe_relative(&file, &base)?
            };
            let destination = data_dir.join(&location.id).join(&relative);
            if let Some(parent) = destination.parent() {
                fs::create_dir_all(parent).map_err(|error| {
                    i18n::t_with(Msg::PathsCreateDirFailed, args![
                        "path" => parent.display(),
                        "error" => error,
                    ])
                })?;
            }
            fs::copy(&file, &destination).map_err(|error| {
                i18n::t_with(Msg::SavesSnapshotCopyFailed, args![
                    "path" => file.display(),
                    "error" => error,
                ])
            })?;
            let size = destination.metadata().map(|meta| meta.len()).unwrap_or(0);
            total_bytes += size;
            entries.push(SnapshotEntry {
                location_id: location.id.clone(),
                location_label: location.label.clone(),
                relative: relative.to_string_lossy().replace('\\', "/"),
                size,
                sha256: sha256_file(&destination)?,
            });
        }
    }
    if entries.is_empty() {
        let _ = fs::remove_dir_all(&version_dir);
        return Err(i18n::t(Msg::SavesSnapshotNoFiles, &[]));
    }
    let version = SaveVersion {
        id: id.clone(),
        game_id: game.id.clone(),
        game_name: game.name.clone(),
        created_at: Utc::now().to_rfc3339(),
        label: if label.trim().is_empty() {
            "Snapshot manual".to_string()
        } else {
            label.trim().to_string()
        },
        source: source.to_string(),
        file_count: entries.len() as u32,
        bytes: total_bytes,
        locations: location_labels,
    };
    let record = SnapshotRecord {
        version: version.clone(),
        entries,
    };
    let contents = serde_json::to_string_pretty(&record)
        .map_err(|error| i18n::t_error(Msg::SavesSnapshotSerializeFailed, &error))?;
    fs::write(version_dir.join("snapshot.json"), contents)
        .map_err(|error| i18n::t_error(Msg::SavesSnapshotWriteFailed, &error))?;
    // Dados do launcher: sem eles o snapshot só serve no computador que o criou.
    let shortcut = crate::steam_shortcuts::shortcut_state_for(app, config, game);
    let manifest = launcher::from_game(game, shortcut.as_ref());
    if let Err(error) = launcher::write(&version_dir, &manifest) {
        log::warn!("Snapshot sem dados de launcher: {error}");
    }
    let mut index = load_index(app)?;
    index.versions.push(version.clone());
    save_index(app, &index)?;
    log::info!(
        "Snapshot {} criado para {} ({} arquivos, {} bytes)",
        version.id,
        game.name,
        version.file_count,
        version.bytes
    );
    // "Backup de todos os saves" pode rodar toda semana: sem limite, as cópias
    // locais crescem para sempre e o disco enche. A nuvem já tem retenção, mas
    // a cópia local não tinha.
    prune_local_versions(app, &game.id, i64::from(config.cloud.keep_versions));
    Ok(version)
}

/// Mantém só as `keep` versões mais recentes deste jogo no disco, apagando as
/// pastas das mais antigas. Erros são registrados, nunca interrompem o snapshot
/// que acabou de ser criado.
fn prune_local_versions(app: &AppHandle, game_id: &str, keep: i64) {
    let keep = keep.clamp(1, 50) as usize;
    let Ok(mut index) = load_index(app) else {
        return;
    };
    let mut mine: Vec<SaveVersion> = index
        .versions
        .iter()
        .filter(|version| version.game_id == game_id)
        .cloned()
        .collect();
    if mine.len() <= keep {
        return;
    }
    mine.sort_by(|left, right| right.created_at.cmp(&left.created_at));
    let expiring: Vec<SaveVersion> = mine.into_iter().skip(keep).collect();
    let Ok(root) = versions_root(app) else {
        return;
    };
    let mut removed = 0;
    for version in &expiring {
        let dir = root.join(&version.id);
        if dir.is_dir() && fs::remove_dir_all(&dir).is_err() {
            // Arquivo travado: mantém no índice para tentar de novo depois.
            continue;
        }
        index.versions.retain(|item| item.id != version.id);
        removed += 1;
    }
    if removed > 0 {
        if let Err(error) = save_index(app, &index) {
            log::warn!("Não foi possível salvar o índice após a limpeza: {error}");
            return;
        }
        log::info!("Limpeza local: {removed} versão(ões) antiga(s) removida(s).");
    }
}

/// Reaplica os dados do launcher guardados na versão: garante o atalho na
/// Steam e corrige o que difere entre este computador e o que criou o save.
fn apply_launcher_data(
    app: &AppHandle,
    config: &AppConfig,
    game: &Game,
    version_id: &str,
) -> Option<LauncherOutcome> {
    let version_dir = versions_root(app).ok()?.join(version_id);
    let manifest = launcher::read(&version_dir)?;
    let mut notes = launcher::differences(&manifest, game);
    let mut fixed = Vec::new();
    let mut shortcut_restored = false;
    if let Some(state) = &manifest.steam {
        match crate::steam_shortcuts::shortcut_state_for(app, config, game) {
            Some(current) if &current == state => {
                notes.push(i18n::t(Msg::SavesLauncherFixUnchanged, &[]));
            }
            _ => {
                let target = game
                    .executable
                    .as_ref()
                    .map(|path| {
                        let normalized = path.replace('/', std::path::MAIN_SEPARATOR_STR);
                        let candidate = PathBuf::from(&normalized);
                        if candidate.is_absolute() {
                            candidate
                        } else {
                            Path::new(&game.install_path).join(candidate)
                        }
                    })
                    .filter(|path| path.is_file())
                    // O caminho gravado em outro computador pode não existir
                    // aqui; nesse caso procura o executável na pasta local.
                    .or_else(|| crate::steam_shortcuts::locate_executable(game));
                match target {
                    Some(executable) => match crate::steam_shortcuts::restore_shortcut(
                        config,
                        state,
                        &executable,
                        &game.install_path,
                    ) {
                        Ok(true) => {
                            shortcut_restored = true;
                            fixed.push(i18n::t_with(Msg::SavesLauncherFixRecreated, args![
                                "game" => state.app_name,
                            ]));
                        }
                        Ok(false) => {}
                        Err(error) => {
                            notes.push(i18n::t_error(Msg::SavesLauncherFixFailed, &error))
                        }
                    },
                    None => notes.push(i18n::t(Msg::SavesLauncherFixNoExecutable, &[])),
                }
            }
        }
    }
    if notes.iter().all(|note| !note.contains("->")) && fixed.is_empty() {
        return None;
    }
    Some(LauncherOutcome {
        launcher: manifest.launcher_label.clone(),
        shortcut_restored,
        notes,
        fixed,
    })
}

fn load_snapshot(app: &AppHandle, version_id: &str) -> Result<SnapshotRecord, String> {
    validate_version_id(version_id)?;
    let path = versions_root(app)?.join(version_id).join("snapshot.json");
    let contents = fs::read_to_string(&path)
        .map_err(|error| i18n::t_error(Msg::SavesVersionReadFailed, &error))?;
    serde_json::from_str(&contents).map_err(|error| i18n::t_error(Msg::SavesSnapshotInvalid, &error))
}

pub fn restore_snapshot(
    app: &AppHandle,
    config: &AppConfig,
    game: &Game,
    version_id: &str,
    location_ids: &[String],
) -> Result<RestoreReport, String> {
    let record = load_snapshot(app, version_id)?;
    if record.version.game_id != game.id {
        return Err(i18n::t(Msg::SavesVersionOtherGame, &[]));
    }
    let (locations, _, _, _) = discover_locations(app, config, game)?;
    let chosen_entries: Vec<&SnapshotEntry> = record
        .entries
        .iter()
        .filter(|entry| {
            location_ids.is_empty() || location_ids.iter().any(|id| id == &entry.location_id)
        })
        .collect();
    if chosen_entries.is_empty() {
        return Err(i18n::t(Msg::SavesVersionNoFiles, &[]));
    }
    let mut backup_version = None;
    if config.saves.backup_before_restore {
        let ids: Vec<String> = chosen_entries
            .iter()
            .map(|entry| entry.location_id.clone())
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect();
        match create_snapshot(
            app,
            game,
            config,
            &ids,
            "Backup antes de restaurar",
            "pre-restore",
        ) {
            Ok(version) => backup_version = Some(version),
            Err(error) => log::warn!("Não foi possível criar o backup antes de restaurar: {error}"),
        }
    }
    let version_dir = versions_root(app)?.join(version_id).join("data");
    let mut files = 0u32;
    let mut bytes = 0u64;
    for entry in chosen_entries {
        let location = locations
            .iter()
            .find(|item| item.id == entry.location_id)
            .ok_or_else(|| {
                i18n::t_with(Msg::SavesLocationMissing, args![
                    "location" => entry.location_label,
                ])
            })?;
        let base = PathBuf::from(&location.path);
        let relative = PathBuf::from(entry.relative.replace('/', std::path::MAIN_SEPARATOR_STR));
        for component in relative.components() {
            if !matches!(component, Component::Normal(_)) {
                return Err(i18n::t(Msg::SavesSnapshotUnsafePath, &[]));
            }
        }
        let destination = if base.is_file() {
            base.clone()
        } else {
            base.join(&relative)
        };
        if !destination.starts_with(&base) {
            return Err(i18n::t(Msg::SavesSnapshotEscape, &[]));
        }
        let source = version_dir.join(&entry.location_id).join(&relative);
        if !source.is_file() {
            return Err(i18n::t_with(Msg::SavesSnapshotFileMissing, args![
                "path" => entry.relative,
            ]));
        }
        if sha256_file(&source)? != entry.sha256 {
            return Err(i18n::t_with(Msg::SavesSnapshotHashInvalid, args![
                "path" => entry.relative,
            ]));
        }
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent).map_err(|error| {
                i18n::t_with(Msg::PathsCreateDirFailed, args![
                    "path" => parent.display(),
                    "error" => error,
                ])
            })?;
        }
        fs::copy(&source, &destination).map_err(|error| {
            i18n::t_with(Msg::SavesRestoreFailed, args![
                "path" => destination.display(),
                "error" => error,
            ])
        })?;
        files += 1;
        bytes += entry.size;
    }
    log::info!(
        "Versão {version_id} restaurada para {} ({files} arquivos)",
        game.name
    );
    let launcher = apply_launcher_data(app, config, game, version_id);
    Ok(RestoreReport {
        files,
        bytes,
        version_id: version_id.to_string(),
        backup_version,
        launcher,
    })
}

pub fn delete_version(app: &AppHandle, version_id: &str) -> Result<(), String> {
    validate_version_id(version_id)?;
    // Se esta era a última versão do jogo, o atalho criado pelo GameSync perde
    // o sentido e é removido da Steam.
    let mut index = load_index(app)?;
    let removing_game = index
        .versions
        .iter()
        .find(|version| version.id == version_id)
        .map(|version| version.game_id.clone())
        .filter(|game_id| {
            !index
                .versions
                .iter()
                .any(|version| &version.game_id == game_id && version.id != version_id)
        });
    let before = index.versions.len();
    index.versions.retain(|version| version.id != version_id);
    if index.versions.len() == before {
        return Err(i18n::t(Msg::SavesVersionNotFound, &[]));
    }
    save_index(app, &index)?;
    let directory = versions_root(app)?.join(version_id);
    if directory.exists() {
        fs::remove_dir_all(&directory)
            .map_err(|error| i18n::t_error(Msg::SavesVersionDeleteFailed, &error))?;
    }
    if let Some(game_id) = removing_game {
        if let Ok(config) = config::load(app) {
            match crate::steam_shortcuts::remove_shortcut_for_game(&config, &game_id) {
                Ok(true) => log::info!("Atalho da Steam removido junto com o último save."),
                Ok(false) => {}
                Err(error) => log::warn!("Não foi possível remover o atalho da Steam: {error}"),
            }
        }
    }
    Ok(())
}

pub fn manifest_status(app: &AppHandle, config: &AppConfig) -> Result<ManifestStatus, String> {
    let path = match config.saves.ludusavi_manifest.as_deref() {
        Some(value) if !value.trim().is_empty() => PathBuf::from(value),
        _ => ludusavi::default_manifest_path(&crate::paths::cache_dir(app)?),
    };
    if !path.exists() {
        return Ok(ManifestStatus {
            available: false,
            path: path.display().to_string(),
            game_count: 0,
            updated_at: None,
            size: 0,
        });
    }
    let metadata = fs::metadata(&path)
        .map_err(|error| i18n::t_error(Msg::ManifestReadFailed, &error))?;
    let updated = metadata
        .modified()
        .ok()
        .map(|time| DateTime::<Utc>::from(time).to_rfc3339());
    let manifest = ludusavi::load_manifest(&path)?;
    Ok(ManifestStatus {
        available: true,
        path: path.display().to_string(),
        game_count: manifest.game_count(),
        updated_at: updated,
        size: metadata.len(),
    })
}

/// Baixa o manifesto quando ainda não existe (ou está inválido), para que a
/// detecção de saves funcione sem nenhuma configuração manual.
pub async fn ensure_manifest(app: &AppHandle, config: &AppConfig) -> Option<String> {
    let path = match config.saves.ludusavi_manifest.as_deref() {
        Some(value) if !value.trim().is_empty() => PathBuf::from(value),
        _ => match crate::paths::cache_dir(app) {
            Ok(cache) => ludusavi::default_manifest_path(&cache),
            Err(_) => return None,
        },
    };
    let temp = path.with_extension("yaml.tmp");
    if !path.exists() && temp.exists() {
        if matches!(ludusavi::load_manifest(&temp), Ok(manifest) if manifest.game_count() > 0) {
            replace_manifest_file(&temp, &path).ok();
        }
    }
    if path.exists() {
        match ludusavi::load_manifest(&path) {
            Ok(manifest) if manifest.game_count() > 0 => {
                return Some(path.display().to_string());
            }
            _ => {}
        }
    }
    match download_manifest(app, config).await {
        Ok(status) => Some(status.path),
        Err(error) => {
            log::warn!("Não foi possível baixar o manifesto Ludusavi: {error}");
            None
        }
    }
}

/// Troca o manifesto antigo pelo novo sem deixar o aplicativo sem manifesto
/// caso a operação falhe no meio do caminho.
fn replace_manifest_file(temp: &Path, target: &Path) -> Result<(), String> {
    if target.exists() {
        let backup = target.with_extension("yaml.old");
        fs::rename(target, &backup)
            .map_err(|error| i18n::t_error(Msg::SavesManifestUpdateFailed, &error))?;
        match fs::rename(temp, target) {
            Ok(()) => {
                fs::remove_file(&backup).ok();
                Ok(())
            }
            Err(error) => {
                fs::rename(&backup, target).ok();
                Err(i18n::t_error(Msg::SavesManifestUpdateFailed, &error))
            }
        }
    } else {
        fs::rename(temp, target)
            .map_err(|error| i18n::t_error(Msg::SavesManifestUpdateFailed, &error))
    }
}

pub async fn download_manifest(
    app: &AppHandle,
    config: &AppConfig,
) -> Result<ManifestStatus, String> {
    let path = match config.saves.ludusavi_manifest.as_deref() {
        Some(value) if !value.trim().is_empty() => PathBuf::from(value),
        _ => ludusavi::default_manifest_path(&crate::paths::cache_dir(app)?),
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            i18n::t_with(Msg::PathsCreateDirFailed, args![
                "path" => parent.display(),
                "error" => error,
            ])
        })?;
    }
    log::info!("Baixando manifesto Ludusavi de {}", ludusavi::MANIFEST_URL);
    let response = reqwest::Client::new()
        .get(ludusavi::MANIFEST_URL)
        .timeout(std::time::Duration::from_secs(90))
        .header(
            "User-Agent",
            "GameSync/1.3.10 (+https://github.com/JonyGOi/GameSync)",
        )
        .send()
        .await
        .map_err(|error| i18n::t_error(Msg::SavesManifestDownloadFailed, &error))?;
    if !response.status().is_success() {
        return Err(format!("HTTP {}", response.status()));
    }
    let bytes = response
        .bytes()
        .await
        .map_err(|error| i18n::t_error(Msg::SavesManifestReadError, &error))?;
    if bytes.len() < 1024 {
        return Err(i18n::t(Msg::SavesManifestIncomplete, &[]));
    }
    let text = std::str::from_utf8(&bytes)
        .map_err(|error| i18n::t_error(Msg::SavesManifestNotUtf8, &error))?;
    ludusavi::Manifest::parse(text)?;
    let temp = path.with_extension("yaml.tmp");
    fs::write(&temp, &bytes)
        .map_err(|error| i18n::t_error(Msg::ManifestWriteFailed, &error))?;
    replace_manifest_file(&temp, &path)?;
    manifest_status(app, config)
}

pub fn add_custom_location(
    app: &AppHandle,
    game_id: &str,
    label: &str,
    path: &str,
) -> Result<AppConfig, String> {
    let candidate = Path::new(path);
    if !candidate.exists() {
        return Err(i18n::t(Msg::SavesLocationMissingPath, &[]));
    }
    let mut config = config::load(app)?;
    let entry = config
        .saves
        .custom_locations
        .entry(game_id.to_string())
        .or_default();
    if entry
        .iter()
        .any(|item| item.path.eq_ignore_ascii_case(path))
    {
        return Err(i18n::t(Msg::SavesLocationAlreadyAdded, &[]));
    }
    entry.push(crate::config::CustomSaveLocation {
        id: Uuid::new_v4().to_string(),
        label: if label.trim().is_empty() {
            location_label(candidate)
        } else {
            label.trim().to_string()
        },
        path: path.to_string(),
        kind: if candidate.is_dir() { "dir" } else { "file" }.to_string(),
    });
    config::save(app, &config)?;
    Ok(config)
}

pub fn remove_custom_location(
    app: &AppHandle,
    game_id: &str,
    path: &str,
) -> Result<AppConfig, String> {
    let mut config = config::load(app)?;
    if let Some(items) = config.saves.custom_locations.get_mut(game_id) {
        items.retain(|item| !item.path.eq_ignore_ascii_case(path));
        if items.is_empty() {
            config.saves.custom_locations.remove(game_id);
        }
    }
    config::save(app, &config)?;
    Ok(config)
}

pub fn set_location_enabled(
    app: &AppHandle,
    location_id: &str,
    enabled: bool,
) -> Result<AppConfig, String> {
    let mut config = config::load(app)?;
    config
        .saves
        .disabled_locations
        .retain(|item| item != location_id);
    if !enabled {
        config
            .saves
            .disabled_locations
            .push(location_id.to_string());
    }
    config::save(app, &config)?;
    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_traversal_paths() {
        let error = safe_relative(Path::new("/tmp/save/../secret"), Path::new("/tmp/save"));
        assert!(error.is_err());
    }

    #[test]
    fn location_ids_are_stable() {
        let first = location_id(Path::new("/home/jony/.local/share/Game"));
        let second = location_id(Path::new("/home/jony/.local/share/Game"));
        assert_eq!(first, second);
        assert!(first.starts_with("loc-"));
    }

    #[test]
    fn rejects_unsafe_version_ids() {
        assert!(validate_version_id("../escape").is_err());
        assert!(validate_version_id("20260101-120000-abcdef").is_ok());
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SavesOverviewEntry {
    pub game_id: String,
    pub locations: usize,
    pub files: usize,
    pub versions: usize,
    pub latest_version: Option<String>,
}

pub fn overview(
    app: &AppHandle,
    config: &AppConfig,
    games: &[Game],
) -> Result<Vec<SavesOverviewEntry>, String> {
    let index = load_index(app)?;
    let mut entries = Vec::new();
    for game in games {
        let (locations, _, _, _) = discover_locations(app, config, game)?;
        let existing: Vec<&SaveLocation> = locations.iter().filter(|item| item.exists).collect();
        let mut versions: Vec<&SaveVersion> = index
            .versions
            .iter()
            .filter(|version| version.game_id == game.id)
            .collect();
        versions.sort_by(|left, right| right.created_at.cmp(&left.created_at));
        if existing.is_empty() && versions.is_empty() {
            continue;
        }
        entries.push(SavesOverviewEntry {
            game_id: game.id.clone(),
            locations: existing.len(),
            files: existing.iter().map(|item| item.file_count as usize).sum(),
            versions: versions.len(),
            latest_version: versions.first().map(|version| version.id.clone()),
        });
    }
    Ok(entries)
}
