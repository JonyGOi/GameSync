use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

use super::model::Launcher;

pub fn stable_id(launcher: Launcher, install_path: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(launcher.id().as_bytes());
    hasher.update(b"\0");
    hasher.update(normalize_for_compare(install_path).as_bytes());
    hex::encode(hasher.finalize())[..20].to_string()
}

pub fn normalize_for_compare(path: &str) -> String {
    let cleaned = clean_windows_path(path);
    let replaced = cleaned.replace('\\', "/");
    #[cfg(windows)]
    {
        replaced.trim_end_matches('/').to_lowercase()
    }
    #[cfg(not(windows))]
    {
        replaced.trim_end_matches('/').to_string()
    }
}

pub fn clean_windows_path(path: &str) -> String {
    #[cfg(windows)]
    {
        if let Some(rest) = path.strip_prefix("\\\\?\\UNC\\") {
            return format!("\\\\{rest}");
        }
        if let Some(rest) = path.strip_prefix("\\\\?\\") {
            return rest.to_string();
        }
    }
    path.to_string()
}

pub fn canonical_display(path: &Path) -> String {
    let raw = path
        .canonicalize()
        .unwrap_or_else(|_| path.to_path_buf())
        .display()
        .to_string();
    clean_windows_path(&raw)
}

pub fn humanize_folder_name(path: &Path) -> String {
    let raw = path
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| path.display().to_string());
    humanize_name(&raw)
}

pub fn humanize_name(raw: &str) -> String {
    let cleaned = raw.trim().replace(['_', '-'], " ");
    let cleaned = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    if cleaned.is_empty() {
        return raw.to_string();
    }
    if cleaned.chars().any(|character| character.is_uppercase()) {
        return cleaned;
    }
    cleaned
        .split(' ')
        .map(|word| {
            let mut characters = word.chars();
            match characters.next() {
                Some(first) => format!("{}{}", first.to_uppercase(), characters.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn existing_dir(path: impl AsRef<Path>) -> Option<PathBuf> {
    let path = path.as_ref();
    if path.is_dir() {
        Some(path.canonicalize().unwrap_or_else(|_| path.to_path_buf()))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_is_stable_and_scoped_by_launcher() {
        let first = stable_id(Launcher::Steam, "/games/Portal 2");
        let second = stable_id(Launcher::Steam, "/games/Portal 2");
        let different = stable_id(Launcher::Epic, "/games/Portal 2");
        assert_eq!(first, second);
        assert_ne!(first, different);
    }

    #[cfg(windows)]
    #[test]
    fn strips_verbatim_prefixes_from_display_paths() {
        assert_eq!(clean_windows_path("\\\\?\\D:\\Games"), "D:\\Games");
        assert_eq!(
            clean_windows_path("\\\\?\\UNC\\server\\share"),
            "\\\\server\\share"
        );
    }

    #[test]
    fn humanizes_lowercase_folder_slugs() {
        assert_eq!(humanize_name("hollow-knight"), "Hollow Knight");
        assert_eq!(humanize_name("DOOM_Eternal"), "DOOM Eternal");
    }
}
