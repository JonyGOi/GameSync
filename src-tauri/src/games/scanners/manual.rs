use std::path::Path;

use crate::args;
use crate::games::model::{Game, Launcher};
use crate::games::{util, ScanOutcome};
use crate::i18n::{self, Msg};

pub fn scan(manual_folders: &[String], outcome: &mut ScanOutcome) {
    for folder in manual_folders {
        let path = Path::new(folder);
        let Some(path) = util::existing_dir(path) else {
            outcome.warn(
                Launcher::Manual,
                i18n::t_with(Msg::ScannerManualFolderNotFound, args!["folder" => folder]),
            );
            continue;
        };
        let name = util::humanize_folder_name(&path);
        let game = Game::new(Launcher::Manual, name, util::canonical_display(&path));
        outcome.games.push(game);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_existing_manual_folders_only() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("My Indie Game");
        std::fs::create_dir(&folder).unwrap();

        let mut outcome = ScanOutcome::new();
        scan(
            &[
                folder.display().to_string(),
                dir.path().join("missing").display().to_string(),
            ],
            &mut outcome,
        );
        assert_eq!(outcome.games.len(), 1);
        assert_eq!(outcome.games[0].name, "My Indie Game");
        assert_eq!(outcome.warnings.len(), 1);
    }
}
