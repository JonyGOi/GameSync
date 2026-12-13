use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};

use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;
use walkdir::WalkDir;
use zip::write::SimpleFileOptions;
use zip::{AesMode, CompressionMethod, ZipArchive, ZipWriter};

use crate::args;
use crate::games::Game;
use crate::i18n::{self, Msg};
use crate::saves::{self, SaveLocation};

pub const MAX_ARCHIVE_FILES: usize = 100_000;
pub const MAX_ARCHIVE_BYTES: u64 = 16 * 1024 * 1024 * 1024;
pub const MAX_FILE_BYTES: u64 = 4 * 1024 * 1024 * 1024;
const MANIFEST_NAME: &str = "manifest.json";
const FORMAT: &str = "gamesync-backup";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveManifest {
    pub format: String,
    pub version: u32,
    pub created_at: String,
    pub app_version: String,
    pub encrypted: bool,
    pub games: Vec<ArchiveGame>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveGame {
    pub id: String,
    pub name: String,
    pub launcher: String,
    pub locations: Vec<ArchiveLocation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveLocation {
    pub id: String,
    pub label: String,
    pub original_path: String,
    pub kind: String,
    pub source: String,
    pub files: Vec<ArchiveFile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveFile {
    pub archive_path: String,
    pub relative: String,
    pub size: u64,
    pub sha256: String,
}

pub struct ArchiveSourceGame {
    pub id: String,
    pub name: String,
    pub launcher: String,
    pub locations: Vec<ArchiveSourceLocation>,
}

pub struct ArchiveSourceLocation {
    pub id: String,
    pub label: String,
    pub original_path: String,
    pub kind: String,
    pub source: String,
    pub path: PathBuf,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveExportReport {
    pub path: String,
    pub games: usize,
    pub locations: usize,
    pub files: usize,
    pub bytes: u64,
    pub encrypted: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveImportReport {
    pub games: usize,
    pub locations: usize,
    pub files: usize,
    pub bytes: u64,
    pub backups: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchivePreview {
    pub path: String,
    pub created_at: String,
    pub encrypted: bool,
    pub games: Vec<ArchiveGamePreview>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveGamePreview {
    pub id: String,
    pub name: String,
    pub launcher: String,
    pub installed: bool,
    pub locations: Vec<ArchiveLocationPreview>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveLocationPreview {
    pub key: String,
    pub id: String,
    pub label: String,
    pub original_path: String,
    pub target_path: Option<String>,
    pub file_count: usize,
    pub bytes: u64,
}

fn slug(value: &str) -> String {
    let mut result = String::new();
    for character in value.chars() {
        if character.is_ascii_alphanumeric() {
            result.push(character.to_ascii_lowercase());
        } else if matches!(character, '-' | '_') {
            result.push(character);
        } else if !result.ends_with('-') {
            result.push('-');
        }
    }
    let trimmed = result.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "item".to_string()
    } else {
        trimmed
    }
}

pub fn entry_key(game_id: &str, location_id: &str) -> String {
    format!("{game_id}::{location_id}")
}

fn safe_relative(value: &str) -> Result<PathBuf, String> {
    if value.trim().is_empty() {
        return Err(i18n::t(Msg::ArchivePathEmpty, &[]));
    }
    let path = Path::new(value);
    if path.is_absolute() {
        return Err(i18n::t(Msg::ArchivePathAbsolute, &[]));
    }
    let mut result = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(part) if !part.is_empty() => result.push(part),
            Component::CurDir => {}
            _ => return Err(i18n::t(Msg::ArchivePathTraversal, &[])),
        }
    }
    if result.as_os_str().is_empty() {
        return Err(i18n::t(Msg::ArchivePathEmpty, &[]));
    }
    Ok(result)
}

fn relative_to(file: &Path, base: &Path) -> Result<PathBuf, String> {
    if base.is_file() {
        return file
            .file_name()
            .map(PathBuf::from)
            .ok_or_else(|| i18n::t(Msg::SaveFileUnnamed, &[]));
    }
    file.strip_prefix(base)
        .map(PathBuf::from)
        .map_err(|_| i18n::t(Msg::ArchiveSaveOutsideFolder, &[]))
}

fn collect_files(base: &Path) -> Vec<PathBuf> {
    if base.is_file() {
        return vec![base.to_path_buf()];
    }
    WalkDir::new(base)
        .follow_links(false)
        .into_iter()
        .flatten()
        .filter(|entry| entry.file_type().is_file())
        .map(|entry| entry.into_path())
        .collect()
}

fn file_options<'a>(password: Option<&'a str>) -> zip::write::FileOptions<'a, 'static, ()> {
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .large_file(true);
    match password {
        Some(value) if !value.is_empty() => options.with_aes_encryption(AesMode::Aes256, value),
        _ => options,
    }
}

fn hash_reader(
    reader: &mut dyn Read,
    writer: &mut dyn Write,
    limit: u64,
) -> Result<(u64, String), String> {
    let mut hasher = Sha256::new();
    let mut total = 0u64;
    let mut buffer = vec![0u8; 128 * 1024];
    loop {
        let read = reader
            .read(&mut buffer)
            .map_err(|error| i18n::t_error(Msg::ArchiveFileReadFailed, &error))?;
        if read == 0 {
            break;
        }
        total += read as u64;
        if total > limit {
            return Err(i18n::t(Msg::ArchiveFileLimit, &[]));
        }
        hasher.update(&buffer[..read]);
        writer
            .write_all(&buffer[..read])
            .map_err(|error| i18n::t_error(Msg::ArchiveWriteFailed, &error))?;
    }
    Ok((total, hex::encode(hasher.finalize())))
}

pub fn export_archive_to(
    destination: &Path,
    sources: &[ArchiveSourceGame],
    password: Option<&str>,
) -> Result<ArchiveExportReport, String> {
    if sources.is_empty() {
        return Err(i18n::t(Msg::ArchiveExportNoGames, &[]));
    }
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            i18n::t_with(Msg::PathsCreateDirFailed, args![
                "path" => parent.display(),
                "error" => error,
            ])
        })?;
    }
    let temporary = destination.with_extension(format!("zip.tmp-{}", Uuid::new_v4()));
    let result = write_archive(&temporary, sources, password);
    match result {
        Ok(mut report) => {
            if destination.exists() {
                let _ = fs::remove_file(destination);
            }
            fs::rename(&temporary, destination)
                .map_err(|error| i18n::t_error(Msg::ArchiveZipFinishFailed, &error))?;
            report.path = destination.display().to_string();
            Ok(report)
        }
        Err(error) => {
            let _ = fs::remove_file(&temporary);
            let _ = fs::remove_file(destination);
            Err(error)
        }
    }
}

fn write_archive(
    destination: &Path,
    sources: &[ArchiveSourceGame],
    password: Option<&str>,
) -> Result<ArchiveExportReport, String> {
    let file = File::create(destination)
        .map_err(|error| i18n::t_error(Msg::ArchiveZipCreateFailed, &error))?;
    let mut zip = ZipWriter::new(file);
    let options = file_options(password);
    let mut games = Vec::new();
    let mut used_paths = BTreeSet::new();
    let mut total_files = 0usize;
    let mut total_bytes = 0u64;
    let mut total_locations = 0usize;

    for source in sources {
        let mut locations = Vec::new();
        for location in &source.locations {
            if !location.path.exists() {
                continue;
            }
            let files = collect_files(&location.path);
            if files.is_empty() {
                continue;
            }
            let mut archive_files = Vec::new();
            for file_path in files {
                if total_files >= MAX_ARCHIVE_FILES {
                    return Err(i18n::t(Msg::ArchiveFilesLimit, &[]));
                }
                let relative = relative_to(&file_path, &location.path)?;
                let relative_text = relative.to_string_lossy().replace('\\', "/");
                safe_relative(&relative_text)?;
                let archive_path = format!(
                    "files/{}/{}/{}",
                    slug(&source.id),
                    slug(&location.id),
                    relative_text
                );
                if !used_paths.insert(archive_path.clone()) {
                    continue;
                }
                let metadata = fs::metadata(&file_path).map_err(|error| {
                    i18n::t_with(Msg::IoReadFailed, args![
                        "path" => file_path.display(),
                        "error" => error,
                    ])
                })?;
                if metadata.len() > MAX_FILE_BYTES {
                    return Err(i18n::t_with(Msg::ArchiveFileTooBig, args![
                        "path" => file_path.display(),
                    ]));
                }
                zip.start_file(&archive_path, options).map_err(|error| {
                    i18n::t_with(Msg::ArchiveZipAddFailed, args![
                        "entry" => archive_path,
                        "error" => error,
                    ])
                })?;
                let mut input = File::open(&file_path).map_err(|error| {
                    i18n::t_with(Msg::IoOpenFailed, args![
                        "path" => file_path.display(),
                        "error" => error,
                    ])
                })?;
                let (size, sha256) = hash_reader(&mut input, &mut zip, MAX_FILE_BYTES)?;
                total_bytes = total_bytes.saturating_add(size);
                if total_bytes > MAX_ARCHIVE_BYTES {
                    return Err(i18n::t(Msg::ArchiveTotalLimit, &[]));
                }
                total_files += 1;
                archive_files.push(ArchiveFile {
                    archive_path,
                    relative: relative_text,
                    size,
                    sha256,
                });
            }
            if archive_files.is_empty() {
                continue;
            }
            total_locations += 1;
            locations.push(ArchiveLocation {
                id: location.id.clone(),
                label: location.label.clone(),
                original_path: location.original_path.clone(),
                kind: location.kind.clone(),
                source: location.source.clone(),
                files: archive_files,
            });
        }
        if !locations.is_empty() {
            games.push(ArchiveGame {
                id: source.id.clone(),
                name: source.name.clone(),
                launcher: source.launcher.clone(),
                locations,
            });
        }
    }

    if games.is_empty() {
        return Err(i18n::t(Msg::ArchiveExportNoFiles, &[]));
    }

    let manifest = ArchiveManifest {
        format: FORMAT.to_string(),
        version: 1,
        created_at: Utc::now().to_rfc3339(),
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        encrypted: password.map(|value| !value.is_empty()).unwrap_or(false),
        games,
    };
    let contents = serde_json::to_vec_pretty(&manifest)
        .map_err(|error| i18n::t_error(Msg::ArchiveManifestCreateFailed, &error))?;
    zip.start_file(MANIFEST_NAME, options)
        .map_err(|error| i18n::t_error(Msg::ManifestWriteFailed, &error))?;
    zip.write_all(&contents)
        .map_err(|error| i18n::t_error(Msg::ManifestWriteFailed, &error))?;
    zip.finish()
        .map_err(|error| i18n::t_error(Msg::ArchiveZipFinishFailed, &error))?;

    Ok(ArchiveExportReport {
        path: destination.display().to_string(),
        games: manifest.games.len(),
        locations: total_locations,
        files: total_files,
        bytes: total_bytes,
        encrypted: manifest.encrypted,
    })
}

fn zip_error(error: zip::result::ZipError) -> String {
    match error {
        zip::result::ZipError::InvalidPassword => i18n::t(Msg::ArchivePasswordIncorrect, &[]),
        zip::result::ZipError::UnsupportedArchive(message) => {
            if message.contains("Password") {
                i18n::t(Msg::ArchivePasswordRequired, &[])
            } else {
                i18n::t(Msg::ArchiveZipUnsupported, &[("message", &message)])
            }
        }
        zip::result::ZipError::FileNotFound => i18n::t(Msg::ArchiveManifestMissing, &[]),
        other => i18n::t_error(Msg::ArchiveZipCorrupted, &other),
    }
}

pub fn read_archive_manifest(
    path: &Path,
    password: Option<&str>,
) -> Result<ArchiveManifest, String> {
    let file = File::open(path).map_err(|error| {
        i18n::t_with(Msg::IoOpenFailed, args![
            "path" => path.display(),
            "error" => error,
        ])
    })?;
    let mut archive = ZipArchive::new(file).map_err(zip_error)?;
    let password = password.unwrap_or("");
    let mut entry = archive
        .by_name_decrypt(MANIFEST_NAME, password.as_bytes())
        .map_err(zip_error)?;
    if entry.size() > 16 * 1024 * 1024 {
        return Err(i18n::t(Msg::ArchiveManifestTooLarge, &[]));
    }
    let mut contents = Vec::new();
    (&mut entry)
        .take(16 * 1024 * 1024 + 1)
        .read_to_end(&mut contents)
        .map_err(|error| i18n::t_error(Msg::ManifestReadFailed, &error))?;
    if contents.len() > 16 * 1024 * 1024 {
        return Err(i18n::t(Msg::ArchiveManifestTooLarge, &[]));
    }
    let manifest: ArchiveManifest = serde_json::from_slice(&contents)
        .map_err(|error| i18n::t_error(Msg::ArchiveImportManifestInvalid, &error))?;
    if manifest.format != FORMAT {
        return Err(i18n::t(Msg::ArchiveFormatUnknown, &[]));
    }
    if manifest.version > 1 {
        return Err(i18n::t(Msg::ArchiveVersionTooNew, &[]));
    }
    Ok(manifest)
}

pub fn resolve_target(
    game: &Game,
    location: &ArchiveLocation,
    discovered: &[SaveLocation],
) -> Option<PathBuf> {
    if let Some(current) = discovered
        .iter()
        .find(|item| item.id == location.id || item.label.eq_ignore_ascii_case(&location.label))
    {
        return Some(PathBuf::from(&current.path));
    }
    if let Some(prefix) = saves::ludusavi::proton_prefix_for(game) {
        if prefix.exists() {
            if let Ok(mapped) =
                saves::ludusavi::map_windows_to_proton(Path::new(&location.original_path), &prefix)
            {
                return Some(mapped);
            }
        }
    }
    None
}

pub fn preview(
    archive_path: &Path,
    manifest: &ArchiveManifest,
    games: &[Game],
    config: &crate::config::AppConfig,
    app: &tauri::AppHandle,
) -> Result<ArchivePreview, String> {
    let mut preview_games = Vec::new();
    for archive_game in &manifest.games {
        let game = games.iter().find(|item| item.id == archive_game.id);
        let discovered = match game {
            Some(game) => saves::discover_locations(app, config, game)
                .map(|(locations, _, _, _)| locations)
                .unwrap_or_default(),
            None => Vec::new(),
        };
        let mut locations = Vec::new();
        for location in &archive_game.locations {
            let target = game.and_then(|game| resolve_target(game, location, &discovered));
            locations.push(ArchiveLocationPreview {
                key: entry_key(&archive_game.id, &location.id),
                id: location.id.clone(),
                label: location.label.clone(),
                original_path: location.original_path.clone(),
                target_path: target.map(|path| path.display().to_string()),
                file_count: location.files.len(),
                bytes: location.files.iter().map(|file| file.size).sum(),
            });
        }
        preview_games.push(ArchiveGamePreview {
            id: archive_game.id.clone(),
            name: archive_game.name.clone(),
            launcher: archive_game.launcher.clone(),
            installed: game.is_some(),
            locations,
        });
    }
    Ok(ArchivePreview {
        path: archive_path.display().to_string(),
        created_at: manifest.created_at.clone(),
        encrypted: manifest.encrypted,
        games: preview_games,
    })
}

#[derive(Debug, Default)]
pub struct ImportStats {
    pub games: usize,
    pub locations: usize,
    pub files: usize,
    pub bytes: u64,
}

pub fn import_archive(
    archive_path: &Path,
    password: Option<&str>,
    manifest: &ArchiveManifest,
    selected: &BTreeSet<String>,
    targets: &BTreeMap<String, PathBuf>,
    staging_root: &Path,
) -> Result<ImportStats, String> {
    if selected.is_empty() {
        return Err(i18n::t(Msg::ArchiveSelectNone, &[]));
    }
    let mut file_count = 0usize;
    let mut total_bytes = 0u64;
    for game in &manifest.games {
        for location in &game.locations {
            let key = entry_key(&game.id, &location.id);
            if !selected.contains(&key) {
                continue;
            }
            file_count += location.files.len();
            total_bytes = total_bytes
                .saturating_add(location.files.iter().map(|file| file.size).sum::<u64>());
        }
    }
    if file_count > MAX_ARCHIVE_FILES {
        return Err(i18n::t(Msg::ArchiveFilesLimit, &[]));
    }
    if total_bytes > MAX_ARCHIVE_BYTES {
        return Err(i18n::t(Msg::ArchiveTotalSafetyLimit, &[]));
    }
    if staging_root.exists() {
        let _ = fs::remove_dir_all(staging_root);
    }
    fs::create_dir_all(staging_root)
        .map_err(|error| i18n::t_error(Msg::ArchiveRestorePrepareFailed, &error))?;

    let file = File::open(archive_path).map_err(|error| {
        i18n::t_with(Msg::IoOpenFailed, args![
            "path" => archive_path.display(),
            "error" => error,
        ])
    })?;
    let mut archive = ZipArchive::new(file).map_err(zip_error)?;
    let password = password.unwrap_or("");
    let mut stats = ImportStats::default();
    let mut extraction_index = 0usize;

    for game in &manifest.games {
        let mut restored_game = false;
        for location in &game.locations {
            let key = entry_key(&game.id, &location.id);
            if !selected.contains(&key) {
                continue;
            }
            let target = targets.get(&key).cloned().ok_or_else(|| {
                i18n::t_with(Msg::ArchiveRestoreGameMissing, args![
                    "game" => game.name,
                ])
            })?;
            extraction_index += 1;
            let staging = staging_root.join(format!("loc-{extraction_index}"));
            fs::create_dir_all(&staging).map_err(|error| {
                i18n::t_with(Msg::ArchiveStagingPrepareFailed, args![
                    "path" => staging.display(),
                    "error" => error,
                ])
            })?;
            for archived in &location.files {
                if archived.size > MAX_FILE_BYTES {
                    return Err(i18n::t(Msg::ArchiveEntryLimit, &[]));
                }
                let relative = safe_relative(&archived.relative)?;
                let destination = staging.join(&relative);
                if let Some(parent) = destination.parent() {
                    fs::create_dir_all(parent).map_err(|error| {
                        i18n::t_with(Msg::PathsCreateDirFailed, args![
                            "path" => parent.display(),
                            "error" => error,
                        ])
                    })?;
                }
                let mut entry = archive
                    .by_name_decrypt(&archived.archive_path, password.as_bytes())
                    .map_err(|error| {
                        i18n::t_with(Msg::ArchiveEntryCorrupted, args![
                            "path" => archived.relative,
                            "error" => zip_error(error),
                        ])
                    })?;
                if entry.size() != archived.size {
                    return Err(i18n::t_with(Msg::ArchiveEntrySizeMismatch, args![
                        "path" => archived.relative,
                    ]));
                }
                let mut output = File::create(&destination).map_err(|error| {
                    i18n::t_with(Msg::IoWriteFailed, args![
                        "path" => destination.display(),
                        "error" => error,
                    ])
                })?;
                let mut hasher = Sha256::new();
                let mut written = 0u64;
                let mut buffer = vec![0u8; 128 * 1024];
                loop {
                    let read = entry.read(&mut buffer).map_err(|error| {
                        i18n::t_with(Msg::ArchiveExtractFailed, args![
                            "path" => archived.relative,
                            "error" => error,
                        ])
                    })?;
                    if read == 0 {
                        break;
                    }
                    written += read as u64;
                    if written > archived.size {
                        return Err(i18n::t_with(Msg::ArchiveEntryTooBig, args![
                            "path" => archived.relative,
                        ]));
                    }
                    hasher.update(&buffer[..read]);
                    output.write_all(&buffer[..read]).map_err(|error| {
                        i18n::t_with(Msg::IoWriteFailed, args![
                            "path" => destination.display(),
                            "error" => error,
                        ])
                    })?;
                }
                output.flush().map_err(|error| {
                    i18n::t_with(Msg::IoWriteFailed, args![
                        "path" => destination.display(),
                        "error" => error,
                    ])
                })?;
                if written != archived.size {
                    return Err(i18n::t_with(Msg::ArchiveEntryTruncated, args![
                        "path" => archived.relative,
                    ]));
                }
                let digest = hex::encode(hasher.finalize());
                if !digest.eq_ignore_ascii_case(&archived.sha256) {
                    return Err(i18n::t_with(Msg::ArchiveIntegrityFailed, args![
                        "path" => archived.relative,
                    ]));
                }
            }
            apply_staged(location, &staging, &target)?;
            stats.files += location.files.len();
            stats.bytes = stats
                .bytes
                .saturating_add(location.files.iter().map(|file| file.size).sum::<u64>());
            stats.locations += 1;
            restored_game = true;
        }
        if restored_game {
            stats.games += 1;
        }
    }
    let _ = fs::remove_dir_all(staging_root);
    Ok(stats)
}

fn apply_staged(location: &ArchiveLocation, staging: &Path, target: &Path) -> Result<(), String> {
    if location.kind == "file" {
        let relative = location
            .files
            .first()
            .map(|file| file.relative.as_str())
            .ok_or_else(|| i18n::t(Msg::ArchiveLocationEmpty, &[]))?;
        let source = staging.join(safe_relative(relative)?);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|error| {
                i18n::t_with(Msg::PathsCreateDirFailed, args![
                    "path" => parent.display(),
                    "error" => error,
                ])
            })?;
        }
        fs::copy(&source, target).map_err(|error| {
            i18n::t_with(Msg::ArchiveRestoreFailed, args![
                "path" => target.display(),
                "error" => error,
            ])
        })?;
        return Ok(());
    }
    fs::create_dir_all(target).map_err(|error| {
        i18n::t_with(Msg::PathsCreateDirFailed, args![
            "path" => target.display(),
            "error" => error,
        ])
    })?;
    for entry in WalkDir::new(staging)
        .follow_links(false)
        .into_iter()
        .flatten()
        .filter(|entry| entry.file_type().is_file())
    {
        let relative = entry
            .path()
            .strip_prefix(staging)
            .map_err(|_| i18n::t(Msg::ArchiveExtractPathInvalid, &[]))?;
        let destination = target.join(relative);
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent).map_err(|error| {
                i18n::t_with(Msg::PathsCreateDirFailed, args![
                    "path" => parent.display(),
                    "error" => error,
                ])
            })?;
        }
        fs::copy(entry.path(), &destination).map_err(|error| {
            i18n::t_with(Msg::ArchiveRestoreFailed, args![
                "path" => destination.display(),
                "error" => error,
            ])
        })?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source_game(root: &Path) -> (ArchiveSourceGame, PathBuf) {
        let saves = root.join("saves");
        fs::create_dir_all(saves.join("slot1")).unwrap();
        fs::write(saves.join("profile.sav"), b"profile-data").unwrap();
        fs::write(saves.join("slot1").join("save.bin"), b"slot-data").unwrap();
        let game = ArchiveSourceGame {
            id: "steam-42".to_string(),
            name: "Test Game".to_string(),
            launcher: "steam".to_string(),
            locations: vec![ArchiveSourceLocation {
                id: "loc-abc".to_string(),
                label: "Test Game/saves".to_string(),
                original_path: saves.display().to_string(),
                kind: "dir".to_string(),
                source: "ludusavi".to_string(),
                path: saves.clone(),
            }],
        };
        (game, saves)
    }

    #[test]
    fn archive_round_trip_restores_files() {
        let temp = tempfile::tempdir().unwrap();
        let (source, _) = source_game(temp.path());
        let archive = temp.path().join("backup.zip");
        let report = export_archive_to(&archive, &[source], None).unwrap();
        assert_eq!(report.files, 2);
        let manifest = read_archive_manifest(&archive, None).unwrap();
        assert_eq!(manifest.format, FORMAT);
        assert_eq!(manifest.games.len(), 1);
        let target = temp.path().join("restored");
        let key = entry_key(&manifest.games[0].id, &manifest.games[0].locations[0].id);
        let targets = BTreeMap::from([(key.clone(), target.clone())]);
        let stats = import_archive(
            &archive,
            None,
            &manifest,
            &BTreeSet::from([key]),
            &targets,
            &temp.path().join("staging"),
        )
        .unwrap();
        assert_eq!(stats.files, 2);
        assert_eq!(
            fs::read(target.join("profile.sav")).unwrap(),
            b"profile-data"
        );
        assert_eq!(
            fs::read(target.join("slot1").join("save.bin")).unwrap(),
            b"slot-data"
        );
    }

    #[test]
    fn wrong_password_is_reported_in_portuguese() {
        let temp = tempfile::tempdir().unwrap();
        let (source, _) = source_game(temp.path());
        let archive = temp.path().join("secret.zip");
        export_archive_to(&archive, &[source], Some("senha-forte")).unwrap();
        let error = read_archive_manifest(&archive, Some("senha-errada")).unwrap_err();
        // A mensagem vem do catÃ¡logo (o texto muda com o idioma escolhido).
        let expected = i18n::t(Msg::ArchivePasswordIncorrect, &[]);
        assert_eq!(error, expected, "{error}");
        assert!(read_archive_manifest(&archive, Some("senha-forte")).is_ok());
    }

    #[test]
    fn traversal_paths_are_rejected() {
        assert!(safe_relative("../evil.txt").is_err());
        assert!(safe_relative("folder/../../evil.txt").is_err());
        assert!(safe_relative("/absolute").is_err());
        assert!(safe_relative("slot/save.bin").is_ok());
    }

    #[test]
    fn corrupted_hash_aborts_restore() {
        let temp = tempfile::tempdir().unwrap();
        let (source, _) = source_game(temp.path());
        let archive = temp.path().join("backup.zip");
        export_archive_to(&archive, &[source], None).unwrap();
        let mut manifest = read_archive_manifest(&archive, None).unwrap();
        manifest.games[0].locations[0].files[0].sha256 = "0".repeat(64);
        rewrite_with_manifest(&archive, &manifest, temp.path());
        let key = entry_key(&manifest.games[0].id, &manifest.games[0].locations[0].id);
        let target = temp.path().join("restore");
        let error = import_archive(
            &archive,
            None,
            &manifest,
            &BTreeSet::from([key.clone()]),
            &BTreeMap::from([(key, target)]),
            &temp.path().join("staging"),
        )
        .unwrap_err();
        let expected = i18n::t_with(
            Msg::ArchiveIntegrityFailed,
            args!["path" => manifest.games[0].locations[0].files[0].relative],
        );
        assert_eq!(error, expected, "{error}");
    }

    #[test]
    fn selective_restore_only_touches_selected_location() {
        let temp = tempfile::tempdir().unwrap();
        let (mut source, _) = source_game(temp.path());
        let extra = temp.path().join("extra");
        fs::create_dir_all(&extra).unwrap();
        fs::write(extra.join("extra.sav"), b"extra").unwrap();
        source.locations.push(ArchiveSourceLocation {
            id: "loc-extra".to_string(),
            label: "Extra".to_string(),
            original_path: extra.display().to_string(),
            kind: "dir".to_string(),
            source: "custom".to_string(),
            path: extra,
        });
        let archive = temp.path().join("selective.zip");
        export_archive_to(&archive, &[source], None).unwrap();
        let manifest = read_archive_manifest(&archive, None).unwrap();
        let chosen = &manifest.games[0].locations[0];
        let key = entry_key(&manifest.games[0].id, &chosen.id);
        let target = temp.path().join("only-first");
        let skipped = temp.path().join("must-not-exist");
        let targets = BTreeMap::from([(key.clone(), target.clone())]);
        let stats = import_archive(
            &archive,
            None,
            &manifest,
            &BTreeSet::from([key]),
            &targets,
            &temp.path().join("staging-selective"),
        )
        .unwrap();
        assert_eq!(stats.locations, 1);
        assert!(target.join("profile.sav").exists());
        assert!(!skipped.exists());
    }

    #[test]
    fn manifest_rejects_foreign_zip() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("foreign.zip");
        let file = File::create(&path).unwrap();
        let mut zip = ZipWriter::new(file);
        zip.start_file("hello.txt", SimpleFileOptions::default())
            .unwrap();
        zip.write_all(b"hello").unwrap();
        zip.finish().unwrap();
        let error = read_archive_manifest(&path, None).unwrap_err();
        assert!(error.contains("manifest"), "{error}");
    }

    fn rewrite_with_manifest(path: &Path, manifest: &ArchiveManifest, root: &Path) {
        let replacement = root.join("replacement.zip");
        let input = File::open(path).unwrap();
        let mut archive = ZipArchive::new(input).unwrap();
        let output = File::create(&replacement).unwrap();
        let mut writer = ZipWriter::new(output);
        for index in 0..archive.len() {
            let mut entry = archive.by_index(index).unwrap();
            let name = entry.name().unwrap().to_string();
            if name == MANIFEST_NAME {
                continue;
            }
            writer
                .start_file(name, SimpleFileOptions::default())
                .unwrap();
            std::io::copy(&mut entry, &mut writer).unwrap();
        }
        writer
            .start_file(MANIFEST_NAME, SimpleFileOptions::default())
            .unwrap();
        writer
            .write_all(&serde_json::to_vec(manifest).unwrap())
            .unwrap();
        writer.finish().unwrap();
        fs::rename(replacement, path).unwrap();
    }
}
