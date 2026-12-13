use std::path::Path;

use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::args;
use crate::config::{self, AppConfig};
use crate::games::{self, ScanReport};
use crate::i18n::{self, Msg};

#[tauri::command]
pub fn scan_games(app: AppHandle) -> Result<ScanReport, String> {
    // Jogos ocultos continuam sendo varridos (saves e atalhos funcionam), só
    // não aparecem na biblioteca.
    library_scan(&app)
}

#[tauri::command]
pub fn set_game_hidden(app: AppHandle, game_id: String, hidden: bool) -> Result<AppConfig, String> {
    let mut config = config::load(&app)?;
    let id = game_id.trim().to_string();
    if id.is_empty() {
        return Err(i18n::t(Msg::GameInvalid, &[]));
    }
    config.metadata.hidden_games.retain(|existing| existing != &id);
    if hidden {
        config.metadata.hidden_games.push(id);
    }
    config::save(&app, &config)?;
    Ok(config)
}

#[tauri::command]
pub fn clear_hidden_games(app: AppHandle) -> Result<AppConfig, String> {
    let mut config = config::load(&app)?;
    config.metadata.hidden_games.clear();
    config::save(&app, &config)?;
    Ok(config)
}

#[tauri::command]
pub async fn scan_game_folder(
    path: String,
) -> Result<crate::games::folder_scan::FolderScanReport, String> {
    tauri::async_runtime::spawn_blocking(move || {
        crate::games::folder_scan::scan(std::path::Path::new(&path))
    })
    .await
    .map_err(|error| format!("A varredura foi interrompida: {error}"))?
}

#[tauri::command]
pub fn get_config(app: AppHandle) -> Result<AppConfig, String> {
    config::load(&app)
}

/// Idioma da interface do sistema ("pt-BR", "en" ou "es"). O frontend usa isto
/// só na primeira execução; depois vale o que o usuário escolher.
#[tauri::command]
pub fn system_language() -> String {
    crate::system_locale::system_language().to_string()
}

/// Guarda o idioma escolhido em Configurações. `None` volta a seguir o sistema.
#[tauri::command]
pub fn save_language(app: AppHandle, language: Option<String>) -> Result<AppConfig, String> {
    let mut config = config::load(&app)?;
    config.language = match language {
        Some(language) => {
            let code = crate::system_locale::map_language_code(&language).to_string();
            // Aceita só o que a interface sabe exibir; o resto cai no inglês.
            // A verificação é feita no código já normalizado (`pt-BR`), e não no
            // texto cru, senão `pt-PT` seria salvo como se fosse aceito.
            if !crate::system_locale::is_supported(&code) {
                log::warn!("Idioma não suportado pedido pela interface: {language:?}");
            }
            Some(code)
        }
        None => None,
    };
    config::save(&app, &config)?;
    // Vale na hora para as mensagens do backend, sem reiniciar.
    crate::i18n::set_locale(config.language.as_deref().map(crate::i18n::Locale::from_code));
    Ok(config)
}

#[tauri::command]
pub fn complete_onboarding(app: AppHandle) -> Result<AppConfig, String> {
    let mut config = config::load(&app)?;
    config.onboarding_completed = true;
    config::save(&app, &config)?;
    Ok(config)
}

#[tauri::command]
pub fn add_manual_folders(app: AppHandle, paths: Vec<String>) -> Result<ScanReport, String> {
    if paths.is_empty() {
        return Err(i18n::t(Msg::FoldersNoneSelected, &[]));
    }

    let mut config = config::load(&app)?;
    let mut invalid = Vec::new();

    for path in paths {
        let candidate = Path::new(&path);
        if !candidate.is_dir() {
            invalid.push(path);
            continue;
        }
        let canonical = candidate
            .canonicalize()
            .unwrap_or_else(|_| candidate.to_path_buf())
            .display()
            .to_string();
        let already_exists = config
            .manual_folders
            .iter()
            .any(|existing| existing.eq_ignore_ascii_case(&canonical));
        if !already_exists {
            config.manual_folders.push(canonical);
        }
    }

    if !invalid.is_empty() {
        return Err(i18n::t_with(
            Msg::FoldersUnreadable,
            args!["list" => invalid.join(", ")],
        ));
    }

    config::save(&app, &config)?;
    log::info!("Pastas manuais atualizadas: {:?}", config.manual_folders);
    library_scan(&app)
}

#[tauri::command]
pub fn remove_manual_folder(app: AppHandle, path: String) -> Result<ScanReport, String> {
    let mut config = config::load(&app)?;
    config
        .manual_folders
        .retain(|existing| !existing.eq_ignore_ascii_case(&path));
    config::save(&app, &config)?;
    log::info!("Pasta manual removida: {path}");
    let mut report = games::scan_all(&config.manual_folders);
    crate::metadata::apply_config(&mut report.games, &config);
    Ok(report)
}
#[tauri::command]
pub fn steamgriddb_status() -> Result<crate::metadata::SteamGridDbStatus, String> {
    crate::metadata::status()
}

#[tauri::command]
pub async fn set_steamgriddb_key(
    key: String,
) -> Result<crate::metadata::SteamGridDbStatus, String> {
    crate::metadata::validate_and_store_key(&key).await
}

#[tauri::command]
pub fn remove_steamgriddb_key() -> Result<crate::metadata::SteamGridDbStatus, String> {
    crate::metadata::remove_key()
}

#[tauri::command]
pub async fn search_steamgriddb(
    app: AppHandle,
    query: String,
) -> Result<Vec<crate::metadata::GameSearchResult>, String> {
    crate::metadata::search(&app, &query).await
}

#[tauri::command]
pub async fn steamgriddb_gallery(
    app: AppHandle,
    sgdb_game_id: u64,
) -> Result<crate::metadata::ArtworkGallery, String> {
    crate::metadata::gallery(&app, sgdb_game_id).await
}

#[tauri::command]
pub async fn steamgriddb_assets(
    app: AppHandle,
    sgdb_game_id: u64,
    query: crate::metadata::ArtworkQuery,
) -> Result<Vec<crate::metadata::ArtworkAsset>, String> {
    crate::metadata::gallery_filtered(&app, sgdb_game_id, query).await
}

fn sync_steam_artwork(app: &AppHandle, game_id: &str) {
    let Ok(config) = config::load(app) else {
        return;
    };
    match crate::steam_shortcuts::sync_artwork_for_game(&config, game_id) {
        Ok(0) => {}
        Ok(count) => log::info!("{count} arquivos de arte sincronizados com a Steam"),
        Err(error) => log::debug!("Arte não sincronizada com a Steam: {error}"),
    }
}

#[tauri::command]
pub async fn apply_steamgriddb_artwork(
    app: AppHandle,
    game_id: String,
    sgdb_game_id: u64,
    selections: Vec<crate::metadata::SelectedArtwork>,
) -> Result<crate::metadata::AppliedArtwork, String> {
    let applied = crate::metadata::apply_selected(&app, &game_id, sgdb_game_id, selections).await?;
    sync_steam_artwork(&app, &game_id);
    Ok(applied)
}

#[tauri::command]
pub async fn apply_best_steamgriddb_artwork(
    app: AppHandle,
    game_id: String,
    sgdb_game_id: u64,
) -> Result<crate::metadata::AppliedArtwork, String> {
    let applied = crate::metadata::apply_best(&app, &game_id, sgdb_game_id).await?;
    sync_steam_artwork(&app, &game_id);
    Ok(applied)
}

#[tauri::command]
pub async fn auto_apply_artwork(
    app: AppHandle,
    game_id: String,
) -> Result<crate::metadata::AutoArtworkReport, String> {
    let game = game_by_id(&app, &game_id)?;
    let report = crate::metadata::auto_apply(&app, &game, false).await?;
    sync_steam_artwork(&app, &game_id);
    Ok(report)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkArtworkReport {
    pub total: usize,
    pub downloaded: usize,
    pub skipped: usize,
    pub failed: usize,
    pub errors: Vec<String>,
    pub report: ScanReport,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ArtworkBulkProgress {
    current: usize,
    total: usize,
    game: String,
}

#[tauri::command]
pub async fn search_artwork_sources(
    app: AppHandle,
    query: String,
) -> Result<Vec<crate::metadata::ArtworkSourceMatch>, String> {
    crate::metadata::search_sources(&app, &query).await
}

#[tauri::command]
pub async fn artwork_source_gallery(
    app: AppHandle,
    source: String,
    external_id: String,
) -> Result<crate::metadata::ArtworkGallery, String> {
    crate::metadata::source_gallery(&app, &source, &external_id).await
}

#[tauri::command]
pub async fn apply_external_artwork(
    app: AppHandle,
    game_id: String,
    source: String,
    selections: Vec<crate::metadata::SelectedArtwork>,
) -> Result<crate::metadata::AppliedArtwork, String> {
    let applied =
        crate::metadata::apply_external_source(&app, &game_id, &source, selections).await?;
    sync_steam_artwork(&app, &game_id);
    Ok(applied)
}

#[tauri::command]
pub async fn auto_apply_all_artwork(app: AppHandle) -> Result<BulkArtworkReport, String> {
    let config = config::load(&app)?;
    // Varre tudo (inclusive ocultos, que também têm artes), mas o total
    // mostrado na barra é o da biblioteca visível.
    let library_total = library_scan(&app)?.games.len();
    let mut all = games::scan_all(&config.manual_folders);
    crate::metadata::apply_config(&mut all.games, &config);
    let targets: Vec<games::Game> = all
        .games
        .into_iter()
        .filter(|game| {
            config
                .metadata
                .custom_artwork
                .get(&game.id)
                .map_or(true, |artwork| artwork.grid.is_none())
        })
        .collect();
    let total = targets.len();
    let mut downloaded = 0;
    let mut failed = 0;
    let mut errors = Vec::new();
    for (index, game) in targets.iter().enumerate() {
        let _ = app.emit(
            "artwork-bulk-progress",
            ArtworkBulkProgress {
                current: index + 1,
                total,
                game: game.name.clone(),
            },
        );
        match crate::metadata::auto_apply(&app, game, false).await {
            Ok(report) if report.applied.iter().any(|kind| kind == "grid") => {
                downloaded += 1;
            }
            Ok(report) if report.applied.is_empty() => {
                log::debug!("Capa já disponível para {}: {}", game.name, report.source);
            }
            Ok(report) => {
                failed += 1;
                errors.push(i18n::t_with(
                    Msg::ArtworkNoCover,
                    args![
                        "game" => game.name,
                        "source" => report.source,
                        "applied" => report.applied.join(", "),
                    ],
                ));
            }
            Err(error) => {
                failed += 1;
                errors.push(format!("{}: {error}", game.name));
            }
        }
    }
    let report = rescan_with_artwork(&app)?;
    Ok(BulkArtworkReport {
        total,
        downloaded,
        skipped: library_total.saturating_sub(total),
        failed,
        errors,
        report,
    })
}

#[tauri::command]
pub fn clear_game_artwork(
    app: AppHandle,
    game_id: String,
) -> Result<crate::games::ScanReport, String> {
    crate::metadata::clear_artwork(&app, &game_id)?;
    if let Ok(config) = config::load(&app) {
        let _ = crate::steam_shortcuts::remove_artwork_for_game(&config, &game_id);
    }
    rescan_with_artwork(&app)
}

#[tauri::command]
pub fn metadata_cache_size(app: AppHandle) -> Result<u64, String> {
    Ok(crate::metadata::cache_size(&app))
}

#[tauri::command]
pub fn clear_metadata_cache(app: AppHandle) -> Result<(), String> {
    crate::metadata::clear_cache(&app)
}

#[tauri::command]
pub fn steam_shortcut_status(
    app: AppHandle,
) -> Result<crate::steam_shortcuts::SteamStatus, String> {
    let config = config::load(&app)?;
    Ok(crate::steam_shortcuts::status(&config))
}

#[tauri::command]
pub fn list_steam_shortcuts(
    app: AppHandle,
) -> Result<Vec<crate::steam_shortcuts::OwnedShortcut>, String> {
    let config = config::load(&app)?;
    crate::steam_shortcuts::list_owned(&config)
}

fn selected_games(app: &AppHandle, game_ids: &[String]) -> Result<Vec<crate::games::Game>, String> {
    if game_ids.is_empty() {
        return Err(i18n::t(Msg::GamesNoneSelected, &[]));
    }
    let config = config::load(app)?;
    let report = games::scan_all(&config.manual_folders);
    let mut selected = Vec::new();
    for game in report.games {
        if game_ids.iter().any(|id| id == &game.id) {
            selected.push(game);
        }
    }
    if selected.is_empty() {
        return Err(i18n::t(Msg::GamesNotFound, &[]));
    }
    Ok(selected)
}

#[tauri::command]
pub async fn add_games_to_steam(
    app: AppHandle,
    game_ids: Vec<String>,
    download_artwork: Option<bool>,
) -> Result<crate::steam_shortcuts::SteamWriteResult, String> {
    let config = config::load(&app)?;
    let games = selected_games(&app, &game_ids)?;
    let mut downloaded = 0;
    let mut matches = Vec::new();
    // A busca de artes vai à internet e leva segundos; o atalho em si leva
    // milissegundos. Por isso o botão grava o atalho primeiro e baixa as artes
    // depois, para não parecer travado (nem falhar junto com a rede).
    for game in games.iter().filter(|_| download_artwork.unwrap_or(false)) {
        let missing_grid = config
            .metadata
            .custom_artwork
            .get(&game.id)
            .map_or(true, |artwork| {
                artwork.grid.is_none()
                    || artwork.hero.is_none()
                    || artwork.logo.is_none()
                    || artwork.icon.is_none()
            });
        if !missing_grid {
            continue;
        }
        match crate::metadata::auto_apply(&app, game, false).await {
            Ok(report) => {
                if !report.applied.is_empty() {
                    downloaded += 1;
                    matches.push(format!("{} ({})", game.name, report.source));
                }
            }
            Err(error) => log::info!("Sem arte automática para {}: {error}", game.name),
        }
    }
    let config = config::load(&app)?;
    let mut result = crate::steam_shortcuts::add_games(&config, &games)?;
    result.artwork_downloaded = downloaded;
    result.artwork_matches = matches;
    Ok(result)
}

#[tauri::command]
pub fn remove_games_from_steam(
    app: AppHandle,
    game_ids: Vec<String>,
) -> Result<crate::steam_shortcuts::SteamRemoveResult, String> {
    let config = config::load(&app)?;
    crate::steam_shortcuts::remove_games(&config, &game_ids)
}

/// Fecha e reabre a Steam para ela reler os atalhos recém-gravados. Só é
/// chamado quando o usuário aperta o botão; nunca durante a gravação, para não
/// atrapalhar quem está adicionando vários jogos.
#[tauri::command]
pub fn restart_steam(app: AppHandle) -> Result<crate::steam_shortcuts::SteamRestartResult, String> {
    let config = config::load(&app)?;
    crate::steam_shortcuts::restart(&config)
}

#[tauri::command]
pub fn remove_owned_steam_shortcuts(
    app: AppHandle,
) -> Result<crate::steam_shortcuts::SteamRemoveResult, String> {
    let config = config::load(&app)?;
    crate::steam_shortcuts::remove_owned(&config)
}

/// Varredura pronta para a biblioteca: aplica as artes e remove os jogos que o
/// usuário ocultou. Toda resposta de lista de jogos deve passar por aqui —
/// esquecer o filtro fazia os jogos ocultos reaparecerem.
fn library_scan(app: &AppHandle) -> Result<ScanReport, String> {
    let config = config::load(app)?;
    let mut report = games::scan_all(&config.manual_folders);
    crate::metadata::apply_config(&mut report.games, &config);
    drop_hidden_games(&mut report.games, &config.metadata.hidden_games);
    Ok(report)
}

/// Remove da lista os jogos que o usuário ocultou.
fn drop_hidden_games(games: &mut Vec<crate::games::Game>, hidden_games: &[String]) {
    if hidden_games.is_empty() {
        return;
    }
    games.retain(|game| !hidden_games.iter().any(|hidden| hidden == &game.id));
}

fn rescan_with_artwork(app: &AppHandle) -> Result<ScanReport, String> {
    library_scan(app)
}

#[tauri::command]
pub fn save_metadata_settings(
    app: AppHandle,
    metadata: crate::config::MetadataConfig,
) -> Result<ScanReport, String> {
    let mut config = config::load(&app)?;
    config.metadata.grid = metadata.grid;
    config.metadata.hero = metadata.hero;
    config.metadata.logo = metadata.logo;
    config.metadata.icon = metadata.icon;
    config.metadata.auto_apply_best = metadata.auto_apply_best;
    config::save(&app, &config)?;
    rescan_with_artwork(&app)
}

#[tauri::command]
pub fn save_steam_settings(
    app: AppHandle,
    steam: crate::config::SteamConfig,
) -> Result<AppConfig, String> {
    if let Some(path) = &steam.steam_path {
        if !path.trim().is_empty() && !Path::new(path).is_dir() {
            return Err(i18n::t(Msg::SteamPathMissing, &[]));
        }
    }
    if steam.proton_tool.len() > 80
        || !steam.proton_tool.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '_' | '-' | '.')
        })
    {
        return Err(i18n::t(Msg::SteamProtonToolInvalid, &[]));
    }
    let mut config = config::load(&app)?;
    config.steam = steam;
    config.steam.steam_path = config
        .steam
        .steam_path
        .map(|path| path.trim().to_string())
        .filter(|path| !path.is_empty());
    config.steam.user_id = config
        .steam
        .user_id
        .map(|id| id.trim().to_string())
        .filter(|id| !id.is_empty());
    config::save(&app, &config)?;
    Ok(config)
}

fn game_by_id(app: &AppHandle, game_id: &str) -> Result<crate::games::Game, String> {
    let config = config::load(app)?;
    let report = games::scan_all(&config.manual_folders);
    report
        .games
        .into_iter()
        .find(|game| game.id == game_id)
        .ok_or_else(|| i18n::t(Msg::GameNotFound, &[]))
}

#[tauri::command]
pub async fn save_locations(
    app: AppHandle,
    game_id: String,
) -> Result<crate::saves::GameSaves, String> {
    let mut config = config::load(&app)?;
    let game = game_by_id(&app, &game_id)?;
    let mut result = crate::saves::inspect_game(&app, &config, &game)?;
    // Jogo encontrado só pelas pastas conhecidas: o manifesto oficial cobre
    // os títulos restantes e é baixado na primeira necessidade.
    let needs_manifest =
        result.locations.iter().all(|location| !location.exists) || result.manifest_game.is_none();
    if needs_manifest {
        if let Some(path) = crate::saves::ensure_manifest(&app, &config).await {
            if config
                .saves
                .ludusavi_manifest
                .as_deref()
                .map(str::trim)
                .unwrap_or_default()
                .is_empty()
            {
                config.saves.ludusavi_manifest = Some(path);
            }
            result = crate::saves::inspect_game(&app, &config, &game)?;
        }
    }
    Ok(result)
}

#[tauri::command]
pub fn create_save_snapshot(
    app: AppHandle,
    game_id: String,
    location_ids: Vec<String>,
    label: Option<String>,
) -> Result<crate::saves::SaveVersion, String> {
    let config = config::load(&app)?;
    let game = game_by_id(&app, &game_id)?;
    let version = crate::saves::create_snapshot(
        &app,
        &game,
        &config,
        &location_ids,
        label.as_deref().unwrap_or("Snapshot manual"),
        "manual",
    )?;
    if config.cloud.enabled && config.cloud.auto_sync && config.cloud.remote.is_some() {
        // O envio ao Drive leva ~18 s por jogo (três idas ao servidor do
        // rclone). Feito aqui, travava o snapshot e a janela inteira ficava
        // parada. Agora o snapshot volta na hora e o envio segue sozinho.
        let handle = app.clone();
        let cloud = config.cloud.clone();
        let enviado = version.clone();
        let jogo = game.clone();
        tauri::async_runtime::spawn_blocking(move || {
            if let Err(error) =
                crate::saves::rclone::upload_version(&handle, &cloud, &jogo, &enviado.id, false)
            {
                log::warn!("Snapshot criado, mas o envio automático falhou: {error}");
            }
        });
    }
    Ok(version)
}

#[tauri::command]
pub fn restore_save_snapshot(
    app: AppHandle,
    game_id: String,
    version_id: String,
    location_ids: Vec<String>,
) -> Result<crate::saves::RestoreReport, String> {
    let config = config::load(&app)?;
    let game = game_by_id(&app, &game_id)?;
    crate::saves::restore_snapshot(&app, &config, &game, &version_id, &location_ids)
}

/// Mostra os dados de launcher guardados em uma versão (versões antigas não
/// têm o arquivo e devolvem vazio).
#[tauri::command]
pub fn save_version_launcher(
    app: AppHandle,
    game_id: String,
    version_id: String,
) -> Result<Option<crate::saves::launcher::LauncherManifest>, String> {
    let game = game_by_id(&app, &game_id)?;
    let dir = crate::saves::versions_root(&app)?.join(&version_id);
    Ok(crate::saves::launcher::read(&dir).map(|mut manifest| {
        manifest.app_name = game.name;
        manifest
    }))
}

#[tauri::command]
pub fn delete_save_version(app: AppHandle, version_id: String) -> Result<(), String> {
    crate::saves::delete_version(&app, &version_id)
}

#[tauri::command]
pub fn add_custom_save_location(
    app: AppHandle,
    game_id: String,
    label: String,
    path: String,
) -> Result<AppConfig, String> {
    crate::saves::add_custom_location(&app, &game_id, &label, &path)
}

#[tauri::command]
pub fn remove_custom_save_location(
    app: AppHandle,
    game_id: String,
    path: String,
) -> Result<AppConfig, String> {
    crate::saves::remove_custom_location(&app, &game_id, &path)
}

#[tauri::command]
pub fn set_save_location_enabled(
    app: AppHandle,
    location_id: String,
    enabled: bool,
) -> Result<AppConfig, String> {
    crate::saves::set_location_enabled(&app, &location_id, enabled)
}

#[tauri::command]
pub fn ludusavi_status(app: AppHandle) -> Result<crate::saves::ManifestStatus, String> {
    let config = config::load(&app)?;
    crate::saves::manifest_status(&app, &config)
}

#[tauri::command]
pub async fn refresh_ludusavi_manifest(
    app: AppHandle,
) -> Result<crate::saves::ManifestStatus, String> {
    let config = config::load(&app)?;
    crate::saves::download_manifest(&app, &config).await
}

#[tauri::command]
pub fn save_cloud_settings(
    app: AppHandle,
    cloud: crate::config::CloudConfig,
) -> Result<AppConfig, String> {
    if !matches!(
        cloud.provider.as_str(),
        "google-drive" | "dropbox" | "onedrive" | "s3" | "webdav"
    ) {
        return Err(i18n::t(Msg::CloudProviderInvalid, &[]));
    }
    if let Some(remote) = cloud.remote.as_deref() {
        if !remote.trim().is_empty() && !remote.contains(':') {
            return Err(i18n::t(Msg::CloudRemoteInvalid, &[]));
        }
    }
    if cloud.folder.contains("..") {
        return Err(i18n::t(Msg::CloudRemoteTraversal, &[]));
    }
    let mut config = config::load(&app)?;
    let sync_was_off = !config.cloud.config_sync;
    config.cloud = cloud;
    config.cloud.keep_versions = config.cloud.keep_versions.clamp(1, 5);
    config.cloud.folder = config.cloud.folder.trim().trim_matches('/').to_string();
    if config.cloud.folder.is_empty() {
        config.cloud.folder = "GameSync".to_string();
    }
    config.cloud.remote = config
        .cloud
        .remote
        .map(|value| value.trim().trim_end_matches('/').to_string())
        .filter(|value| !value.is_empty());
    config::save(&app, &config)?;
    // Ao ligar "guardar a configuração no Drive" pela primeira vez, manda a
    // atual para lá (assim outra máquina já encontra alguma coisa).
    if sync_was_off
        && config.cloud.config_sync
        && config.cloud.enabled
        && config.cloud.remote.is_some()
    {
        if let Err(error) = crate::saves::rclone::upload_config(&app, &config.cloud) {
            log::warn!("Configuração salva, mas o envio para o Drive falhou: {error}");
        }
    }
    Ok(config)
}

#[tauri::command]
pub async fn connect_google_drive(app: AppHandle) -> Result<AppConfig, String> {
    let current = config::load(&app)?;
    let cloud = current.cloud.clone();
    let handle = app.clone();
    let token = tauri::async_runtime::spawn_blocking(move || {
        crate::saves::rclone::authorize_google_drive(&handle, &cloud)
    })
    .await
    .map_err(|error| i18n::t_error(Msg::DriveConnectInterrupted, &error))??;
    crate::saves::rclone::save_google_drive_token(&token)?;
    let mut config = config::load(&app)?;
    config.cloud.enabled = true;
    config.cloud.auto_sync = true;
    config.cloud.provider = "google-drive".to_string();
    config.cloud.remote = Some("gamesync-drive:".to_string());
    if config.cloud.folder.trim().is_empty() {
        config.cloud.folder = "GameSync".to_string();
    }
    config::save(&app, &config)?;

    // Numa máquina nova, o Drive já tem a configuração: traz ela junto.
    let cloud = config.cloud.clone();
    let handle = app.clone();
    if let Ok(Ok(report)) = tauri::async_runtime::spawn_blocking(move || {
        crate::saves::rclone::download_config(&handle, &cloud)
    })
    .await
    {
        if report.applied {
            // A configuração do Drive pode ter outra pasta remota ou outros
            // ajustes; só a conexão que acabou de ser autorizada nesta máquina
            // é que precisa ser preservada, porque o token do rclone é local.
            let mut pulled = config::load(&app)?;
            pulled.cloud.enabled = true;
            pulled.cloud.provider = "google-drive".to_string();
            pulled.cloud.remote = Some("gamesync-drive:".to_string());
            config::save_untouched(&app, &pulled)?;
            return Ok(pulled);
        }
    }
    Ok(config)
}

#[tauri::command]
pub fn disconnect_google_drive(app: AppHandle) -> Result<AppConfig, String> {
    crate::saves::rclone::remove_google_drive_token()?;
    let mut config = config::load(&app)?;
    if config.cloud.remote.as_deref() == Some("gamesync-drive:") {
        config.cloud.remote = None;
        config.cloud.enabled = false;
        config.cloud.auto_sync = false;
        if config.cloud.provider == "google-drive" {
            config.cloud.provider = "rclone".to_string();
        }
    }
    config::save(&app, &config)?;
    Ok(config)
}

#[tauri::command]
pub fn cloud_status(
    app: AppHandle,
    game_id: Option<String>,
) -> Result<crate::saves::rclone::CloudStatus, String> {
    let config = config::load(&app)?;
    let game = match game_id {
        Some(id) => Some(game_by_id(&app, &id)?),
        None => None,
    };
    Ok(crate::saves::rclone::status(
        &app,
        &config.cloud,
        game.as_ref(),
    ))
}

#[tauri::command]
pub fn cloud_sync_game(
    app: AppHandle,
    game_id: String,
    version_id: String,
    force: bool,
) -> Result<crate::saves::rclone::CloudStatus, String> {
    let config = config::load(&app)?;
    let game = game_by_id(&app, &game_id)?;
    crate::saves::rclone::upload_version(&app, &config.cloud, &game, &version_id, force)
}

#[tauri::command]
pub fn cloud_download_version(
    app: AppHandle,
    game_id: String,
    version_id: String,
) -> Result<String, String> {
    let config = config::load(&app)?;
    let game = game_by_id(&app, &game_id)?;
    crate::saves::rclone::download_version(&app, &config.cloud, &game, &version_id)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigPullResult {
    pub applied: bool,
    pub message: String,
    pub config: AppConfig,
}

/// Envia a configuração desta máquina para o Drive.
#[tauri::command]
pub async fn cloud_config_push(
    app: AppHandle,
) -> Result<crate::saves::rclone::ConfigSyncReport, String> {
    let config = config::load(&app)?;
    let cloud = config.cloud.clone();
    if !cloud.enabled || cloud.remote.is_none() {
        return Err(i18n::t(Msg::DriveConnectRequiredPush, &[]));
    }
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        crate::saves::rclone::upload_config(&handle, &cloud)
    })
    .await
    .map_err(|error| i18n::t_error(Msg::ConfigPushInterrupted, &error))?
}

/// Busca a configuração do Drive e aplica se ela for mais nova que a local.
#[tauri::command]
pub async fn cloud_config_pull(app: AppHandle) -> Result<ConfigPullResult, String> {
    let config = config::load(&app)?;
    let cloud = config.cloud.clone();
    if !cloud.enabled || cloud.remote.is_none() {
        return Err(i18n::t(Msg::DriveConnectRequiredPull, &[]));
    }
    let handle = app.clone();
    let report = tauri::async_runtime::spawn_blocking(move || {
        crate::saves::rclone::download_config(&handle, &cloud)
    })
    .await
    .map_err(|error| i18n::t_error(Msg::ConfigPullInterrupted, &error))??;
    let mut current = config::load(&app)?;
    if report.applied {
        // A conexão do rclone é desta máquina: mantém a que acabou de funcionar.
        current.cloud.enabled = true;
        current.cloud.provider = config.cloud.provider.clone();
        current.cloud.remote = config.cloud.remote.clone();
        current.cloud.config_sync = true;
        config::save_untouched(&app, &current)?;
    }
    Ok(ConfigPullResult {
        applied: report.applied,
        message: report.message,
        config: current,
    })
}

/// Salva todos os saves encontrados e manda cada um para o Drive.
#[tauri::command]
pub async fn cloud_backup_all(
    app: AppHandle,
) -> Result<crate::saves::rclone::BackupAllReport, String> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || crate::saves::rclone::backup_all_saves(&handle))
        .await
        .map_err(|error| format!("O backup foi interrompido: {error}"))?
}

#[tauri::command]
pub fn cloud_credentials_status() -> crate::saves::rclone::CloudCredentialsStatus {
    crate::saves::rclone::credentials_status()
}

#[tauri::command]
pub fn set_cloud_credentials(
    credentials: String,
) -> Result<crate::saves::rclone::CloudCredentialsStatus, String> {
    if credentials.len() > 128 * 1024 {
        return Err(i18n::t(Msg::RcloneConfigTooLarge, &[]));
    }
    if !credentials.contains('[') || !credentials.to_lowercase().contains("type") {
        return Err(i18n::t(Msg::RcloneConfigInvalid, &[]));
    }
    crate::security::set_cloud_credentials(credentials.trim())?;
    Ok(crate::saves::rclone::credentials_status())
}

#[tauri::command]
pub fn remove_cloud_credentials() -> Result<crate::saves::rclone::CloudCredentialsStatus, String> {
    crate::security::delete_cloud_credentials()?;
    Ok(crate::saves::rclone::credentials_status())
}

#[tauri::command]
pub fn export_save_archive(
    app: AppHandle,
    game_ids: Vec<String>,
    destination: String,
    password: Option<String>,
) -> Result<crate::archive::ArchiveExportReport, String> {
    let config = config::load(&app)?;
    let games = selected_games(&app, &game_ids)?;
    let password = password.filter(|value| !value.is_empty());
    if let Some(value) = password.as_deref() {
        if value.chars().count() < 4 {
            return Err(i18n::t(Msg::BackupPasswordTooShort, &[]));
        }
    }
    let destination = Path::new(&destination);
    if destination.as_os_str().is_empty() {
        return Err(i18n::t(Msg::BackupDestinationMissing, &[]));
    }
    let mut sources = Vec::new();
    for game in games {
        let (locations, _, _, _) = crate::saves::discover_locations(&app, &config, &game)?;
        let locations: Vec<crate::archive::ArchiveSourceLocation> = locations
            .into_iter()
            .filter(|location| location.exists && location.file_count > 0)
            .map(|location| crate::archive::ArchiveSourceLocation {
                id: location.id,
                label: location.label,
                original_path: location.path.clone(),
                kind: location.kind,
                source: location.source,
                path: std::path::PathBuf::from(location.path),
            })
            .collect();
        if locations.is_empty() {
            continue;
        }
        sources.push(crate::archive::ArchiveSourceGame {
            id: game.id,
            name: game.name,
            launcher: game.launcher_label,
            locations,
        });
    }
    crate::archive::export_archive_to(destination, &sources, password.as_deref())
}

#[tauri::command]
pub fn inspect_save_archive(
    app: AppHandle,
    path: String,
    password: Option<String>,
) -> Result<crate::archive::ArchivePreview, String> {
    let manifest = crate::archive::read_archive_manifest(
        Path::new(&path),
        password.as_deref().filter(|value| !value.is_empty()),
    )?;
    let config = config::load(&app)?;
    let report = games::scan_all(&config.manual_folders);
    crate::archive::preview(Path::new(&path), &manifest, &report.games, &config, &app)
}

#[tauri::command]
pub fn import_save_archive(
    app: AppHandle,
    path: String,
    password: Option<String>,
    entry_keys: Vec<String>,
) -> Result<crate::archive::ArchiveImportReport, String> {
    if entry_keys.is_empty() {
        return Err(i18n::t(Msg::ArchiveSelectNone, &[]));
    }
    let password = password.filter(|value| !value.is_empty());
    let manifest = crate::archive::read_archive_manifest(Path::new(&path), password.as_deref())?;
    let config = config::load(&app)?;
    let report = games::scan_all(&config.manual_folders);
    let selected: std::collections::BTreeSet<String> = entry_keys.into_iter().collect();
    let mut targets = std::collections::BTreeMap::new();
    let mut by_game: std::collections::BTreeMap<String, Vec<String>> =
        std::collections::BTreeMap::new();
    for archive_game in &manifest.games {
        let Some(game) = report.games.iter().find(|game| game.id == archive_game.id) else {
            continue;
        };
        let (locations, _, _, _) = crate::saves::discover_locations(&app, &config, game)?;
        for location in &archive_game.locations {
            let key = crate::archive::entry_key(&archive_game.id, &location.id);
            if !selected.contains(&key) {
                continue;
            }
            let target =
                crate::archive::resolve_target(game, location, &locations).ok_or_else(|| {
                    i18n::t_with(Msg::BackupLocationMissing, args![
                        "location" => location.label,
                        "game" => archive_game.name,
                    ])
                })?;
            if let Some(current) = locations.iter().find(|item| {
                item.id == location.id || item.label.eq_ignore_ascii_case(&location.label)
            }) {
                if current.file_count > 0 {
                    by_game
                        .entry(game.id.clone())
                        .or_default()
                        .push(current.id.clone());
                }
            }
            targets.insert(key, target);
        }
    }
    if targets.len() != selected.len() {
        return Err(i18n::t(Msg::BackupGameNotInstalled, &[]));
    }
    let mut backups = Vec::new();
    for (game_id, location_ids) in by_game {
        let Some(game) = report.games.iter().find(|game| game.id == game_id) else {
            continue;
        };
        let version = crate::saves::create_snapshot(
            &app,
            game,
            &config,
            &location_ids,
            "Antes de importar ZIP",
            "pre-import",
        )
        .map_err(|error| {
            i18n::t_with(Msg::BackupSafetyBackupFailed, args![
                "game" => game.name,
                "error" => error,
            ])
        })?;
        backups.push(version.id);
    }
    let staging = crate::paths::data_dir(&app)?
        .join("archive-staging")
        .join(uuid::Uuid::new_v4().to_string());
    let stats = crate::archive::import_archive(
        Path::new(&path),
        password.as_deref(),
        &manifest,
        &selected,
        &targets,
        &staging,
    )?;
    log::info!(
        "Backup importado: {} jogos, {} locais, {} arquivos",
        stats.games,
        stats.locations,
        stats.files
    );
    Ok(crate::archive::ArchiveImportReport {
        games: stats.games,
        locations: stats.locations,
        files: stats.files,
        bytes: stats.bytes,
        backups,
    })
}

#[tauri::command]
pub async fn saves_overview(
    app: AppHandle,
) -> Result<Vec<crate::saves::SavesOverviewEntry>, String> {
    let config = config::load(&app)?;
    let report = games::scan_all(&config.manual_folders);
    let entries = crate::saves::overview(&app, &config, &report.games)?;
    if !entries.is_empty() {
        return Ok(entries);
    }
    if crate::saves::ensure_manifest(&app, &config).await.is_none() {
        return Ok(entries);
    }
    crate::saves::overview(&app, &config, &report.games)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(id: &str) -> crate::games::Game {
        crate::games::Game {
            id: id.to_string(),
            name: format!("Jogo {id}"),
            launcher: crate::games::Launcher::Manual,
            launcher_label: "Manual".to_string(),
            install_path: String::new(),
            cover_url: None,
            executable: None,
            external_id: None,
            steam_app_id: None,
            manual: true,
            sgdb_game_id: None,
            local_cover: None,
            local_hero: None,
            local_logo: None,
            local_icon: None,
        }
    }

    #[test]
    fn remove_apenas_os_jogos_ocultos() {
        let mut games = vec![game("a"), game("b"), game("c")];
        drop_hidden_games(&mut games, &["b".to_string()]);
        let ids: Vec<&str> = games.iter().map(|g| g.id.as_str()).collect();
        assert_eq!(ids, vec!["a", "c"]);
    }

    #[test]
    fn sem_ocultos_nao_muda_nada() {
        let mut games = vec![game("a"), game("b")];
        drop_hidden_games(&mut games, &[]);
        assert_eq!(games.len(), 2);
    }

    #[test]
    fn id_inexistente_nao_remove_ninguem() {
        let mut games = vec![game("a")];
        drop_hidden_games(&mut games, &["zzz".to_string()]);
        assert_eq!(games.len(), 1);
    }
}
