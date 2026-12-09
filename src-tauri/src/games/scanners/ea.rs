use std::path::Path;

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
        for path in [
            "SOFTWARE\\Electronic Arts\\EA Games",
            "SOFTWARE\\Electronic Arts\\EA Desktop",
        ] {
            entries.extend(registry::read_tree(root, path));
        }
    }

    for entry in registry::unique_entries(entries) {
        let Some(install_path) = entry.value(&[
            "Install Dir",
            "InstallDir",
            "InstallLocation",
            "Install Path",
        ]) else {
            continue;
        };
        if !Path::new(install_path).is_dir() {
            continue;
        }
        let name = entry
            .value(&["DisplayName", "GameName", "Name"])
            .map(str::to_string)
            .unwrap_or_else(|| util::humanize_folder_name(Path::new(install_path)));
        let mut game = Game::new(
            Launcher::Ea,
            name,
            util::canonical_display(Path::new(install_path)),
        );
        if let Some(id) = entry.value(&["ContentId", "contentId", "GameId"]) {
            game = game.with_external_id(id);
        }
        if let Some(executable) = entry.value(&["Exe", "Executable"]) {
            game = game.with_executable(executable);
        }
        outcome.games.push(game);
    }
}
