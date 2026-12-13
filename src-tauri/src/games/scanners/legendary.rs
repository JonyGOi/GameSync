use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::args;
use crate::games::model::{Game, Launcher};
use crate::games::{util, ScanOutcome};
use crate::i18n::{self, Msg};

pub fn scan(outcome: &mut ScanOutcome) {
    let Some(path) = installed_file() else {
        return;
    };
    let Ok(contents) = fs::read_to_string(&path) else {
        return;
    };
    match parse_installed(&contents) {
        Ok(games) => {
            for game in games {
                if Path::new(&game.install_path).is_dir() {
                    outcome.games.push(game);
                }
            }
        }
        Err(error) => outcome.warn(
            Launcher::Legendary,
            i18n::t_with(Msg::ScannerLegendarySkipped, args![
                "path" => path.display(),
                "error" => error,
            ]),
        ),
    }
}

fn installed_file() -> Option<PathBuf> {
    if let Ok(config_home) = std::env::var("XDG_CONFIG_HOME") {
        let candidate = PathBuf::from(config_home).join("legendary/installed.json");
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    let candidate = dirs::home_dir()?.join(".config/legendary/installed.json");
    candidate.is_file().then_some(candidate)
}

pub fn parse_installed(contents: &str) -> Result<Vec<Game>, String> {
    let value: Value =
        serde_json::from_str(contents).map_err(|error| i18n::t_error(Msg::ScannerJsonInvalid, &error))?;
    let object = value
        .as_object()
        .ok_or_else(|| i18n::t(Msg::ScannerLegendaryListInvalid, &[]))?;

    let mut games = Vec::new();
    for (app_name, entry) in object {
        let Some(info) = entry.as_object() else {
            continue;
        };
        let Some(install_path) = info
            .get("install_path")
            .or_else(|| info.get("installPath"))
            .and_then(Value::as_str)
        else {
            continue;
        };
        let name = info
            .get("title")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| util::humanize_folder_name(Path::new(install_path)));

        let mut game = Game::new(
            Launcher::Legendary,
            name,
            util::canonical_display(Path::new(install_path)),
        )
        .with_external_id(app_name);

        if let Some(executable) = info.get("executable").and_then(Value::as_str) {
            if !executable.trim().is_empty() {
                game = game.with_executable(executable);
            }
        }
        games.push(game);
    }
    Ok(games)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_legendary_installed_list() {
        let payload = serde_json::json!({
            "Control": {
                "title": "Control",
                "install_path": "/games/Control",
                "executable": "Control.exe"
            }
        });
        let games = parse_installed(&payload.to_string()).unwrap();
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].external_id.as_deref(), Some("Control"));
        assert_eq!(games[0].launcher, Launcher::Legendary);
    }
}
