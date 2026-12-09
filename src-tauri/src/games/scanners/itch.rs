use std::fs;
use std::path::PathBuf;

use crate::games::model::{Game, Launcher};
use crate::games::{util, ScanOutcome};

pub fn scan(outcome: &mut ScanOutcome) {
    for root in app_roots() {
        let Ok(entries) = fs::read_dir(&root) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let Some(file_name) = path.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            if file_name.starts_with('.') {
                continue;
            }
            let game = Game::new(
                Launcher::Itch,
                util::humanize_folder_name(&path),
                util::canonical_display(&path),
            )
            .with_external_id(file_name);
            outcome.games.push(game);
        }
    }
}

fn app_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Some(home) = dirs::home_dir() {
        #[cfg(windows)]
        {
            if let Ok(appdata) = std::env::var("APPDATA") {
                roots.push(PathBuf::from(appdata).join("itch/apps"));
            }
            if let Ok(localappdata) = std::env::var("LOCALAPPDATA") {
                roots.push(PathBuf::from(localappdata).join("itch/apps"));
            }
            roots.push(home.join("itch/apps"));
        }
        #[cfg(not(windows))]
        {
            roots.push(home.join(".config/itch/apps"));
            roots.push(home.join(".local/share/itch/apps"));
            roots.push(home.join("itch/apps"));
            roots.push(home.join(".var/app/io.itch.itch/config/itch/apps"));
        }
    }
    roots.sort();
    roots.dedup();
    roots.into_iter().filter(|path| path.is_dir()).collect()
}
