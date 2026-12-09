use std::path::Path;

use tauri::AppHandle;

use crate::config::{self, AppConfig};
use crate::games::{self, ScanReport};

#[tauri::command]
pub fn scan_games(app: AppHandle) -> Result<ScanReport, String> {
    let config = config::load(&app)?;
    Ok(games::scan_all(&config.manual_folders))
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
