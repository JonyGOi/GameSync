use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::args;
use crate::games::model::{Game, Launcher};
use crate::games::{util, ScanOutcome};
use crate::i18n::{self, Msg};

pub fn scan(outcome: &mut ScanOutcome) {
    let Some(manifests) = manifests_directory() else {
        return;
    };
    let Ok(entries) = fs::read_dir(&manifests) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|extension| extension.to_str()) != Some("item") {
            continue;
        }
        let Ok(contents) = fs::read_to_string(&path) else {
            continue;
        };
        match parse_manifest(&contents) {
            Ok(Some(game)) => {
                if Path::new(&game.install_path).is_dir() {
                    outcome.games.push(game);
                }
            }
            Ok(None) => {}
            Err(error) => {
                log::warn!("Manifesto Epic inválido {:?}: {error}", path);
                outcome.warn(
                    Launcher::Epic,
                    i18n::t_with(Msg::ScannerEpicManifestSkipped, args![
                        "path" => path.display(),
                        "error" => error,
                    ]),
                );
            }
        }
    }
}

fn manifests_directory() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        let program_data = std::env::var("ProgramData").ok()?;
        return Some(
            PathBuf::from(program_data)
                .join("Epic")
                .join("EpicGamesLauncher")
                .join("Data")
                .join("Manifests"),
        );
    }
    #[cfg(not(windows))]
    {
        None
    }
}

pub fn parse_manifest(contents: &str) -> Result<Option<Game>, String> {
    let value: Value =
        serde_json::from_str(contents).map_err(|error| i18n::t_error(Msg::ScannerJsonInvalid, &error))?;
    let object = value
        .as_object()
        .ok_or_else(|| i18n::t(Msg::ScannerEpicManifestInvalid, &[]))?;

    if object
        .get("bIsIncompleteInstall")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        return Ok(None);
    }

    let install_location = object
        .get("InstallLocation")
        .and_then(Value::as_str)
        .ok_or_else(|| "InstallLocation ausente".to_string())?;
    if !Path::new(install_location).is_dir() {
        return Ok(None);
    }

    let display_name = object
        .get("DisplayName")
        .or_else(|| object.get("AppName"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| util::humanize_folder_name(Path::new(install_location)));

    let mut game = Game::new(
        Launcher::Epic,
        display_name,
        util::canonical_display(Path::new(install_location)),
    );

    if let Some(app_name) = object.get("AppName").and_then(Value::as_str) {
        game = game.with_external_id(app_name);
    } else if let Some(catalog_id) = object.get("CatalogItemId").and_then(Value::as_str) {
        game = game.with_external_id(catalog_id);
    }

    if let Some(executable) = object.get("LaunchExecutable").and_then(Value::as_str) {
        if !executable.trim().is_empty() {
            game = game.with_executable(
                Path::new(install_location)
                    .join(executable)
                    .display()
                    .to_string(),
            );
        }
    }

    Ok(Some(game))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_epic_manifest() {
        let dir = tempfile::tempdir().unwrap();
        let manifest = serde_json::json!({
            "DisplayName": "Alan Wake 2",
            "InstallLocation": dir.path().display().to_string(),
            "AppName": "Ginger",
            "CatalogItemId": "catalog-123",
            "LaunchExecutable": "AlanWake2.exe",
            "bIsIncompleteInstall": false
        });
        let game = parse_manifest(&manifest.to_string()).unwrap().unwrap();
        assert_eq!(game.name, "Alan Wake 2");
        assert_eq!(game.external_id.as_deref(), Some("Ginger"));
        assert!(game.executable.unwrap().ends_with("AlanWake2.exe"));
    }
}
