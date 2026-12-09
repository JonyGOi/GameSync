use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::games::model::{Game, Launcher};
use crate::games::vdf::{self, Value};
use crate::games::ScanOutcome;

const SKIPPED_APP_NAMES: &[&str] = &[
    "Steamworks Common Redistributables",
    "Steam Linux Runtime",
    "Steam Linux Runtime 1.0 (scout)",
    "Steam Linux Runtime 2.0 (soldier)",
    "Steam Linux Runtime 3.0 (sniper)",
    "Proton Experimental",
    "Proton EasyAntiCheat Runtime",
    "Proton BattlEye Runtime",
];

pub fn scan(outcome: &mut ScanOutcome) {
    for root in steam_roots() {
        let steamapps = root.join("steamapps");
        if !steamapps.is_dir() {
            continue;
        }
        for library in discover_libraries(&root) {
            scan_library(&library, outcome);
        }
    }
}

fn steam_roots() -> Vec<PathBuf> {
    let mut roots = BTreeSet::new();

    #[cfg(windows)]
    {
        if let Some(path) = windows_steam_path() {
            roots.insert(path);
        }
        for variable in ["ProgramFiles(x86)", "ProgramFiles"] {
            if let Ok(base) = std::env::var(variable) {
                roots.insert(PathBuf::from(base).join("Steam"));
            }
        }
    }

    #[cfg(not(windows))]
    {
        if let Some(home) = dirs::home_dir() {
            for relative in [
                ".steam/steam",
                ".local/share/Steam",
                ".var/app/com.valvesoftware.Steam/.local/share/Steam",
                ".var/app/com.valvesoftware.Steam/data/Steam",
                "snap/steam/common/.local/share/Steam",
            ] {
                roots.insert(home.join(relative));
            }
        }
    }

    roots.into_iter().filter(|path| path.is_dir()).collect()
}

#[cfg(windows)]
fn windows_steam_path() -> Option<PathBuf> {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;
    let key = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey("Software\\Valve\\Steam")
        .ok()?;
    let path: String = key.get_value("SteamPath").ok()?;
    Some(PathBuf::from(path))
}

pub fn discover_libraries(root: &Path) -> Vec<PathBuf> {
    let mut libraries = BTreeSet::new();
    libraries.insert(root.to_path_buf());

    for relative in ["steamapps/libraryfolders.vdf", "config/libraryfolders.vdf"] {
        let path = root.join(relative);
        let Ok(contents) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(document) = vdf::parse(&contents) else {
            continue;
        };
        for library in vdf::library_paths(&document) {
            libraries.insert(PathBuf::from(library));
        }
    }

    libraries
        .into_iter()
        .filter(|path| path.is_dir())
        .collect()
}

fn scan_library(library: &Path, outcome: &mut ScanOutcome) {
    let steamapps = library.join("steamapps");
    let Ok(entries) = fs::read_dir(&steamapps) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        let Some(file_name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if !file_name.starts_with("appmanifest_") || !file_name.ends_with(".acf") {
            continue;
        }
        let Ok(contents) = fs::read_to_string(&path) else {
            log::warn!("Não foi possível ler o manifesto Steam {:?}", path);
            continue;
        };
        match parse_manifest_for_library(&contents, Some(library)) {
            Ok(Some(game)) => {
                if Path::new(&game.install_path).is_dir() {
                    outcome.games.push(game);
                }
            }
            Ok(None) => {}
            Err(error) => {
                log::warn!("Manifesto Steam inválido {:?}: {error}", path);
                outcome.warn(
                    Launcher::Steam,
                    format!("Manifesto ignorado ({}): {error}", path.display()),
                );
            }
        }
    }
}

#[cfg(test)]
pub fn parse_manifest(contents: &str) -> Result<Option<Game>, String> {
    parse_manifest_for_library(contents, None)
}

fn parse_manifest_for_library(
    contents: &str,
    library_root: Option<&Path>,
) -> Result<Option<Game>, String> {
    let document = vdf::parse(contents)?;
    let app_state = document
        .get("AppState")
        .ok_or_else(|| "bloco AppState ausente".to_string())?;

    let app_id = field(app_state, "appid")
        .and_then(|value| value.parse::<u32>().ok())
        .ok_or_else(|| "appid ausente ou inválido".to_string())?;

    if let Some(flags) = field(app_state, "StateFlags").and_then(|value| value.parse::<u32>().ok()) {
        if flags & 4 == 0 {
            return Ok(None);
        }
    }

    let name = field(app_state, "name")
        .map(str::to_string)
        .unwrap_or_else(|| format!("App {app_id}"));
    if SKIPPED_APP_NAMES
        .iter()
        .any(|skipped| name.eq_ignore_ascii_case(skipped))
    {
        return Ok(None);
    }

    let install_dir = field(app_state, "installdir")
        .ok_or_else(|| "installdir ausente".to_string())?;

    let install_path = match library_root {
        Some(library) => library
            .join("steamapps")
            .join("common")
            .join(&install_dir),
        None => PathBuf::from(&install_dir),
    };

    let cover = format!(
        "https://cdn.cloudflare.steamstatic.com/steam/apps/{app_id}/library_600x900.jpg"
    );

    Ok(Some(
        Game::new(
            Launcher::Steam,
            name,
            install_path.display().to_string(),
        )
        .with_cover(cover)
        .with_external_id(app_id.to_string())
        .with_steam_app_id(app_id),
    ))
}

fn field<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MANIFEST: &str = r#"
        "AppState"
        {
            "appid" "620"
            "name" "Portal 2"
            "StateFlags" "4"
            "installdir" "Portal 2"
        }
    "#;

    #[test]
    fn parses_a_steam_manifest() {
        let game = parse_manifest(MANIFEST).unwrap().unwrap();
        assert_eq!(game.name, "Portal 2");
        assert_eq!(game.steam_app_id, Some(620));
        assert!(game.install_path.ends_with("Portal 2"));
        assert!(game.cover_url.unwrap().contains("/620/"));
    }

    #[test]
    fn ignores_incomplete_installations_and_runtimes() {
        let incomplete = MANIFEST.replace("\"4\"", "\"2\"");
        assert!(parse_manifest(&incomplete).unwrap().is_none());

        let runtime = MANIFEST
            .replace("Portal 2", "Steamworks Common Redistributables")
            .replace("620", "228980");
        assert!(parse_manifest(&runtime).unwrap().is_none());
    }
}
