use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use tauri::AppHandle;

use crate::args;
use crate::i18n::{self, Msg};

pub const CONFIG_SCHEMA_VERSION: u32 = 3;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppConfig {
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    pub manual_folders: Vec<String>,
    pub metadata: MetadataConfig,
    pub steam: SteamConfig,
    pub saves: SavesConfig,
    pub cloud: CloudConfig,
    pub archive: ArchiveConfig,
    pub onboarding_completed: bool,
    /// Quando esta configuração foi gravada pela última vez (RFC 3339). Usado
    /// para decidir quem vence ao sincronizar a configuração pelo Drive.
    pub updated_at: Option<String>,
    /// Idioma escolhido à mão nas configurações. `None` = nunca escolheu, então
    /// o app segue o idioma do sistema operacional.
    pub language: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MetadataConfig {
    pub auto_apply_best: bool,
    /// Jogos que o usuário escolheu esconder da biblioteca.
    pub hidden_games: Vec<String>,
    pub grid: ArtworkFilters,
    pub hero: ArtworkFilters,
    pub logo: ArtworkFilters,
    pub icon: ArtworkFilters,
    pub custom_artwork: BTreeMap<String, GameArtwork>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ArtworkFilters {
    pub dimensions: Vec<String>,
    pub styles: Vec<String>,
    pub mimes: Vec<String>,
    pub nsfw: bool,
    pub humor: bool,
    pub epilepsy: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct GameArtwork {
    pub sgdb_game_id: Option<u64>,
    pub grid: Option<String>,
    pub hero: Option<String>,
    pub logo: Option<String>,
    pub icon: Option<String>,
    pub selected: BTreeMap<String, String>,
    pub source: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SteamConfig {
    pub steam_path: Option<String>,
    pub user_id: Option<String>,
    pub proton_enabled: bool,
    pub proton_tool: String,
    pub copy_artwork: bool,
    pub backup_before_write: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SavesConfig {
    pub ludusavi_manifest: Option<String>,
    pub custom_locations: BTreeMap<String, Vec<CustomSaveLocation>>,
    pub disabled_locations: Vec<String>,
    pub backup_before_restore: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct CustomSaveLocation {
    pub id: String,
    pub label: String,
    pub path: String,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CloudConfig {
    pub enabled: bool,
    pub provider: String,
    pub remote: Option<String>,
    pub folder: String,
    pub rclone_path: Option<String>,
    pub remote_config_path: Option<String>,
    pub keep_versions: u8,
    pub auto_sync: bool,
    /// Guarda a configuração do app junto dos saves, em `<remote>:<pasta>/app/`,
    /// e busca a versão de lá ao iniciar.
    pub config_sync: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ArchiveConfig {
    pub backup_directory: Option<String>,
}

impl Default for MetadataConfig {
    fn default() -> Self {
        Self {
            auto_apply_best: false,
            hidden_games: Vec::new(),
            grid: ArtworkFilters::grid(),
            hero: ArtworkFilters::hero(),
            logo: ArtworkFilters::logo(),
            icon: ArtworkFilters::icon(),
            custom_artwork: BTreeMap::new(),
        }
    }
}

impl Default for ArtworkFilters {
    fn default() -> Self {
        Self::grid()
    }
}

impl ArtworkFilters {
    fn base(dimensions: &[&str], styles: &[&str]) -> Self {
        Self {
            dimensions: dimensions.iter().map(|value| value.to_string()).collect(),
            styles: styles.iter().map(|value| value.to_string()).collect(),
            mimes: vec![
                "image/png".to_string(),
                "image/jpeg".to_string(),
                "image/webp".to_string(),
            ],
            nsfw: false,
            humor: false,
            epilepsy: false,
        }
    }

    pub fn grid() -> Self {
        Self::base(&["600x900"], &["alternate", "no_logo", "material", "blur"])
    }

    pub fn hero() -> Self {
        Self::base(&["1920x620"], &["alternate", "blur", "material"])
    }

    pub fn logo() -> Self {
        Self::base(&["1600x620"], &[])
    }

    pub fn icon() -> Self {
        Self::base(&["512x512", "256x256"], &[])
    }
}

impl Default for SteamConfig {
    fn default() -> Self {
        Self {
            steam_path: None,
            user_id: None,
            proton_enabled: cfg!(not(windows)),
            proton_tool: "proton_experimental".to_string(),
            copy_artwork: true,
            backup_before_write: true,
        }
    }
}

impl Default for SavesConfig {
    fn default() -> Self {
        Self {
            ludusavi_manifest: None,
            custom_locations: BTreeMap::new(),
            disabled_locations: Vec::new(),
            backup_before_restore: true,
        }
    }
}

impl Default for CloudConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            provider: "webdav".to_string(),
            remote: None,
            folder: "GameSync".to_string(),
            rclone_path: None,
            remote_config_path: None,
            keep_versions: 5,
            auto_sync: false,
            config_sync: false,
        }
    }
}

impl Default for ArchiveConfig {
    fn default() -> Self {
        Self {
            backup_directory: None,
        }
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            schema_version: CONFIG_SCHEMA_VERSION,
            manual_folders: Vec::new(),
            metadata: MetadataConfig::default(),
            steam: SteamConfig::default(),
            saves: SavesConfig::default(),
            cloud: CloudConfig::default(),
            archive: ArchiveConfig::default(),
            onboarding_completed: false,
            updated_at: None,
            language: None,
        }
    }
}

fn default_schema_version() -> u32 {
    CONFIG_SCHEMA_VERSION
}

pub fn config_path(app: &AppHandle) -> Result<PathBuf, String> {
    crate::paths::config_dir(app).map(|dir| dir.join("config.json"))
}

pub fn load(app: &AppHandle) -> Result<AppConfig, String> {
    let path = config_path(app)?;
    if !path.exists() {
        return Ok(AppConfig::default());
    }
    let contents = fs::read_to_string(&path).map_err(|error| {
        i18n::t_with(Msg::ConfigReadFailed, args![
            "path" => path.display(),
            "error" => error,
        ])
    })?;
    let mut config: AppConfig = serde_json::from_str(&contents)
        .map_err(|error| i18n::t_error(Msg::ConfigInvalid, &error))?;
    config.schema_version = CONFIG_SCHEMA_VERSION;
    config.cloud.keep_versions = config.cloud.keep_versions.clamp(1, 5);
    Ok(config)
}

pub fn save(app: &AppHandle, config: &AppConfig) -> Result<(), String> {
    let mut config = config.clone();
    config.updated_at = Some(chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true));
    write(app, &config)
}

/// Grava sem carimbar `updated_at`: usado quando a configuração veio da nuvem e
/// precisa manter a data que a outra máquina deu a ela.
pub fn save_untouched(app: &AppHandle, config: &AppConfig) -> Result<(), String> {
    write(app, config)
}

fn write(app: &AppHandle, config: &AppConfig) -> Result<(), String> {
    let path = config_path(app)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| i18n::t_error(Msg::ConfigDirCreateFailed, &error))?;
    }
    let temporary = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(config)
        .map_err(|error| i18n::t_error(Msg::ConfigSerializeFailed, &error))?;
    fs::write(&temporary, json)
        .map_err(|error| i18n::t_error(Msg::ConfigWriteFailed, &error))?;
    fs::rename(&temporary, &path)
        .map_err(|error| i18n::t_error(Msg::ConfigFinishWriteFailed, &error))?;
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
        assert_eq!(config.cloud.keep_versions, 5);
        assert!(config.metadata.custom_artwork.is_empty());
    }
}
