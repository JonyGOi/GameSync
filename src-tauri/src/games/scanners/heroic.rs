use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::args;
use crate::games::model::{Game, Launcher};
use crate::games::{util, ScanOutcome};
use crate::i18n::{self, Msg};

const CACHE_FILES: &[&str] = &[
    "legendary_library.json",
    "gog_library.json",
    "sideload_apps.json",
];

pub fn scan(outcome: &mut ScanOutcome) {
    for root in heroic_roots() {
        let cache = root.join("store_cache");
        for file_name in CACHE_FILES {
            let path = cache.join(file_name);
            let Ok(contents) = fs::read_to_string(&path) else {
                continue;
            };
            match parse_library(&contents) {
                Ok(games) => {
                    for game in games {
                        if Path::new(&game.install_path).is_dir() {
                            outcome.games.push(game);
                        }
                    }
                }
                Err(error) => {
                    outcome.warn(
                        Launcher::Heroic,
                        i18n::t_with(Msg::ScannerHeroicSkipped, args![
                            "path" => path.display(),
                            "error" => error,
                        ]),
                    );
                }
            }
        }
    }
}

fn heroic_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Ok(config_home) = std::env::var("XDG_CONFIG_HOME") {
        roots.push(PathBuf::from(config_home).join("heroic"));
    }
    if let Some(home) = dirs::home_dir() {
        roots.push(home.join(".config/heroic"));
        roots.push(home.join(".var/app/com.heroicgameslauncher.hgl/config/heroic"));
    }
    roots.sort();
    roots.dedup();
    roots
}

pub fn parse_library(contents: &str) -> Result<Vec<Game>, String> {
    let value: Value =
        serde_json::from_str(contents).map_err(|error| i18n::t_error(Msg::ScannerJsonInvalid, &error))?;
    let mut entries = Vec::new();
    collect_entries(&value, &mut entries);

    let mut games = Vec::new();
    for entry in entries {
        let Some(object) = entry.as_object() else {
            continue;
        };
        let install_path = object
            .get("install_path")
            .or_else(|| object.get("installPath"))
            .or_else(|| object.get("path"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|path| !path.is_empty());
        let Some(install_path) = install_path else {
            continue;
        };

        if object
            .get("is_installed")
            .or_else(|| object.get("isInstalled"))
            .and_then(Value::as_bool)
            == Some(false)
        {
            continue;
        }

        let title = object
            .get("title")
            .or_else(|| object.get("name"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|name| !name.is_empty());
        let name = title
            .map(str::to_string)
            .unwrap_or_else(|| util::humanize_folder_name(Path::new(install_path)));

        let mut game = Game::new(
            Launcher::Heroic,
            name,
            util::canonical_display(Path::new(install_path)),
        );

        let external_id = object
            .get("app_name")
            .or_else(|| object.get("appName"))
            .or_else(|| object.get("id"))
            .and_then(|value| match value {
                Value::String(text) => Some(text.clone()),
                Value::Number(number) => Some(number.to_string()),
                _ => None,
            });
        if let Some(external_id) = external_id {
            game = game.with_external_id(external_id);
        }

        if let Some(executable) = object.get("executable").and_then(Value::as_str) {
            if !executable.trim().is_empty() {
                game = game.with_executable(executable);
            }
        }

        games.push(game);
    }
    Ok(games)
}

fn collect_entries<'a>(value: &'a Value, entries: &mut Vec<&'a Value>) {
    match value {
        Value::Array(items) => {
            for item in items {
                if looks_like_game(item) {
                    entries.push(item);
                } else {
                    collect_entries(item, entries);
                }
            }
        }
        Value::Object(map) => {
            if looks_like_game(value) {
                entries.push(value);
                return;
            }
            for key in ["library", "games", "sideload_apps", "sideloadApps"] {
                if let Some(child) = map.get(key) {
                    collect_entries(child, entries);
                }
            }
        }
        _ => {}
    }
}

fn looks_like_game(value: &Value) -> bool {
    let Some(object) = value.as_object() else {
        return false;
    };
    (object.contains_key("install_path") || object.contains_key("installPath"))
        && (object.contains_key("title")
            || object.contains_key("name")
            || object.contains_key("app_name"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_heroic_legendary_cache() {
        let dir = tempfile::tempdir().unwrap();
        let payload = serde_json::json!({
            "library": [
                {
                    "app_name": "Control",
                    "title": "Control Ultimate Edition",
                    "install_path": dir.path().display().to_string(),
                    "is_installed": true,
                    "executable": "Control.exe"
                },
                {
                    "app_name": "NotInstalled",
                    "title": "Not Installed",
                    "install_path": "/caminho/que/nao/existe",
                    "is_installed": false
                }
            ]
        });
        let games = parse_library(&payload.to_string()).unwrap();
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].name, "Control Ultimate Edition");
        assert_eq!(games[0].external_id.as_deref(), Some("Control"));
    }

    #[test]
    fn accepts_camel_case_install_path() {
        let dir = tempfile::tempdir().unwrap();
        let payload = serde_json::json!({
            "games": [{
                "appName": "camel-game",
                "title": "Camel Game",
                "installPath": dir.path().display().to_string()
            }]
        });
        let games = parse_library(&payload.to_string()).unwrap();
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].external_id.as_deref(), Some("camel-game"));
    }

    #[test]
    fn parses_heroic_gog_games_container() {
        let dir = tempfile::tempdir().unwrap();
        let payload = serde_json::json!({
            "games": [{
                "app_name": "1207658691",
                "title": "The Witcher 3",
                "install_path": dir.path().display().to_string()
            }]
        });
        let games = parse_library(&payload.to_string()).unwrap();
        assert_eq!(games[0].name, "The Witcher 3");
    }
}
