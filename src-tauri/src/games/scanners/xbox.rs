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
    use std::path::Path;

    for letter in b'A'..=b'Z' {
        let drive = format!("{}:\\XboxGames", letter as char);
        let root = Path::new(&drive);
        let Ok(entries) = std::fs::read_dir(root) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let name = util::humanize_folder_name(&path);
            outcome.games.push(Game::new(
                Launcher::Xbox,
                name,
                util::canonical_display(&path),
            ));
        }
    }
}
