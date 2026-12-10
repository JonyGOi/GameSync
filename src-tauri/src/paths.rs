use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

/// Pasta de dados ao lado do executável no build portátil.
#[cfg(feature = "portable")]
pub fn portable_root() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|parent| parent.join("GameSync-data")))
}

#[cfg(not(feature = "portable"))]
pub fn portable_root() -> Option<PathBuf> {
    None
}

fn ensure(dir: PathBuf) -> Result<PathBuf, String> {
    fs::create_dir_all(&dir)
        .map_err(|error| format!("Não foi possível criar {}: {error}", dir.display()))?;
    Ok(dir)
}

pub fn config_dir(app: &AppHandle) -> Result<PathBuf, String> {
    if let Some(root) = portable_root() {
        return ensure(root);
    }
    app.path()
        .app_config_dir()
        .map_err(|error| format!("Não foi possível localizar a pasta de configuração: {error}"))
        .and_then(ensure)
}

pub fn data_dir(app: &AppHandle) -> Result<PathBuf, String> {
    if let Some(root) = portable_root() {
        return ensure(root);
    }
    app.path()
        .app_data_dir()
        .map_err(|error| format!("Não foi possível localizar a pasta de dados: {error}"))
        .and_then(ensure)
}

pub fn cache_dir(app: &AppHandle) -> Result<PathBuf, String> {
    if let Some(root) = portable_root() {
        return ensure(root.join("cache"));
    }
    app.path()
        .app_cache_dir()
        .map_err(|error| format!("Cache indisponível: {error}"))
        .and_then(ensure)
}

/// Destino do log no modo portátil. Fora dele o plugin usa a pasta padrão do sistema.
pub fn portable_log_dir() -> Option<PathBuf> {
    portable_root().map(|root| root.join("logs"))
}
