use std::path::{Path, PathBuf};

use crate::games::model::{Game, Launcher};
use crate::games::{util, ScanOutcome};

pub fn scan(outcome: &mut ScanOutcome) {
    #[cfg(windows)]
    scan_windows(outcome);
    #[cfg(not(windows))]
    let _ = outcome;
}

#[cfg(windows)]
fn scan_windows(outcome: &mut ScanOutcome) {
    use super::registry;

    let mut entries = Vec::new();
    for root in registry::all_roots() {
        entries.extend(registry::read_tree(
            root,
            "SOFTWARE\\Blizzard Entertainment",
        ));
    }

    for entry in registry::unique_entries(entries) {
        let Some(install_path) = entry.value(&["InstallPath", "Install Path", "Path"]) else {
            continue;
        };
        if !Path::new(install_path).is_dir() {
            continue;
        }
        outcome.games.push(
            Game::new(
                Launcher::BattleNet,
                entry.key.clone(),
                util::canonical_display(Path::new(install_path)),
            )
            .with_external_id(entry.key),
        );
    }

    for (folder, name) in known_games() {
        if folder.is_dir()
            && !outcome
                .games
                .iter()
                .any(|game| Path::new(&game.install_path) == folder)
        {
            outcome.games.push(Game::new(
                Launcher::BattleNet,
                name.to_string(),
                util::canonical_display(&folder),
            ));
        }
    }
}

#[cfg(windows)]
fn known_games() -> Vec<(PathBuf, &'static str)> {
    let mut bases = Vec::new();
    if let Ok(base) = std::env::var("ProgramFiles(x86)") {
        bases.push(PathBuf::from(base));
    }
    if let Ok(base) = std::env::var("ProgramFiles") {
        bases.push(PathBuf::from(base));
    }
    let known = [
        ("World of Warcraft", "World of Warcraft"),
        ("World of Warcraft\\_retail_", "World of Warcraft"),
        ("Overwatch", "Overwatch 2"),
        ("Call of Duty", "Call of Duty"),
        ("Diablo IV", "Diablo IV"),
        ("StarCraft II", "StarCraft II"),
        ("Hearthstone", "Hearthstone"),
    ];
    let mut games = Vec::new();
    for base in bases {
        for (relative, name) in known {
            games.push((base.join(relative), name));
        }
    }
    games
}
