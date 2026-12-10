use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Serialize;
use walkdir::{DirEntry, WalkDir};

use super::util;

const MAX_DEPTH: usize = 6;
const MAX_DIRECTORIES: usize = 40_000;
const MAX_CANDIDATES: usize = 250;
const MIN_EXECUTABLE_BYTES: u64 = 16 * 1024;

const SKIPPED_DIRECTORIES: &[&str] = &[
    "$recycle.bin",
    "system volume information",
    "windows",
    "winsxs",
    "node_modules",
    "__pycache__",
    ".git",
    "redist",
    "redistributables",
    "_commonredist",
    "directx",
    "vcredist",
    "easyanticheat",
    "battleye",
    "crashreport",
    "crashreports",
    "installer",
    "installers",
    "setup",
    "docs",
    "documentation",
    "samples",
    "support",
    "workshop",
    "shadercache",
    "temp",
    "tmp",
    "cache",
    "logs",
    "backup",
    "backups",
    "mods",
    "editor",
    "tools",
    "sdk",
];

const GENERIC_PARENT_DIRECTORIES: &[&str] = &[
    "bin", "binaries", "win64", "win32", "x64", "x86", "linux64", "linux", "shipping", "release",
    "build",
];

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderScanCandidate {
    pub path: String,
    pub name: String,
    pub executable: String,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderScanReport {
    pub root: String,
    pub games: Vec<FolderScanCandidate>,
    pub scanned_directories: usize,
    pub truncated: bool,
}

struct FoundExecutable {
    root: PathBuf,
    executable: PathBuf,
    score: i32,
}

pub fn scan(path: impl AsRef<Path>) -> Result<FolderScanReport, String> {
    let requested = path.as_ref();
    if !requested.is_dir() {
        return Err(format!(
            "A pasta não existe ou não pode ser acessada: {}",
            requested.display()
        ));
    }

    let root = requested
        .canonicalize()
        .unwrap_or_else(|_| requested.to_path_buf());
    let mut found: Vec<FoundExecutable> = Vec::new();
    let mut scanned_directories = 0usize;
    let mut truncated = false;

    let walker = WalkDir::new(&root)
        .max_depth(MAX_DEPTH)
        .follow_links(false)
        .into_iter()
        .filter_entry(|entry| should_visit(entry, &root));

    for entry in walker {
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => continue,
        };
        if entry.file_type().is_dir() {
            scanned_directories += 1;
            if scanned_directories >= MAX_DIRECTORIES {
                truncated = true;
                break;
            }
            continue;
        }
        if !entry.file_type().is_file() || !is_game_executable(entry.path()) {
            continue;
        }

        let candidate_root = game_root(entry.path(), &root);
        let score = executable_score(entry.path(), &candidate_root);
        found.push(FoundExecutable {
            root: candidate_root,
            executable: entry.path().to_path_buf(),
            score,
        });
    }

    let mut grouped: BTreeMap<String, FoundExecutable> = BTreeMap::new();
    for candidate in found {
        let key = util::normalize_for_compare(&candidate.root.display().to_string());
        match grouped.get(&key) {
            Some(existing) if existing.score >= candidate.score => {}
            _ => {
                grouped.insert(key, candidate);
            }
        }
    }

    let mut games: Vec<FolderScanCandidate> = grouped
        .into_values()
        .map(|candidate| {
            let name = util::humanize_folder_name(&candidate.root);
            let executable = util::canonical_display(&candidate.executable);
            let kind = detect_kind(&candidate.root, &candidate.executable).to_string();
            FolderScanCandidate {
                path: util::canonical_display(&candidate.root),
                name,
                executable,
                kind,
            }
        })
        .collect();

    games.sort_by(|left, right| {
        left.name
            .to_lowercase()
            .cmp(&right.name.to_lowercase())
            .then_with(|| left.path.cmp(&right.path))
    });

    if games.len() > MAX_CANDIDATES {
        games.truncate(MAX_CANDIDATES);
        truncated = true;
    }

    log::info!(
        "Varredura de pasta concluída em {}: {} jogos, {} diretórios",
        root.display(),
        games.len(),
        scanned_directories
    );

    Ok(FolderScanReport {
        root: util::canonical_display(&root),
        games,
        scanned_directories,
        truncated,
    })
}

fn should_visit(entry: &DirEntry, root: &Path) -> bool {
    if entry.path() == root {
        return true;
    }
    if entry.depth() == 0 {
        return true;
    }
    if entry.file_type().is_symlink() {
        return false;
    }
    let Some(name) = entry.file_name().to_str() else {
        return true;
    };
    if name.starts_with('.') {
        return false;
    }
    if !entry.file_type().is_dir() {
        return true;
    }
    let name = name.to_lowercase();
    !is_skipped_directory(&name)
}

fn is_skipped_directory(name: &str) -> bool {
    SKIPPED_DIRECTORIES.contains(&name)
        || name == "proton"
        || name.starts_with("proton ")
        || name.starts_with("proton-")
        || name.starts_with("steamlinuxruntime")
        || name.starts_with("steam linux runtime")
        || name == "steamworks common redistributables"
        || name == "steam controller configs"
        || name == "steamvr"
}

fn is_game_executable(path: &Path) -> bool {
    let Some(extension) = path.extension().and_then(|value| value.to_str()) else {
        return false;
    };
    let extension = extension.to_ascii_lowercase();
    if !matches!(
        extension.as_str(),
        "exe" | "appimage" | "x86_64" | "x86" | "run"
    ) {
        return false;
    }

    let Some(name) = path
        .file_stem()
        .and_then(|value| value.to_str())
        .map(|value| value.to_ascii_lowercase())
    else {
        return false;
    };
    if name.is_empty() || is_helper_executable(&name) {
        return false;
    }

    path.metadata()
        .map(|metadata| metadata.is_file() && metadata.len() >= MIN_EXECUTABLE_BYTES)
        .unwrap_or(false)
}

fn is_helper_executable(name: &str) -> bool {
    let normalized = name.replace(['-', ' '], "_");
    normalized.starts_with("unins")
        || normalized.starts_with("setup")
        || normalized.starts_with("install")
        || normalized.starts_with("vc_redist")
        || normalized.starts_with("vcredist")
        || normalized.starts_with("dxsetup")
        || normalized.starts_with("dxwebsetup")
        || normalized.starts_with("directx")
        || normalized.starts_with("dotnet")
        || normalized.starts_with("oalinst")
        || normalized.starts_with("physx")
        || normalized.starts_with("dpinst")
        || normalized.ends_with("_setup")
        || normalized.ends_with("_installer")
        || normalized.contains("unitycrashhandler")
        || normalized.contains("crashpad")
        || normalized.contains("crashreport")
        || normalized.contains("easyanticheat")
        || normalized.contains("battleye")
}

fn game_root(executable: &Path, scan_root: &Path) -> PathBuf {
    let mut root = executable.parent().unwrap_or(scan_root).to_path_buf();
    while root != scan_root && root.parent() != Some(scan_root) {
        let Some(parent) = root.parent() else {
            break;
        };
        let Some(name) = root.file_name().and_then(|value| value.to_str()) else {
            break;
        };
        if !GENERIC_PARENT_DIRECTORIES.contains(&name.to_ascii_lowercase().as_str()) {
            break;
        }
        root = parent.to_path_buf();
    }

    while root != scan_root {
        let Some(parent) = root.parent() else {
            break;
        };
        let same_name = match (
            root.file_name().and_then(|value| value.to_str()),
            parent.file_name().and_then(|value| value.to_str()),
        ) {
            (Some(current), Some(ancestor)) => {
                normalize_name(current) == normalize_name(ancestor)
                    && !normalize_name(current).is_empty()
            }
            _ => false,
        };
        if !same_name {
            break;
        }
        root = parent.to_path_buf();
    }
    root
}

fn normalize_name(value: &str) -> String {
    value
        .chars()
        .filter(|character| character.is_alphanumeric())
        .flat_map(|character| character.to_lowercase())
        .collect()
}

fn executable_score(executable: &Path, root: &Path) -> i32 {
    let folder = root
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let stem = executable
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let folder_compact: String = folder
        .chars()
        .filter(|character| character.is_alphanumeric())
        .collect();
    let stem_compact: String = stem
        .chars()
        .filter(|character| character.is_alphanumeric())
        .collect();

    let mut score = 0;
    if !folder_compact.is_empty() && folder_compact == stem_compact {
        score += 45;
    } else if !folder_compact.is_empty()
        && (folder_compact.contains(&stem_compact) || stem_compact.contains(&folder_compact))
    {
        score += 22;
    }
    if stem.contains("launcher") {
        score -= 8;
    }
    if matches!(
        stem.as_str(),
        "game" | "start" | "play" | "run" | "launch" | "client"
    ) {
        score -= 4;
    }

    let size = executable
        .metadata()
        .map(|metadata| metadata.len())
        .unwrap_or(0);
    if size >= 20 * 1024 * 1024 {
        score += 22;
    } else if size >= 2 * 1024 * 1024 {
        score += 14;
    } else if size >= 256 * 1024 {
        score += 6;
    }

    let relative_depth = executable
        .strip_prefix(root)
        .map(|relative| relative.components().count())
        .unwrap_or(1);
    score -= relative_depth.saturating_sub(1) as i32;
    score
}

fn detect_kind(root: &Path, executable: &Path) -> &'static str {
    if root.join("steam_appid.txt").is_file() {
        return "Steam";
    }
    if root.join("UnityPlayer.dll").is_file() {
        return "Unity";
    }
    if root.join("Engine").is_dir() {
        return "Unreal Engine";
    }
    if root.join("game").join("bin").is_dir() || root.join("hl2.exe").is_file() {
        return "Source";
    }
    if root.join("Data").join("Skyrim.esm").is_file() {
        return "Bethesda";
    }
    let data_suffix = executable
        .file_stem()
        .and_then(|value| value.to_str())
        .map(|value| format!("{value}_Data"));
    if let Some(suffix) = data_suffix {
        if root.join(suffix).is_dir() {
            return "Unity";
        }
    }
    "Executável"
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn write_game_executable(path: &Path) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, vec![0u8; (MIN_EXECUTABLE_BYTES + 1) as usize]).unwrap();
    }

    #[test]
    fn finds_games_nested_below_bin_folders() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        write_game_executable(&root.join("Portal 2").join("Portal2.exe"));
        write_game_executable(&root.join("Hades").join("x64").join("Hades.exe"));
        write_game_executable(&root.join("_CommonRedist").join("setup.exe"));

        let report = scan(root).unwrap();
        let names: Vec<&str> = report.games.iter().map(|game| game.name.as_str()).collect();
        assert_eq!(names, vec!["Hades", "Portal 2"]);
        assert!(report.games.iter().all(|game| game.kind == "Executável"));
    }

    #[test]
    fn groups_multiple_executables_into_the_same_game() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        write_game_executable(&root.join("Celeste").join("Celeste.exe"));
        write_game_executable(&root.join("Celeste").join("CelesteLauncher.exe"));
        write_game_executable(&root.join("Celeste").join("bin").join("helper.exe"));

        let report = scan(root).unwrap();
        assert_eq!(report.games.len(), 1);
        assert_eq!(report.games[0].name, "Celeste");
        assert!(report.games[0].executable.ends_with("Celeste.exe"));
    }

    #[test]
    fn collapses_nested_folders_with_the_same_game_name() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        write_game_executable(&root.join("eFootball").join("Settings.exe"));
        write_game_executable(
            &root
                .join("eFootball")
                .join("eFootball")
                .join("Binaries")
                .join("Win64")
                .join("eFootball.exe"),
        );

        let report = scan(root).unwrap();
        assert_eq!(report.games.len(), 1);
        assert_eq!(report.games[0].name, "eFootball");
        assert!(report.games[0].path.ends_with("eFootball"));
        assert!(report.games[0].executable.ends_with("eFootball.exe"));
    }

    #[test]
    fn ignores_installers_and_redistributables() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        write_game_executable(&root.join("Game").join("Game.exe"));
        write_game_executable(&root.join("Game").join("UnityCrashHandler64.exe"));
        write_game_executable(&root.join("Game").join("unins000.exe"));

        let report = scan(root).unwrap();
        assert_eq!(report.games.len(), 1);
        assert_eq!(report.games[0].name, "Game");
    }

    #[test]
    fn rejects_missing_directories() {
        let directory = tempfile::tempdir().unwrap();
        assert!(scan(directory.path().join("missing")).is_err());
    }
}
