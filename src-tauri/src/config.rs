use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

pub const CONFIG_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppConfig {
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    pub manual_folders: Vec<String>,
}

fn default_schema_version() -> u32 {
    CONFIG_SCHEMA_VERSION
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            schema_version: CONFIG_SCHEMA_VERSION,
            manual_folders: Vec::new(),
        }
    }
}

pub fn config_path(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_config_dir()
        .map(|dir| dir.join("config.json"))
        .map_err(|error| format!("Não foi possível localizar a pasta de configuração: {error}"))
}

pub fn load(app: &AppHandle) -> Result<AppConfig, String> {
    let path = config_path(app)?;
    if !path.exists() {
        return Ok(AppConfig::default());
    }
    let contents = fs::read_to_string(&path)
        .map_err(|error| format!("Não foi possível ler {}: {error}", path.display()))?;
    let mut config: AppConfig = serde_json::from_str(&contents)
        .map_err(|error| format!("O arquivo de configuração está inválido: {error}"))?;
    config.schema_version = CONFIG_SCHEMA_VERSION;
    Ok(config)
}

pub fn save(app: &AppHandle, config: &AppConfig) -> Result<(), String> {
    let path = config_path(app)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("Não foi possível criar a pasta de configuração: {error}"))?;
    }
    let temporary = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(config)
        .map_err(|error| format!("Não foi possível serializar a configuração: {error}"))?;
    fs::write(&temporary, json)
        .map_err(|error| format!("Não foi possível gravar a configuração: {error}"))?;
    fs::rename(&temporary, &path).map_err(|error| {
        format!("Não foi possível concluir a gravação da configuração: {error}")
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_configs_receive_new_schema_version() {
        let config: AppConfig =
            serde_json::from_str(r#"{ "manualFolders": ["/games/My Game"] }"#).unwrap();
        assert_eq!(config.schema_version, CONFIG_SCHEMA_VERSION);
        assert_eq!(config.manual_folders, vec!["/games/My Game"]);
    }
}
