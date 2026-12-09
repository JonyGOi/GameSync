use std::path::Path;

use tauri::AppHandle;

use crate::config::{self, AppConfig};
use crate::games::{self, ScanReport};

#[tauri::command]
pub fn scan_games(app: AppHandle) -> Result<ScanReport, String> {
    let config = config::load(&app)?;
    let mut report = games::scan_all(&config.manual_folders);
    crate::metadata::apply_config(&mut report.games, &config);
    Ok(report)
}

#[tauri::command]
pub fn get_config(app: AppHandle) -> Result<AppConfig, String> {
    config::load(&app)
}

#[tauri::command]
pub fn add_manual_folders(app: AppHandle, paths: Vec<String>) -> Result<ScanReport, String> {
    if paths.is_empty() {
        return Err("Nenhuma pasta foi selecionada.".to_string());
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
        return Err(format!(
            "Estas pastas não existem ou não podem ser acessadas: {}",
            invalid.join(", ")
        ));
    }

    config::save(&app, &config)?;
    log::info!("Pastas manuais atualizadas: {:?}", config.manual_folders);
    Ok(games::scan_all(&config.manual_folders))
}

#[tauri::command]
pub fn remove_manual_folder(app: AppHandle, path: String) -> Result<ScanReport, String> {
    let mut config = config::load(&app)?;
    config
        .manual_folders
        .retain(|existing| !existing.eq_ignore_ascii_case(&path));
    config::save(&app, &config)?;
    log::info!("Pasta manual removida: {path}");
    Ok(games::scan_all(&config.manual_folders))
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

#[tauri::command]
pub async fn apply_steamgriddb_artwork(
    app: AppHandle,
    game_id: String,
    sgdb_game_id: u64,
    selections: Vec<crate::metadata::SelectedArtwork>,
) -> Result<crate::metadata::AppliedArtwork, String> {
    crate::metadata::apply_selected(&app, &game_id, sgdb_game_id, selections).await
}

#[tauri::command]
pub async fn apply_best_steamgriddb_artwork(
    app: AppHandle,
    game_id: String,
    sgdb_game_id: u64,
) -> Result<crate::metadata::AppliedArtwork, String> {
    crate::metadata::apply_best(&app, &game_id, sgdb_game_id).await
}

#[tauri::command]
pub fn clear_game_artwork(
    app: AppHandle,
    game_id: String,
) -> Result<crate::games::ScanReport, String> {
    crate::metadata::clear_artwork(&app, &game_id)?;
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
        return Err("Selecione pelo menos um jogo.".to_string());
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
        return Err("Os jogos selecionados não foram encontrados na última varredura.".to_string());
    }
    Ok(selected)
}

#[tauri::command]
pub fn add_games_to_steam(
    app: AppHandle,
    game_ids: Vec<String>,
) -> Result<crate::steam_shortcuts::SteamWriteResult, String> {
    let config = config::load(&app)?;
    let games = selected_games(&app, &game_ids)?;
    crate::steam_shortcuts::add_games(&config, &games)
}

#[tauri::command]
pub fn remove_games_from_steam(
    app: AppHandle,
    game_ids: Vec<String>,
) -> Result<crate::steam_shortcuts::SteamRemoveResult, String> {
    let config = config::load(&app)?;
    crate::steam_shortcuts::remove_games(&config, &game_ids)
}

#[tauri::command]
pub fn remove_owned_steam_shortcuts(
    app: AppHandle,
) -> Result<crate::steam_shortcuts::SteamRemoveResult, String> {
    let config = config::load(&app)?;
    crate::steam_shortcuts::remove_owned(&config)
}

fn rescan_with_artwork(app: &AppHandle) -> Result<ScanReport, String> {
    let config = config::load(app)?;
    let mut report = games::scan_all(&config.manual_folders);
    crate::metadata::apply_config(&mut report.games, &config);
    Ok(report)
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
            return Err("O caminho informado para a Steam não existe.".to_string());
        }
    }
    if steam.proton_tool.len() > 80
        || !steam.proton_tool.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '_' | '-' | '.')
        })
    {
        return Err("O nome da ferramenta Proton é inválido.".to_string());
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
