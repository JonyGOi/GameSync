pub mod battlenet;
pub mod ea;
pub mod epic;
pub mod gog;
pub mod heroic;
pub mod itch;
pub mod legendary;
pub mod manual;
pub mod rockstar;
pub mod steam;
pub mod ubisoft;
pub mod xbox;

#[cfg(windows)]
mod registry;

use super::model::{Game, ScanWarning};

pub struct ScanOutcome {
    pub games: Vec<Game>,
    pub warnings: Vec<ScanWarning>,
}

impl ScanOutcome {
    pub fn new() -> Self {
        Self {
            games: Vec::new(),
            warnings: Vec::new(),
        }
    }

    pub fn warn(&mut self, launcher: super::model::Launcher, message: impl Into<String>) {
        self.warnings.push(ScanWarning {
            launcher: Some(launcher),
            message: message.into(),
        });
    }
}

impl Default for ScanOutcome {
    fn default() -> Self {
        Self::new()
    }
}
