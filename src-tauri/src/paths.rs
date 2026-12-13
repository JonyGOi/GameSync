use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

use crate::args;
use crate::i18n::{self, Msg};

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
        .map_err(|error| {
            i18n::t_with(Msg::PathsCreateDirFailed, args!["path" => dir.display(), "error" => error])
        })?;
    Ok(dir)
}

pub fn config_dir(app: &AppHandle) -> Result<PathBuf, String> {
    if let Some(root) = portable_root() {
        return ensure(root);
    }
    app.path()
        .app_config_dir()
        .map_err(|error| i18n::t_error(Msg::PathsConfigDirFailed, &error))
        .and_then(ensure)
}

pub fn data_dir(app: &AppHandle) -> Result<PathBuf, String> {
    if let Some(root) = portable_root() {
        return ensure(root);
    }
    app.path()
        .app_data_dir()
        .map_err(|error| i18n::t_error(Msg::PathsDataDirFailed, &error))
        .and_then(ensure)
}

pub fn cache_dir(app: &AppHandle) -> Result<PathBuf, String> {
    if let Some(root) = portable_root() {
        return ensure(root.join("cache"));
    }
    app.path()
        .app_cache_dir()
        .map_err(|error| i18n::t_error(Msg::PathsCacheUnavailable, &error))
        .and_then(ensure)
}

/// Destino do log no modo portátil. Fora dele o plugin usa a pasta padrão do sistema.
pub fn portable_log_dir() -> Option<PathBuf> {
    portable_root().map(|root| root.join("logs"))
}
