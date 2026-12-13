use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::args;
use crate::games::Game;
use crate::i18n::{self, Msg};

pub const MANIFEST_URL: &str =
    "https://raw.githubusercontent.com/mtkennerly/ludusavi-manifest/master/data/manifest.yaml";

/// Entrada de cada jogo no manifesto oficial. Os caminhos de save ficam em um
/// mapa "caminho => informações", inclusive os do registro do Windows.
#[derive(Debug, Deserialize)]
struct ManifestGame {
    #[serde(default)]
    alias: Option<String>,
    #[serde(default)]
    files: HashMap<String, serde_yaml::Value>,
    #[serde(default)]
    registry: HashMap<String, serde_yaml::Value>,
}

#[derive(Debug, Deserialize)]
struct FileInfo {
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    when: Option<serde_yaml::Value>,
}

#[derive(Debug, Deserialize)]
struct WhenRules {
    #[serde(default)]
    os: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Manifest {
    games: HashMap<String, Vec<String>>,
    searched: HashMap<String, Vec<String>>,
    aliases: HashMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct PathContext {
    pub home: PathBuf,
    pub user_name: String,
    pub steam_user: String,
    pub proton_prefix: Option<PathBuf>,
}

fn current_os() -> &'static str {
    if cfg!(windows) {
        "windows"
    } else if cfg!(target_os = "macos") {
        "mac"
    } else {
        "linux"
    }
}

fn rules_match(value: &serde_yaml::Value) -> bool {
    let rules: Vec<WhenRules> = match value.clone() {
        serde_yaml::Value::Sequence(items) => items
            .into_iter()
            .filter_map(|item| serde_yaml::from_value::<WhenRules>(item).ok())
            .collect(),
        other => serde_yaml::from_value::<WhenRules>(other)
            .map(|rule| vec![rule])
            .unwrap_or_default(),
    };
    if rules.is_empty() {
        return true;
    }
    let os = current_os();
    rules.iter().any(|rule| {
        rule.os
            .as_deref()
            .map(|value| value.eq_ignore_ascii_case(os))
            .unwrap_or(true)
    })
}

fn is_save_path(tags: &[String], path: &str) -> bool {
    let lower = path.to_lowercase();
    if lower.contains("/playtime") || lower.ends_with("/steam_autocloud.vdf") {
        return false;
    }
    tags.is_empty() || tags.iter().any(|tag| tag == "save")
}

impl Manifest {
    pub fn parse(contents: &str) -> Result<Self, String> {
        let root: HashMap<String, ManifestGame> = serde_yaml::from_str(contents)
            .map_err(|error| i18n::t_error(Msg::LudusaviManifestInvalid, &error))?;
        let mut games: HashMap<String, Vec<String>> = HashMap::with_capacity(root.len());
        let mut searched: HashMap<String, Vec<String>> = HashMap::with_capacity(root.len());
        let mut aliases = HashMap::new();
        for (name, game) in root {
            if let Some(alias) = game.alias {
                let alias_key = normalize_name(&alias);
                if !alias_key.is_empty() {
                    aliases.insert(alias_key, name.clone());
                }
            }
            let mut paths: Vec<String> = Vec::new();
            for (path, value) in &game.files {
                let info = FileInfo::deserialize(value).unwrap_or(FileInfo {
                    tags: Vec::new(),
                    when: None,
                });
                if !is_save_path(&info.tags, path) {
                    continue;
                }
                if let Some(when) = info.when.as_ref() {
                    if !rules_match(when) {
                        continue;
                    }
                }
                let trimmed = path.trim().to_string();
                if !trimmed.is_empty() {
                    paths.push(trimmed);
                }
            }
            for (key, value) in &game.registry {
                let key = key.trim();
                if key.is_empty() || !key.starts_with("HKEY_") {
                    continue;
                }
                let info = FileInfo::deserialize(value).unwrap_or(FileInfo {
                    tags: Vec::new(),
                    when: None,
                });
                if !is_save_path(&info.tags, key) {
                    continue;
                }
                if let Some(when) = info.when.as_ref() {
                    if !rules_match(when) {
                        continue;
                    }
                }
                paths.push(format!(
                    "<{}Registry>/{}",
                    current_os(),
                    key.replace('\\', "/")
                ));
            }
            let normalized = normalize_name(&name);
            if !normalized.is_empty() {
                searched.insert(normalized, paths.clone());
            }
            if !paths.is_empty() {
                games.insert(name, paths);
            }
        }
        if games.is_empty() {
            return Err(i18n::t(Msg::LudusaviManifestNoGames, &[]));
        }
        Ok(Self {
            games,
            searched,
            aliases,
        })
    }

    pub fn game_count(&self) -> usize {
        self.games.len()
    }

    pub fn find<'a>(&'a self, name: &'a str) -> Option<(&'a str, &'a [String])> {
        let wanted = normalize_name(name);
        if wanted.is_empty() {
            return None;
        }
        if let Some(paths) = self.searched.get(&wanted) {
            if !paths.is_empty() {
                let label = self.name_for(&wanted).unwrap_or(name);
                return Some((label, paths.as_slice()));
            }
        }

        // Alias bidirecional: o título que só traz a outra grafia do nome
        // aponta para o registro que guarda os saves de fato.
        let mut targets: Vec<(&str, String)> = Vec::new();
        if let Some(alias) = self.aliases.get(&wanted) {
            targets.push((alias.as_str(), normalize_name(alias)));
        }
        for (key, name) in &self.aliases {
            if normalize_name(name) == wanted {
                targets.push((name.as_str(), key.clone()));
            }
        }
        for (alias, key) in targets {
            if let Some(paths) = self.searched.get(&key) {
                if !paths.is_empty() {
                    return Some((alias, paths.as_slice()));
                }
            }
        }
        // Parciais e sufixos: "Elden Ring" -> "ELDEN RING Deluxe Edition",
        // "Fall Guys" -> "Fall Guys: Ultimate Knockout". Jogos sem save no
        // manifesto (quando o nome aparece e em outros títulos) não entram.
        let mut best: Option<(&str, &[String], usize)> = None;
        for (candidate, paths) in &self.games {
            let normalized = normalize_name(candidate);
            if normalized.starts_with(&wanted) {
                if paths.is_empty() {
                    continue;
                }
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

    fn name_for<'a>(&'a self, normalized: &str) -> Option<&'a str> {
        self.games
            .keys()
            .find(|candidate| normalize_name(candidate) == normalized)
            .map(|candidate| candidate.as_str())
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

fn compact(value: &str) -> String {
    value
        .chars()
        .flat_map(char::to_lowercase)
        .filter(|character| character.is_alphanumeric())
        .collect()
}

/// Locais de save conhecidos que o manifesto oficial não cobre (ou cobre de
/// forma incompleta), como os saves locais de jogos da Epic/anti-cheat e a
/// pasta de títulos de emuladores de Xbox (Anthem/xenia-go).
pub fn builtin_locations(game: &Game) -> Vec<String> {
    let mut locations = Vec::new();
    match compact(&game.name).as_str() {
        "fortnite" => locations.extend([
            "<winLocalAppData>/FortniteGame/Saved/SaveGames".to_string(),
            "<winLocalAppData>/FortniteGame/Saved/Config/WindowsClient".to_string(),
            "<winLocalAppData>/FortniteGame/Saved/Cloud".to_string(),
        ]),
        "fallguys" => {
            locations.push("<localAppDataLow>/Mediatonic/FallGuys_client".to_string());
        }
        "forzahorizon" | "forzahorizon2" => {
            if let Some(path) = xbox_emulator_titles(game, "1A96545B") {
                locations.push(path);
            }
        }
        "forzahorizon5" => {
            locations.push("<winLocalAppData>/ForzaHorizon5/CmsCache".to_string());
        }
        _ => {}
    }
    locations
}

/// Procura a pasta de saves de títulos Xbox dentro da instalação do jogo
/// (ex.: Anthem/xenia-go guarda os saves em data/titles/<id>/saves).
fn xbox_emulator_titles(game: &Game, title_id: &str) -> Option<String> {
    let base = PathBuf::from(&game.install_path);
    let candidates = [
        base.join("data")
            .join("titles")
            .join(title_id)
            .join("saves"),
        base.join("data")
            .join("titles")
            .join(title_id)
            .join("content"),
    ];
    candidates
        .into_iter()
        .find(|path| path.is_dir())
        .map(|path| path.display().to_string())
}

static MANIFEST_CACHE: std::sync::Mutex<Option<(PathBuf, u64, std::sync::Arc<Manifest>)>> =
    std::sync::Mutex::new(None);

/// Devolve o manifesto já interpretado. O `Arc` evita copiar o mapa de 21 mil
/// jogos a cada consulta (a cópia custava ~12 ms por jogo).
pub fn load_manifest_cached(path: &Path) -> Result<std::sync::Arc<Manifest>, String> {
    let stamp = std::fs::metadata(path)
        .ok()
        .and_then(|meta| meta.modified().ok())
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|since| since.as_secs())
        .unwrap_or(0);
    if let Ok(cache) = MANIFEST_CACHE.lock() {
        if let Some((cached_path, cached_stamp, manifest)) = cache.as_ref() {
            if cached_path == path && *cached_stamp == stamp {
                return Ok(std::sync::Arc::clone(manifest));
            }
        }
    }
    let contents = std::fs::read_to_string(path).map_err(|error| {
        i18n::t_with(Msg::LudusaviManifestReadFailed, args![
            "path" => path.display(),
            "error" => error,
        ])
    })?;
    let manifest = std::sync::Arc::new(Manifest::parse(&contents)?);
    if let Ok(mut cache) = MANIFEST_CACHE.lock() {
        *cache = Some((path.to_path_buf(), stamp, std::sync::Arc::clone(&manifest)));
    }
    Ok(manifest)
}

pub fn load_manifest(path: &Path) -> Result<Manifest, String> {
    // O Manifesto Ludusavi tem ~17 MB e mais de 20 mil jogos: interpretar isso
    // leva cerca de 0,8 s. Como cada jogo da biblioteca consulta o manifesto, o
    // backup completo relia e reinterpretava o arquivo inteiro ~24 vezes
    // (quase 20 segundos de CPU travando a janela). Aqui ele é lido uma vez e
    // reaproveitado enquanto o arquivo não mudar.
    load_manifest_cached(path).map(|manifest| (*manifest).clone())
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
        // Chaves de registro são ignoradas (o backup cobre apenas pastas e
        // arquivos do sistema).
        if expanded.starts_with("HKEY_") {
            continue;
        }
        // Placeholder que não conhecemos (ex.: <osUserName2>, <winDocuments2>):
        // melhor ignorar do que tentar abrir um caminho inválido.
        if expanded.contains('<') && expanded.contains('>') {
            continue;
        }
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
            "<localAppDataLow>",
            format!("C:\\Users\\{username}\\AppData\\LocalLow"),
        ),
        (
            "<winAppDataLow>",
            format!("C:\\Users\\{username}\\AppData\\LocalLow"),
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
        ("<winPublic>", "C:\\Users\\Public".to_string()),
        ("<winDir>", "C:\\Windows".to_string()),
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
        (
            "<xdgHome>",
            context.home.join(".share").display().to_string(),
        ),
    ];
    for (token, replacement) in replacements {
        value = value.replace(token, &replacement);
    }
    for token in [
        "<winRegistry>",
        "<windowsRegistry>",
        "<linuxRegistry>",
        "<macRegistry>",
    ] {
        value = value.replace(token, "");
    }
    // "<root>" é a raiz da Steam/proton; nos saves nativos é a própria raiz
    // do prefixo, então o caminho sem esse token já é o que interessa.
    value = value.replace("<root>/", "").replace("<root>", "");
    value = value.replace(
        "%APPDATA%",
        &format!("C:\\Users\\{username}\\AppData\\Roaming"),
    );
    value = value.replace(
        "%LOCALAPPDATA%",
        &format!("C:\\Users\\{username}\\AppData\\Local"),
    );
    value = value.replace("%USERPROFILE%", &format!("C:\\Users\\{username}"));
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
        return Err(i18n::t(Msg::LudusaviPathNotWindowsAbsolute, &[]));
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
    fn manifesto_em_cache_evita_releitura() {
        let path = Path::new(r"C:\Users\Jony\Downloads\GameSync-data\cache\ludusavi\manifest.yaml");
        if !path.exists() {
            eprintln!("manifesto ausente; teste de cache ignorado.");
            return;
        }
        // A primeira leitura paga o custo de interpretar ~17 MB.
        let start = std::time::Instant::now();
        let first = load_manifest_cached(path).expect("primeira leitura");
        let cold = start.elapsed();
        // As seguintes só compartilham o manifesto já interpretado: o backup
        // consulta uma vez por jogo, e sem cache isso levava ~19s para 24 jogos.
        let start = std::time::Instant::now();
        for _ in 0..24 {
            let again = load_manifest_cached(path).expect("leitura em cache");
            assert_eq!(again.game_count(), first.game_count());
        }
        let warm = start.elapsed();
        println!("frio={cold:?} 24_em_cache={warm:?}");
        assert!(
            warm * 10 < cold,
            "o cache deveria ser bem mais rápido que reinterpretar o manifesto"
        );
    }

    #[test]
    fn parses_ludusavi_files_and_finds_game() {
        let manifest = Manifest::parse(
            r#"
"Elden Ring":
  files:
    "<winAppData>/EldenRing": {}
    "<home>/.config/EldenRing": {}
    "<winAppData>/EldenRing/GraphicsConfig.xml":
      tags:
        - config
    "<home>/.config/EldenRing/playtime": {}
"Portal 2":
  files:
    "<base>/save": {}
"#,
        )
        .unwrap();
        assert_eq!(manifest.game_count(), 2);
        let (name, paths) = manifest.find("Elden Ring").unwrap();
        assert_eq!(name, "Elden Ring");
        assert_eq!(paths.len(), 2);
        assert!(paths.iter().all(|path| !path.contains("playtime")));
        let (_, paths) = manifest.find("Portal").unwrap();
        assert_eq!(paths.len(), 1);
    }

    #[test]
    fn filters_other_platforms_and_reads_registry() {
        let manifest = Manifest::parse(
            r#"
"Example Game":
  files:
    "/steam/userdata/1/save":
      when:
        - os: linux
    "<winAppData>/ExampleGame":
      when:
        - os: windows
"Xbox Game":
  registry:
    HKEY_CURRENT_USER/SOFTWARE/Example/Save:
      tags:
        - save
"#,
        )
        .unwrap();
        let (_, paths) = manifest.find("Example Game").unwrap();
        let expected = if cfg!(windows) {
            "<winAppData>/ExampleGame"
        } else {
            "/steam/userdata/1/save"
        };
        assert_eq!(paths, &[expected.to_string()]);
        let (_, registry) = manifest.find("Xbox Game").unwrap();
        assert!(
            registry[0].starts_with("<windowsRegistry>")
                || registry[0].starts_with("<linuxRegistry>")
                || registry[0].starts_with("<macRegistry>")
        );
        assert!(registry[0].ends_with("HKEY_CURRENT_USER/SOFTWARE/Example/Save"));
    }

    #[test]
    fn resolves_aliases_and_missing_games() {
        let manifest = Manifest::parse(
            r#"
Celeste:
  files:
    "<home>/.local/share/Celeste": {}
Fortnite:
  files:
    "<home>/fortnite": {}
"Fall Guys: Ultimate Knockout":
  alias: Fall Guys
"Fall Guys":
  files:
    "<home>/fallguys": {}
"#,
        )
        .unwrap();
        let (name, paths) = manifest.find("Fortnite").unwrap();
        assert_eq!(name, "Fortnite");
        assert_eq!(paths.len(), 1);

        let (direct, direct_paths) = manifest.find("Fall Guys").unwrap();
        assert_eq!(direct, "Fall Guys");
        assert!(direct_paths.iter().all(|path| path.contains("fallguys")));
        let (aliased, aliased_paths) = manifest.find("Fall Guys: Ultimate Knockout").unwrap();
        assert!(aliased_paths.iter().all(|path| path.contains("fallguys")));
        assert!(manifest.find("Forza Horizon 2").is_none());
    }

    #[test]
    fn parses_the_official_manifest_shape() {
        let raw = r#"
Fortnite:
  cloud:
    epic: true
  files:
    "<winLocalAppData>/FortniteGame/Saved/Config/WindowsClient":
      tags:
        - config
      when:
        - os: windows
    "<winLocalAppData>/FortniteGame/Saved/SaveGames":
      tags:
        - save
      when:
        - os: windows
  id:
    lutris: fortnite
Fortress Forever:
  files:
    "<base>/FortressForever/cfg":
      tags:
        - config
      when:
        - os: windows
  steam:
    id: 253530
Portal 2:
  files:
    "<base>/portal2/save":
      tags:
        - save
"#;
        let manifest = Manifest::parse(raw).unwrap();
        // Portal 2 não restringe plataforma: sempre sobra ao menos um jogo.
        assert!(manifest.find("Portal 2").is_some());
        if cfg!(windows) {
            let (name, paths) = manifest.find("Fortnite").unwrap();
            assert_eq!(name, "Fortnite");
            assert_eq!(paths.len(), 1);
            assert!(paths[0].ends_with("/FortniteGame/Saved/SaveGames"));
            // Só tinha config: não conta como save.
            assert!(manifest.find("Fortress Forever").is_none());
        }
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
