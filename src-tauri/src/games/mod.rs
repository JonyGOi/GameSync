pub mod folder_scan;
mod model;
pub mod scanners;
mod util;
pub mod vdf;

use std::collections::BTreeMap;

#[allow(unused_imports)]
pub use model::{Game, Launcher, ScanReport, ScanWarning};
use scanners::{
    battlenet, ea, epic, gog, heroic, itch, legendary, manual, rockstar, steam, ubisoft, xbox,
    ScanOutcome,
};

pub fn scan_all(manual_folders: &[String]) -> ScanReport {
    let mut outcome = ScanOutcome::new();

    steam::scan(&mut outcome);
    #[cfg(windows)]
    xbox::scan_custom_roots(&mut outcome, manual_folders);
    epic::scan(&mut outcome);
    gog::scan(&mut outcome);
    ea::scan(&mut outcome);
    ubisoft::scan(&mut outcome);
    rockstar::scan(&mut outcome);
    xbox::scan(&mut outcome);
    battlenet::scan(&mut outcome);
    heroic::scan(&mut outcome);
    legendary::scan(&mut outcome);
    itch::scan(&mut outcome);
    manual::scan(manual_folders, &mut outcome);

    let games = deduplicate(outcome.games);
    log::info!(
        "Varredura concluída: {} jogos, {} avisos",
        games.len(),
        outcome.warnings.len()
    );

    ScanReport {
        games,
        warnings: outcome.warnings,
        scanned_at: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        manual_folders: manual_folders.to_vec(),
    }
}

fn deduplicate(games: Vec<Game>) -> Vec<Game> {
    let mut by_path: BTreeMap<String, Game> = BTreeMap::new();

    for game in games {
        let key = util::normalize_for_compare(&game.install_path);
        match by_path.get_mut(&key) {
            Some(existing) => {
                let replace = game.launcher.priority() < existing.launcher.priority();
                if replace {
                    let cover = existing.cover_url.take();
                    let mut replacement = game;
                    if replacement.cover_url.is_none() {
                        replacement.cover_url = cover;
                    }
                    *existing = replacement;
                } else if existing.cover_url.is_none() {
                    existing.cover_url = game.cover_url;
                }
            }
            None => {
                by_path.insert(key, game);
            }
        }
    }

    let mut games: Vec<Game> = by_path.into_values().collect();
    games.sort_by(|left, right| {
        left.name
            .to_lowercase()
            .cmp(&right.name.to_lowercase())
            .then_with(|| left.launcher.cmp(&right.launcher))
    });
    games
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicate_paths_prefer_the_real_store_over_manual() {
        let steam = Game::new(Launcher::Steam, "Portal 2".into(), "/games/Portal 2".into())
            .with_cover("cover");
        let manual = Game::new(
            Launcher::Manual,
            "Portal 2".into(),
            "/games/Portal 2".into(),
        );
        let games = deduplicate(vec![manual, steam]);
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].launcher, Launcher::Steam);
        assert_eq!(games[0].cover_url.as_deref(), Some("cover"));
    }
}
