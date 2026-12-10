use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Launcher {
    Steam,
    Epic,
    Gog,
    Ea,
    Ubisoft,
    Rockstar,
    Xbox,
    BattleNet,
    Heroic,
    Legendary,
    Itch,
    Manual,
}

impl Launcher {
    pub fn id(self) -> &'static str {
        match self {
            Self::Steam => "steam",
            Self::Epic => "epic",
            Self::Gog => "gog",
            Self::Ea => "ea",
            Self::Ubisoft => "ubisoft",
            Self::Rockstar => "rockstar",
            Self::Xbox => "xbox",
            Self::BattleNet => "battlenet",
            Self::Heroic => "heroic",
            Self::Legendary => "legendary",
            Self::Itch => "itch",
            Self::Manual => "manual",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Steam => "Steam",
            Self::Epic => "Epic Games",
            Self::Gog => "GOG",
            Self::Ea => "EA App",
            Self::Ubisoft => "Ubisoft Connect",
            Self::Rockstar => "Rockstar Games",
            Self::Xbox => "Xbox / Game Pass",
            Self::BattleNet => "Battle.net",
            Self::Heroic => "Heroic",
            Self::Legendary => "Legendary",
            Self::Itch => "itch.io",
            Self::Manual => "Pasta manual",
        }
    }

    pub fn priority(self) -> u8 {
        match self {
            Self::Steam => 0,
            Self::Epic => 1,
            Self::Gog => 2,
            Self::Ea => 3,
            Self::Ubisoft => 4,
            Self::Rockstar => 5,
            Self::Xbox => 6,
            Self::BattleNet => 7,
            Self::Heroic => 8,
            Self::Legendary => 9,
            Self::Itch => 10,
            Self::Manual => 11,
        }
    }
}

impl std::fmt::Display for Launcher {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.label())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Game {
    pub id: String,
    pub name: String,
    pub launcher: Launcher,
    pub launcher_label: String,
    pub install_path: String,
    pub cover_url: Option<String>,
    pub executable: Option<String>,
    pub external_id: Option<String>,
    pub steam_app_id: Option<u32>,
    pub manual: bool,
    #[serde(default)]
    pub sgdb_game_id: Option<u64>,
    #[serde(default)]
    pub local_cover: Option<String>,
    #[serde(default)]
    pub local_hero: Option<String>,
    #[serde(default)]
    pub local_logo: Option<String>,
    #[serde(default)]
    pub local_icon: Option<String>,
}

impl Game {
    pub fn new(launcher: Launcher, name: String, install_path: String) -> Self {
        let id = crate::games::util::stable_id(launcher, &install_path);
        Self {
            id,
            name,
            launcher,
            launcher_label: launcher.label().to_string(),
            install_path,
            cover_url: None,
            executable: None,
            external_id: None,
            steam_app_id: None,
            manual: launcher == Launcher::Manual,
            sgdb_game_id: None,
            local_cover: None,
            local_hero: None,
            local_logo: None,
            local_icon: None,
        }
    }

    pub fn with_cover(mut self, cover_url: impl Into<String>) -> Self {
        self.cover_url = Some(cover_url.into());
        self
    }

    pub fn with_executable(mut self, executable: impl Into<String>) -> Self {
        self.executable = Some(executable.into());
        self
    }

    pub fn with_external_id(mut self, external_id: impl Into<String>) -> Self {
        let external_id = external_id.into();
        if !external_id.trim().is_empty() {
            self.external_id = Some(external_id);
        }
        self
    }

    pub fn with_steam_app_id(mut self, steam_app_id: u32) -> Self {
        self.steam_app_id = Some(steam_app_id);
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanWarning {
    pub launcher: Option<Launcher>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanReport {
    pub games: Vec<Game>,
    pub warnings: Vec<ScanWarning>,
    pub scanned_at: String,
    pub manual_folders: Vec<String>,
}
