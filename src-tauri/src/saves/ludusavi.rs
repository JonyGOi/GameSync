use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::games::Game;

pub const MANIFEST_URL: &str =
    "https://raw.githubusercontent.com/mtkennerly/ludusavi-manifest/master/data/manifest.yaml";

#[derive(Debug, Deserialize)]
struct ManifestRoot {
    #[serde(default)]
    games: HashMap<String, ManifestGame>,
}

#[derive(Debug, Deserialize)]
struct ManifestGame {
    #[serde(default)]
    files: Vec<ManifestFile>,
}

#[derive(Debug, Deserialize)]
struct ManifestFile {
    path: String,
}

#[derive(Debug, Clone)]
pub struct Manifest {
    games: HashMap<String, Vec<String>>,
}

#[derive(Debug, Clone)]
pub struct PathContext {
    pub home: PathBuf,
    pub user_name: String,
    pub steam_user: String,
    pub proton_prefix: Option<PathBuf>,
}

impl Manifest {
    pub fn parse(contents: &str) -> Result<Self, String> {
        let root: ManifestRoot = serde_yaml::from_str(contents)
            .map_err(|error| format!("O manifesto Ludusavi está inválido: {error}"))?;
        let mut games = HashMap::with_capacity(root.games.len());
        for (name, game) in root.games {
            let paths: Vec<String> = game
                .files
                .into_iter()
                .map(|file| file.path.trim().to_string())
                .filter(|path| !path.is_empty())
                .collect();
            if !paths.is_empty() {
                games.insert(name, paths);
            }
        }
        if games.is_empty() {
            return Err("O manifesto Ludusavi não contém jogos.".to_string());
        }
        Ok(Self { games })
    }

    pub fn game_count(&self) -> usize {
        self.games.len()
    }

    pub fn find(&self, name: &str) -> Option<(&str, &[String])> {
        let wanted = normalize_name(name);
        if wanted.is_empty() {
            return None;
        }
        let mut best: Option<(&str, &[String], usize)> = None;
        for (candidate, paths) in &self.games {
            let normalized = normalize_name(candidate);
            if normalized == wanted {
                return Some((candidate.as_str(), paths.as_slice()));
            }
            if normalized.starts_with(&wanted) || wanted.starts_with(&normalized) {
                let distance = normalized.len().abs_diff(wanted.len());
                if best
                    .as_ref()
                    .map(|(_, _, current)| distance < *current)
                    .unwrap_or(true)
                {
                    best = Some((candidate.as_str(), paths.as_slice(), distance));
                }
            }
        }
        best.map(|(candidate, paths, _)| (candidate, paths))
    }
}

pub fn normalize_name(value: &str) -> String {
    let mut normalized = String::new();
    for character in value.chars().flat_map(char::to_lowercase) {
        if character.is_alphanumeric() {
            normalized.push(character);
        }
    }
    normalized
}

pub fn default_manifest_path(cache_dir: &Path) -> PathBuf {
    cache_dir.join("ludusavi").join("manifest.yaml")
}

pub fn load_manifest(path: &Path) -> Result<Manifest, String> {
    let contents = std::fs::read_to_string(path).map_err(|error| {
        format!(
            "Não foi possível ler o manifesto em {}: {error}",
            path.display()
        )
    })?;
    Manifest::parse(&contents)
}

pub fn context_for(game: &Game) -> PathContext {
    let home = home_dir();
    let user_name = std::env::var("USERNAME")
        .or_else(|_| std::env::var("USER"))
        .unwrap_or_else(|_| "player".to_string());
    let steam_user = std::env::var("STEAM_USER").unwrap_or_else(|_| "steamuser".to_string());
    PathContext {
        home,
        user_name,
        steam_user,
        proton_prefix: proton_prefix_for(game),
    }
}

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn proton_prefix_for(game: &Game) -> Option<PathBuf> {
    if cfg!(windows) {
        return None;
    }
    let app_id = game.steam_app_id?;
    let mut roots: Vec<PathBuf> = Vec::new();
    let install = PathBuf::from(&game.install_path);
    for ancestor in install.ancestors() {
        if ancestor
            .file_name()
            .map(|name| name.to_string_lossy().eq_ignore_ascii_case("steamapps"))
            .unwrap_or(false)
        {
            roots.push(ancestor.to_path_buf());
            break;
        }
    }
    for root in crate::games::scanners::steam::steam_roots() {
        roots.push(root.join("steamapps"));
    }
    for steamapps in roots {
        let prefix = steamapps
            .join("compatdata")
            .join(app_id.to_string())
            .join("pfx");
        if prefix.is_dir() {
            return Some(prefix);
        }
    }
    None
}

pub fn resolve_paths(game: &Game, patterns: &[String], context: &PathContext) -> Vec<PathBuf> {
    let mut resolved = Vec::new();
    for pattern in patterns {
        let expanded = expand_placeholders(pattern, game, context);
        let candidate = PathBuf::from(&expanded);
        let mapped = if cfg!(windows) {
            candidate
        } else if let Some(prefix) = context.proton_prefix.as_deref() {
            match map_windows_to_proton(&candidate, prefix) {
                Ok(mapped) => mapped,
                Err(_) => candidate,
            }
        } else {
            candidate
        };
        let text = mapped.to_string_lossy();
        if text.contains('*') || text.contains('?') || text.contains('[') {
            if let Ok(entries) = glob::glob(&text) {
                for entry in entries.flatten() {
                    if entry.exists() {
                        resolved.push(entry);
                    }
                }
            }
        } else if mapped.exists() {
            resolved.push(mapped);
        }
    }
    resolved.sort();
    resolved.dedup();
    resolved
}

pub fn expand_placeholders(pattern: &str, game: &Game, context: &PathContext) -> String {
    let username = context.user_name.as_str();
    let mut value = pattern.to_string();
    let replacements = [
        ("<base>", game.install_path.clone()),
        ("<home>", context.home.display().to_string()),
        ("<storeUserId>", context.steam_user.clone()),
        ("<osUserName>", username.to_string()),
        (
            "<winAppData>",
            format!("C:\\Users\\{username}\\AppData\\Roaming"),
        ),
        (
            "<winLocalAppData>",
            format!("C:\\Users\\{username}\\AppData\\Local"),
        ),
        (
            "<winDocuments>",
            format!("C:\\Users\\{username}\\Documents"),
        ),
        (
            "<winSavedGames>",
            format!("C:\\Users\\{username}\\Saved Games"),
        ),
        ("<winProgramData>", "C:\\ProgramData".to_string()),
        (
            "<xdgData>",
            context.home.join(".local/share").display().to_string(),
        ),
        (
            "<xdgConfig>",
            context.home.join(".config").display().to_string(),
        ),
        (
            "<xdgCache>",
            context.home.join(".cache").display().to_string(),
        ),
    ];
    for (token, replacement) in replacements {
        value = value.replace(token, &replacement);
    }
    value = value.replace(
        "%APPDATA%",
        &format!("C:\\Users\\{username}\\AppData\\Roaming"),
    );
    value = value.replace(
        "%LOCALAPPDATA%",
        &format!("C:\\Users\\{username}\\AppData\\Local"),
    );
    value = value.replace("%USERPROFILE%", &format!("C:\\Users\\{username}"));
    value = value.replace("%DOCUMENTS%", &format!("C:\\Users\\{username}\\Documents"));
    if let Some(rest) = value.strip_prefix("~/") {
        value = context.home.join(rest).display().to_string();
    } else if value == "~" {
        value = context.home.display().to_string();
    }
    value
}

pub fn map_windows_to_proton(path: &Path, prefix: &Path) -> Result<PathBuf, String> {
    let value = path.to_string_lossy().replace('\\', "/");
    let bytes = value.as_bytes();
    if bytes.len() < 3 || !bytes[0].is_ascii_alphabetic() || bytes[1] != b':' || bytes[2] != b'/' {
        return Err("O caminho não é absoluto do Windows.".to_string());
    }
    let mut rest = value[3..].trim_start_matches('/').split('/');
    let first = rest.next().unwrap_or_default();
    let mut components: Vec<String> = Vec::new();
    if first.eq_ignore_ascii_case("users") {
        let _profile = rest.next();
        components.push("users".to_string());
        components.push("steamuser".to_string());
    } else if !first.is_empty() {
        components.push(first.to_string());
    }
    for component in rest {
        if !component.is_empty() && component != "." && component != ".." {
            components.push(component.to_string());
        }
    }
    let mut mapped = prefix.join("drive_c");
    for component in components {
        mapped.push(component);
    }
    Ok(mapped)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::{Game, Launcher};

    fn context() -> PathContext {
        PathContext {
            home: PathBuf::from("/home/jony"),
            user_name: "Jony".to_string(),
            steam_user: "76561198000000000".to_string(),
            proton_prefix: Some(PathBuf::from("/tmp/pfx")),
        }
    }

    #[test]
    fn parses_ludusavi_files_and_finds_game() {
        let manifest = Manifest::parse(
            r#"
games:
  Elden Ring:
    files:
      - path: <winAppData>/EldenRing
      - path: <home>/.config/EldenRing
  Portal 2:
    files:
      - path: <base>/save
"#,
        )
        .unwrap();
        assert_eq!(manifest.game_count(), 2);
        let (name, paths) = manifest.find("Elden Ring").unwrap();
        assert_eq!(name, "Elden Ring");
        assert_eq!(paths.len(), 2);
    }

    #[test]
    fn expands_windows_placeholders() {
        let game = Game::new(
            Launcher::Steam,
            "Elden Ring".to_string(),
            "C:\\Games\\Elden Ring".to_string(),
        );
        let expanded = expand_placeholders("<winAppData>/EldenRing", &game, &context());
        assert_eq!(expanded, "C:\\Users\\Jony\\AppData\\Roaming/EldenRing");
        let documents = expand_placeholders("<winDocuments>\\Save", &game, &context());
        assert!(documents.contains("Documents"));
    }

    #[test]
    fn maps_windows_profile_to_proton_prefix() {
        let mapped = map_windows_to_proton(
            Path::new("C:\\Users\\SomeUser\\AppData\\Roaming\\EldenRing"),
            Path::new("/tmp/pfx"),
        )
        .unwrap();
        assert_eq!(
            mapped,
            PathBuf::from("/tmp/pfx/drive_c/users/steamuser/AppData/Roaming/EldenRing")
        );
        let other =
            map_windows_to_proton(Path::new("D:\\Games\\save.dat"), Path::new("/tmp/pfx")).unwrap();
        assert_eq!(other, PathBuf::from("/tmp/pfx/drive_c/Games/save.dat"));
    }
}
