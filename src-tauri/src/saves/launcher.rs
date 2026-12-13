//! Dados do launcher que acompanham cada snapshot de save.
//!
//! Um snapshot grava apenas os arquivos do jogo. Para ele ser útil em outro
//! computador, é preciso saber *o que* aquele save significa: o identificador
//! do jogo em cada launcher e o estado emulado da Steam (AppID, atalho e
//! Proton). Esse manifesto vai dentro da versão (`launcher.json`) e, ao
//! restaurar, é reaplicado no computador atual.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::args;
use crate::i18n::{self, Msg};

use crate::games::{Game, Launcher};

pub const MANIFEST_FILE: &str = "launcher.json";
pub const MANIFEST_SCHEMA: u32 = 1;

/// Estado emulado da Steam para um atalho criado pelo GameSync.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct SteamShortcutState {
    /// AppID não-Steam gravado no atalho (32 bits com sinal).
    pub shortcut_app_id: Option<i32>,
    /// AppID real da Steam, quando o jogo já pertence à loja.
    pub steam_app_id: Option<u32>,
    /// Nome do jogo que a Steam exibe.
    pub app_name: String,
    /// Caminho original do executável (referência; pode mudar de máquina).
    pub executable: Option<String>,
    /// Opções de inicialização (Proton, argumentos).
    pub launch_options: String,
    /// Usa Proton neste computador.
    pub proton: bool,
}

/// Dados do launcher gravados junto com uma versão de save.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LauncherManifest {
    pub schema_version: u32,
    /// Identificador do launcher (`steam`, `epic`, ...).
    pub launcher: String,
    /// Rótulo legível (`Steam`, `Epic Games`, ...).
    pub launcher_label: String,
    /// ID do jogo no launcher (AppID da Steam, catálogo da Epic...).
    pub external_id: Option<String>,
    pub steam_app_id: Option<u32>,
    pub install_path: Option<String>,
    pub executable: Option<String>,
    /// Nome do jogo, para exibir na interface.
    #[serde(default)]
    pub app_name: String,
    pub steam: Option<SteamShortcutState>,
    /// Demais dados de launcher coletados do jogo, para uso futuro.
    pub extra: BTreeMap<String, String>,
}

impl Default for LauncherManifest {
    fn default() -> Self {
        Self {
            schema_version: MANIFEST_SCHEMA,
            launcher: String::new(),
            launcher_label: String::new(),
            external_id: None,
            steam_app_id: None,
            install_path: None,
            executable: None,
            app_name: String::new(),
            steam: None,
            extra: BTreeMap::new(),
        }
    }
}

fn launcher_key(launcher: Launcher) -> String {
    launcher.id().to_string()
}

/// Monta o manifesto a partir do jogo e do atalho da Steam, quando existir.
pub fn from_game(game: &Game, shortcut: Option<&SteamShortcutState>) -> LauncherManifest {
    let mut extra = BTreeMap::new();
    if let Some(external) = &game.external_id {
        extra.insert("catalogId".to_string(), external.clone());
    }
    if let Some(steam_app_id) = game.steam_app_id {
        extra.insert("steamAppId".to_string(), steam_app_id.to_string());
    }
    LauncherManifest {
        schema_version: MANIFEST_SCHEMA,
        launcher: launcher_key(game.launcher),
        launcher_label: game.launcher_label.clone(),
        external_id: game.external_id.clone(),
        steam_app_id: game.steam_app_id,
        install_path: Some(game.install_path.clone()).filter(|value| !value.trim().is_empty()),
        executable: game.executable.clone(),
        app_name: game.name.clone(),
        steam: shortcut.cloned(),
        extra,
    }
}

pub fn write(version_dir: &Path, manifest: &LauncherManifest) -> Result<(), String> {
    let contents = serde_json::to_string_pretty(manifest)
        .map_err(|error| i18n::t_error(Msg::LauncherSerializeFailed, &error))?;
    fs::write(version_dir.join(MANIFEST_FILE), contents)
        .map_err(|error| i18n::t_error(Msg::LauncherWriteFailed, &error))
}

/// Lê o manifesto da versão. Versões antigas não têm o arquivo: devolve `None`.
pub fn read(version_dir: &Path) -> Option<LauncherManifest> {
    let path = version_dir.join(MANIFEST_FILE);
    let contents = fs::read_to_string(path).ok()?;
    match serde_json::from_str::<LauncherManifest>(&contents) {
        Ok(manifest) => Some(manifest),
        Err(error) => {
            log::warn!("Dados de launcher inválidos, ignorados: {error}");
            None
        }
    }
}

/// Compara o manifesto com o jogo atual e descreve o que difere.
pub fn differences(manifest: &LauncherManifest, game: &Game) -> Vec<String> {
    let mut changes = Vec::new();
    if !manifest.launcher.is_empty() && manifest.launcher != launcher_key(game.launcher) {
        changes.push(format!(
            "launcher: {} -> {}",
            manifest.launcher_label, game.launcher_label
        ));
    }
    if manifest.external_id.is_some() && manifest.external_id != game.external_id {
        changes.push(format!(
            "id do launcher: {} -> {}",
            manifest.external_id.as_deref().unwrap_or("nenhum"),
            game.external_id.as_deref().unwrap_or("nenhum")
        ));
    }
    if manifest.steam_app_id.is_some() && manifest.steam_app_id != game.steam_app_id {
        changes.push(i18n::t_with(Msg::LauncherSteamAppIdChange, args![
            "from" => manifest.steam_app_id.map(|id| id.to_string()).unwrap_or_else(|| "nenhum".to_string()),
            "to" => game.steam_app_id.map(|id| id.to_string()).unwrap_or_else(|| "nenhum".to_string()),
        ]));
    }
    changes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> Game {
        Game {
            id: "abc".to_string(),
            name: "Fortnite".to_string(),
            launcher: Launcher::Epic,
            launcher_label: "Epic Games".to_string(),
            install_path: "D:/Epic/Fortnite".to_string(),
            cover_url: None,
            executable: None,
            external_id: Some("fn".to_string()),
            steam_app_id: None,
            manual: false,
            sgdb_game_id: None,
            local_cover: None,
            local_hero: None,
            local_logo: None,
            local_icon: None,
        }
    }

    #[test]
    fn manifest_roundtrip_preserves_launcher_data() {
        let shortcut = SteamShortcutState {
            shortcut_app_id: Some(-1267991560),
            steam_app_id: None,
            app_name: "Fortnite".to_string(),
            executable: Some("D:/Epic/Fortnite/game.exe".to_string()),
            launch_options: String::new(),
            proton: false,
        };
        let manifest = from_game(&game(), Some(&shortcut));
        assert_eq!(manifest.launcher, "epic");
        assert_eq!(manifest.steam, Some(shortcut.clone()));
        let json = serde_json::to_string(&manifest).unwrap();
        let parsed: LauncherManifest = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, manifest);
    }

    #[test]
    fn missing_fields_fall_back_to_defaults() {
        let parsed: LauncherManifest = serde_json::from_str("{}").unwrap();
        assert_eq!(parsed.schema_version, MANIFEST_SCHEMA);
        assert!(parsed.steam.is_none());
    }

    #[test]
    fn differences_reports_steam_app_id_changes() {
        let mut manifest = from_game(&game(), None);
        manifest.steam_app_id = Some(1234);
        let changes = differences(&manifest, &game());
        // A mudança de AppID vem do catálogo (o texto muda com o idioma).
        let expected = i18n::t_with(
            Msg::LauncherSteamAppIdChange,
            args!["from" => "1234", "to" => "nenhum"],
        );
        assert!(changes.contains(&expected), "{changes:?}");
    }

    #[test]
    fn equal_manifests_have_no_differences() {
        let manifest = from_game(&game(), None);
        assert!(differences(&manifest, &game()).is_empty());
    }
}
