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
        for path in [
            "SOFTWARE\\Rockstar Games",
            "SOFTWARE\\WOW6432Node\\Rockstar Games",
        ] {
            entries.extend(registry::read_tree(root, path));
        }
        for entry in registry::read_tree(
            root,
            "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall",
        ) {
            let publisher = entry
                .value(&["Publisher", "Manufacturer"])
                .unwrap_or_default()
                .to_lowercase();
            if publisher.contains("rockstar") {
                entries.push(entry);
            }
        }
    }

    let mut seen = std::collections::BTreeSet::new();
    for entry in registry::unique_entries(entries) {
        let Some(install_path) = entry.value(&[
            "InstallFolder",
            "InstallLocation",
            "Install Dir",
            "InstallDir",
            "Path",
        ]) else {
            continue;
        };
        let cleaned = util::clean_windows_path(install_path);
        if !Path::new(&cleaned).is_dir() {
            continue;
        }
        let path = util::canonical_display(Path::new(&cleaned));
        if seen.insert(path.to_lowercase()) {
            add_game(outcome, Path::new(&path));
        }
    }

    for base in program_files_roots() {
        let root = base.join("Rockstar Games");
        let Ok(entries) = std::fs::read_dir(root) else {
            continue;
        };
        for entry in entries.flatten() {
            if !entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false) {
                continue;
            }
            if is_helper_folder(&entry.file_name().to_string_lossy()) {
                continue;
            }
            let path = util::canonical_display(&entry.path());
            if seen.insert(path.to_lowercase()) {
                add_game(outcome, Path::new(&path));
            }
        }
    }
}

#[cfg(windows)]
fn program_files_roots() -> Vec<PathBuf> {
    ["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432"]
        .into_iter()
        .filter_map(std::env::var_os)
        .map(PathBuf::from)
        .collect()
}

#[cfg(windows)]
fn is_helper_folder(folder: &str) -> bool {
    let lower = folder.to_lowercase();
    lower.contains("social club")
        || lower.contains("rockstar games launcher")
        || lower.contains("redistributable")
        || lower == "launcher"
}

#[cfg(windows)]
fn add_game(outcome: &mut ScanOutcome, install_path: &Path) {
    let folder = install_path
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_default();
    if is_helper_folder(&folder) {
        return;
    }
    let (name, executable) = game_identity(&folder, install_path);
    let mut game = Game::new(
        Launcher::Rockstar,
        name,
        util::canonical_display(install_path),
    );
    if let Some(executable) = executable {
        game = game.with_executable(executable.display().to_string());
    }
    outcome.games.push(game);
}

#[cfg(windows)]
fn game_identity(folder: &str, root: &Path) -> (String, Option<PathBuf>) {
    let lower = folder.to_lowercase();
    let known: &[(&str, &str, &[&str])] = &[
        (
            "grand theft auto v enhanced",
            "Grand Theft Auto V Enhanced",
            &["GTA5_Enhanced.exe", "GTA5.exe"],
        ),
        (
            "grand theft auto v",
            "Grand Theft Auto V",
            &["GTA5.exe", "PlayGTAV.exe"],
        ),
        ("grand theft auto iv", "Grand Theft Auto IV", &["GTAIV.exe"]),
        (
            "red dead redemption 2",
            "Red Dead Redemption 2",
            &["RDR2.exe"],
        ),
        ("red dead redemption", "Red Dead Redemption", &["RDR.exe"]),
        (
            "l.a. noire",
            "L.A. Noire",
            &["LANoire.exe", "LANLauncher.exe"],
        ),
        ("max payne 3", "Max Payne 3", &["MaxPayne3.exe"]),
        ("bully", "Bully: Scholarship Edition", &["Bully.exe"]),
        (
            "grand theft auto san andreas",
            "Grand Theft Auto: San Andreas",
            &["gta-sa.exe", "gta_sa.exe"],
        ),
        (
            "grand theft auto vice city",
            "Grand Theft Auto: Vice City",
            &["gta-vc.exe", "gta_vc.exe"],
        ),
        (
            "grand theft auto iii",
            "Grand Theft Auto III",
            &["gta3.exe"],
        ),
        ("midnight club 2", "Midnight Club 2", &["mc2.exe"]),
        ("the warriors", "The Warriors", &["warriors.exe"]),
        ("manhunt 2", "Manhunt 2", &["Manhunt2.exe"]),
    ];
    if let Some((_, name, candidates)) = known.iter().find(|(key, _, _)| lower.contains(key)) {
        let executable = candidates
            .iter()
            .find_map(|candidate| find_file_case_insensitive(root, candidate))
            .or_else(|| find_best_executable(root));
        return ((*name).to_string(), executable);
    }
    (util::humanize_folder_name(root), find_best_executable(root))
}

#[cfg(windows)]
fn find_file_case_insensitive(root: &Path, name: &str) -> Option<PathBuf> {
    walkdir::WalkDir::new(root)
        .max_depth(4)
        .into_iter()
        .filter_map(Result::ok)
        .find(|entry| {
            entry.file_type().is_file()
                && entry
                    .file_name()
                    .to_string_lossy()
                    .eq_ignore_ascii_case(name)
        })
        .map(|entry| entry.into_path())
}

#[cfg(windows)]
fn find_best_executable(root: &Path) -> Option<PathBuf> {
    let ignored = [
        "socialclub",
        "launcher",
        "unins",
        "setup",
        "crash",
        "report",
        "helper",
        "dx",
        "vcredist",
        "dotnet",
    ];
    walkdir::WalkDir::new(root)
        .max_depth(5)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
        .filter(|entry| {
            entry
                .path()
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("exe"))
        })
        .filter(|entry| {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            !ignored.iter().any(|word| name.contains(word))
        })
        .max_by_key(|entry| entry.metadata().map(|metadata| metadata.len()).unwrap_or(0))
        .map(|entry| entry.into_path())
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn recognizes_rockstar_titles_without_guessing_from_exe() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("Grand Theft Auto V");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("GTA5.exe"), b"x").unwrap();
        let (name, executable) = game_identity("Grand Theft Auto V", &root);
        assert_eq!(name, "Grand Theft Auto V");
        assert!(executable.unwrap().ends_with("GTA5.exe"));
    }
}
