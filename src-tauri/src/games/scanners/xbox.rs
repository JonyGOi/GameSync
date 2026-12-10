use crate::games::model::{Game, Launcher};
use crate::games::{util, ScanOutcome};

pub fn scan(outcome: &mut ScanOutcome) {
    #[cfg(windows)]
    scan_windows(outcome);
    #[cfg(not(windows))]
    let _ = outcome;
}

/// Emuladores de títulos Xbox (Anthem/xenia-go) guardam os saves em
/// `data/titles/<id>/saves` dentro da própria instalação. A pasta "XboxGames"
/// já é tratada acima; aqui olhamos as raízes configuradas pelo usuário.
#[cfg(windows)]
fn scan_emulator_titles(outcome: &mut ScanOutcome, roots: &[std::path::PathBuf]) {
    for root in roots {
        let Ok(entries) = std::fs::read_dir(root) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() || !is_emulator_title(&path) {
                continue;
            }
            let name = emulator_title_name(&path);
            if outcome.games.iter().any(|game| {
                game.install_path
                    .eq_ignore_ascii_case(&util::canonical_display(&path))
            }) {
                continue;
            }
            outcome.games.push(Game::new(
                Launcher::Xbox,
                name,
                util::canonical_display(&path),
            ));
        }
    }
}

/// Varre as raízes escolhidas manualmente procurando títulos do emulador
/// (ex.: `D:\Games\(Forza Horizon 2) Anthem_1.0.0.64_x64__8wekyb3d8bbwe`).
#[cfg(windows)]
pub fn scan_custom_roots(outcome: &mut ScanOutcome, roots: &[String]) {
    let roots: Vec<std::path::PathBuf> = roots.iter().map(std::path::PathBuf::from).collect();
    scan_emulator_titles(outcome, &roots);
}

#[cfg(not(windows))]
pub fn scan_custom_roots(_outcome: &mut ScanOutcome, _roots: &[String]) {}

/// "\\(Forza Horizon 2) Anthem_1.0.0.64_x64__8wekyb3d8bbwe" -> "Forza Horizon 2".
#[cfg(windows)]
fn emulator_title_name(path: &std::path::Path) -> String {
    let raw = path
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_default();
    let inner = raw
        .strip_prefix('(')
        .map(|rest| match rest.split_once(')') {
            Some((inside, _)) => inside.to_string(),
            None => rest.to_string(),
        });
    let without_parens = inner.clone().unwrap_or_else(|| raw.clone());
    if inner.map(|value| value.trim().is_empty()).unwrap_or(true) {
        // Sem o selo entre parênteses, o resto é o pacote do emulador
        // ("Anthem_1.0.0.64_x64__8wekyb3d8bbwe").
        let head = without_parens
            .split('_')
            .next()
            .unwrap_or(&without_parens)
            .to_string();
        return util::humanize_name(&head);
    }
    util::humanize_name(&without_parens)
}

#[cfg(windows)]
fn is_emulator_title(path: &std::path::Path) -> bool {
    let titles = path.join("data").join("titles");
    let Ok(entries) = std::fs::read_dir(titles) else {
        return false;
    };
    entries
        .flatten()
        .any(|entry| entry.path().join("saves").is_dir())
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
