use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::config::AppConfig;
use crate::games::scanners::steam;
use crate::games::{Game, Launcher};

const MARKER: &str = "gamesync:";

#[derive(Debug, Clone, PartialEq)]
pub enum BinValue {
    Map(Vec<(String, BinValue)>),
    String(String),
    Int(i32),
    UInt64(u64),
    Float(f32),
}

impl BinValue {
    fn get(&self, key: &str) -> Option<&BinValue> {
        self.as_map()?
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(key))
            .map(|(_, value)| value)
    }

    fn as_map(&self) -> Option<&[(String, BinValue)]> {
        match self {
            Self::Map(entries) => Some(entries),
            _ => None,
        }
    }

    fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }

    fn as_i64(&self) -> Option<i64> {
        match self {
            Self::Int(value) => Some(i64::from(*value)),
            Self::UInt64(value) => Some(*value as i64),
            _ => None,
        }
    }
}

fn read_c_string(bytes: &[u8], position: &mut usize) -> Result<String, String> {
    let start = *position;
    while *position < bytes.len() && bytes[*position] != 0 {
        *position += 1;
    }
    if *position >= bytes.len() {
        return Err("String binária sem terminador.".to_string());
    }
    let value = std::str::from_utf8(&bytes[start..*position])
        .map_err(|_| "String binária não é UTF-8 válida.".to_string())?
        .to_string();
    *position += 1;
    Ok(value)
}

fn read_i32(bytes: &[u8], position: &mut usize) -> Result<i32, String> {
    let end = position.saturating_add(4);
    let values = bytes
        .get(*position..end)
        .ok_or_else(|| "Inteiro truncado no arquivo binário.".to_string())?;
    *position = end;
    Ok(i32::from_le_bytes([
        values[0], values[1], values[2], values[3],
    ]))
}

fn read_u64(bytes: &[u8], position: &mut usize) -> Result<u64, String> {
    let end = position.saturating_add(8);
    let values = bytes
        .get(*position..end)
        .ok_or_else(|| "Inteiro de 64 bits truncado.".to_string())?;
    *position = end;
    Ok(u64::from_le_bytes([
        values[0], values[1], values[2], values[3], values[4], values[5], values[6], values[7],
    ]))
}

fn parse_map(
    bytes: &[u8],
    position: &mut usize,
    depth: usize,
) -> Result<Vec<(String, BinValue)>, String> {
    if depth > 32 {
        return Err("Bloco binário aninhado demais.".to_string());
    }
    let mut entries = Vec::new();
    while *position < bytes.len() {
        let kind = bytes[*position];
        *position += 1;
        match kind {
            0x08 => return Ok(entries),
            0x00 => {
                let key = read_c_string(bytes, position)?;
                let value = parse_map(bytes, position, depth + 1)?;
                entries.push((key, BinValue::Map(value)));
            }
            0x01 => {
                let key = read_c_string(bytes, position)?;
                let value = read_c_string(bytes, position)?;
                entries.push((key, BinValue::String(value)));
            }
            0x02 => {
                let key = read_c_string(bytes, position)?;
                entries.push((key, BinValue::Int(read_i32(bytes, position)?)));
            }
            0x03 => {
                let key = read_c_string(bytes, position)?;
                let raw = read_i32(bytes, position)?;
                entries.push((key, BinValue::Float(f32::from_bits(raw as u32))));
            }
            0x07 => {
                let key = read_c_string(bytes, position)?;
                entries.push((key, BinValue::UInt64(read_u64(bytes, position)?)));
            }
            other => {
                return Err(format!("Tipo binário desconhecido 0x{other:02x}."));
            }
        }
    }
    if depth == 0 {
        return Ok(entries);
    }
    Err("Arquivo binário sem marcador de fim.".to_string())
}

fn write_c_string(out: &mut Vec<u8>, value: &str) -> Result<(), String> {
    if value.contains('\0') {
        return Err("Texto contém byte nulo.".to_string());
    }
    out.extend_from_slice(value.as_bytes());
    out.push(0);
    Ok(())
}

fn write_map(out: &mut Vec<u8>, entries: &[(String, BinValue)]) -> Result<(), String> {
    for (key, value) in entries {
        match value {
            BinValue::Map(children) => {
                out.push(0x00);
                write_c_string(out, key)?;
                write_map(out, children)?;
                out.push(0x08);
            }
            BinValue::String(text) => {
                out.push(0x01);
                write_c_string(out, key)?;
                write_c_string(out, text)?;
            }
            BinValue::Int(number) => {
                out.push(0x02);
                write_c_string(out, key)?;
                out.extend_from_slice(&number.to_le_bytes());
            }
            BinValue::UInt64(number) => {
                out.push(0x07);
                write_c_string(out, key)?;
                out.extend_from_slice(&number.to_le_bytes());
            }
            BinValue::Float(number) => {
                out.push(0x03);
                write_c_string(out, key)?;
                out.extend_from_slice(&number.to_bits().to_le_bytes());
            }
        }
    }
    Ok(())
}

pub fn parse_shortcuts(bytes: &[u8]) -> Result<Vec<(String, BinValue)>, String> {
    let mut position = 0;
    let root = parse_map(bytes, &mut position, 0)?;
    if position != bytes.len() {
        return Err("Dados extras depois do fim do shortcuts.vdf.".to_string());
    }
    // A Steam exige o byte de fim do mapa raiz; sem ele trata o arquivo como
    // corrompido e descarta todos os atalhos. Antes o parser aceitava terminar
    // no tamanho exato, então isso passava despercebido nos testes.
    if position == 0 || bytes[position - 1] != 0x08 {
        return Err("Falta o byte de fim (0x08) do mapa raiz do shortcuts.vdf.".to_string());
    }
    let shortcuts = root
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case("shortcuts"))
        .and_then(|(_, value)| value.as_map())
        .unwrap_or(&[]);
    Ok(shortcuts.to_vec())
}

/// Numera os atalhos de 0 a N-1, na ordem em que aparecem.
///
/// A chave de cada atalho no `shortcuts.vdf` é o índice dele na prateleira, e a
/// Steam trata essa chave como identidade: chave repetida faz o atalho ser
/// descartado, e buraco na sequência (0, 1, 3, 4…) deixa o atalho fora da
/// biblioteca. Como o app cria a chave com `entries.len()` e depois apaga os
/// duplicados, sobravam arquivos assim — 7 atalhos gravados, 0, 1, 3, 4, 5, 6, 6,
/// e na Steam só alguns apareciam. Renumerar a cada gravação resolve na origem.
fn renumber_entries(entries: &[(String, BinValue)]) -> Vec<(String, BinValue)> {
    entries
        .iter()
        .enumerate()
        .map(|(index, (_, value))| (index.to_string(), value.clone()))
        .collect()
}

pub fn serialize_shortcuts(entries: &[(String, BinValue)]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    write_map(
        &mut out,
        &[(
            "shortcuts".to_string(),
            BinValue::Map(renumber_entries(entries)),
        )],
    )?;
    // O mapa raiz também precisa do byte de fim. Sem ele a Steam recusa o
    // arquivo inteiro ("CSteamDoc::LoadShortcuts: failed to load shortcut
    // file") e apaga o shortcuts.vdf na abertura seguinte, sem mostrar nenhum
    // atalho. O arquivo que a própria Steam grava termina em 08 08 08 08: um
    // fecha "tags" de cada atalho, dois fecham os atalhos e o último fecha o
    // mapa raiz. O nosso parava em 08 08 08.
    out.push(0x08);
    Ok(out)
}

fn signed_app_id(exe: &str, name: &str) -> i32 {
    let mut hasher = crc32fast::Hasher::new();
    hasher.update(exe.as_bytes());
    hasher.update(name.as_bytes());
    (hasher.finalize() | 0x8000_0000) as i32
}

fn marker(game: &Game) -> String {
    format!("{MARKER}{}", game.id)
}

fn entry_string(entry: &(String, BinValue), key: &str) -> Option<String> {
    entry
        .1
        .get(key)
        .and_then(BinValue::as_str)
        .map(str::to_string)
}

fn entry_int(entry: &(String, BinValue), key: &str) -> Option<i32> {
    entry
        .1
        .get(key)
        .and_then(BinValue::as_i64)
        .map(|value| value as i32)
}

fn escape_option_path(path: &str) -> String {
    path.replace('\'', "\\'")
}

/// Procura o executável do jogo, tentando o caminho salvo e depois a pasta de
/// instalação deste computador (o caminho pode ter mudado entre máquinas).
pub fn locate_executable(game: &Game) -> Option<PathBuf> {
    find_executable(game, !cfg!(windows))
}

fn find_executable(game: &Game, allow_proton: bool) -> Option<PathBuf> {
    if let Some(executable) = &game.executable {
        // O scanner às vezes mistura "" e "/"; a Steam só entende um padrão.
        let normalized = executable.replace('/', std::path::MAIN_SEPARATOR_STR);
        let candidate = PathBuf::from(normalized);
        let resolved = if candidate.is_absolute() {
            candidate
        } else {
            Path::new(&game.install_path).join(candidate)
        };
        if resolved.is_file() {
            return Some(resolved);
        }
    }
    let root = Path::new(&game.install_path);
    if !root.is_dir() {
        return None;
    }
    let mut candidates = walkdir::WalkDir::new(root)
        .max_depth(3)
        .follow_links(false)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
        .filter(|entry| {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            let executable = if cfg!(windows) {
                name.ends_with(".exe")
            } else if allow_proton {
                name.ends_with(".exe")
            } else {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    entry
                        .metadata()
                        .map(|metadata| metadata.permissions().mode() & 0o111 != 0)
                        .unwrap_or(false)
                        && !name.ends_with(".so")
                }
                #[cfg(not(unix))]
                {
                    false
                }
            };
            executable
                && !name.contains("unins")
                && !name.contains("crashhandler")
                && !name.contains("unitycrash")
                && !name.ends_with(".dll")
                && !name.ends_with(".so")
        })
        .map(|entry| entry.into_path())
        .collect::<Vec<_>>();
    candidates.sort_by_key(|path| {
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase();
        let stem = name.trim_end_matches(".exe").to_string();
        let relative = path
            .strip_prefix(root)
            .unwrap_or(path)
            .to_string_lossy()
            .to_lowercase();
        // O nome do executável costuma ser o do jogo ("smm2recomp.exe" para
        // "Smm2recomp"). Antes a escolha era só "nome mais curto", e por isso
        // o atalho apontava para ferramentas da pasta do projeto (zig.exe,
        // python.exe).
        let game_key: String = game
            .name
            .to_lowercase()
            .chars()
            .filter(|c| c.is_alphanumeric())
            .collect();
        let compact: String = stem.chars().filter(|c| c.is_alphanumeric()).collect();
        let matches_game = !compact.is_empty()
            && (compact == game_key || game_key.contains(&compact) || compact.contains(&game_key));
        let tooling = [
            "zig", "python", "node", "java", "hactool", "nap", "dlltool", "gcc", "clang", "msys",
            "cmake", "ninja", "git", "crash", "report", "setup", "vcredist", "dxsetup",
        ]
        .iter()
        .any(|folder| relative.contains(folder));
        let score = if matches_game {
            0
        } else if tooling {
            // Ferramentas de compilação/instaladores nunca são o jogo.
            40
        } else if name.contains("launcher") {
            10
        } else if name == "game.exe" {
            5
        } else {
            7 + relative_depth(&relative)
        };
        (score, name.len(), path.to_string_lossy().to_string())
    });
    candidates.into_iter().next()
}

/// Profundidade de uma subpasta relativa: quanto mais fundo, menos provável ser
/// o executável principal do jogo.
fn relative_depth(relative: &str) -> usize {
    relative.matches(['/', '\\']).count()
}

fn steam_root(config: &AppConfig) -> Option<PathBuf> {
    if let Some(path) = &config.steam.steam_path {
        let candidate = PathBuf::from(path);
        if candidate.is_dir() {
            return Some(candidate);
        }
    }
    steam::steam_roots().into_iter().next()
}

/// Base do SteamID64: `steamid64 - STEAM_ID_BASE` resulta no accountID de 32 bits,
/// que é o nome da pasta que a Steam atual usa dentro de `userdata` (por exemplo
/// `76561199130190813` vira `1169925085`).
const STEAM_ID_BASE: u64 = 76_561_197_960_265_728;

fn account_id(steam_id64: &str) -> Option<String> {
    let id: u64 = steam_id64.parse().ok()?;
    if id < STEAM_ID_BASE {
        return None;
    }
    Some((id - STEAM_ID_BASE).to_string())
}

fn exists(root: &Path, user: &str) -> bool {
    root.join("userdata").join(user).is_dir()
}

/// Escolhe a pasta dentro de `userdata` em que a Steam realmente escreve.
///
/// Versões antigas da Steam gravavam em `userdata/<SteamID64>`; a versão atual usa
/// `userdata/<accountID>`. Escrever na pasta errada deixa o atalho invisível para a
/// Steam — foi exatamente isso que deixou os atalhos do GameSync fora da biblioteca
/// enquanto o `loginusers.vdf` só trazia o SteamID64.
///
/// A regra é: para cada perfil conhecido, o accountID (formato novo) vem antes do
/// SteamID64. A ordem de leitura é a da configuração, depois a do `loginusers.vdf`
/// (perfil marcado como mais recente primeiro).
fn active_user(root: &Path, configured: Option<&str>) -> Option<String> {
    let mut perfis: Vec<String> = Vec::new();
    if let Some(user) = configured.filter(|value| !value.trim().is_empty()) {
        let user = user.trim();
        if user.chars().all(|c| c.is_ascii_digit()) && !perfis.contains(&user.to_string()) {
            perfis.push(user.to_string());
        }
    }
    let path = root.join("config/loginusers.vdf");
    if let Ok(contents) = fs::read_to_string(path) {
        if let Ok(document) = crate::games::vdf::parse(&contents) {
            if let Some(users) = document.get("users").and_then(|value| value.as_map()) {
                let mut ids: Vec<&String> = users
                    .keys()
                    .filter(|key| key.chars().all(|c| c.is_ascii_digit()))
                    .collect();
                // O perfil marcado como mais recente vai primeiro.
                ids.sort_by_key(|id| {
                    let recent = users
                        .get(*id)
                        .and_then(|value| value.get("MostRecent"))
                        .and_then(|value| value.as_str())
                        == Some("1");
                    !recent
                });
                for id in ids {
                    if !perfis.contains(id) {
                        perfis.push(id.clone());
                    }
                }
            }
        }
    }
    // Em duas passadas: primeiro só o formato novo (accountID), depois o antigo.
    // Assim, se a pasta do SteamID64 também existir (sobra de versões antigas ou
    // de instalações anteriores), ela não esconde a pasta que a Steam usa hoje.
    for perfil in &perfis {
        if let Some(id) = account_id(perfil) {
            if exists(root, &id) {
                return Some(id);
            }
        }
    }
    for perfil in &perfis {
        if exists(root, perfil) {
            return Some(perfil.clone());
        }
    }
    fs::read_dir(root.join("userdata"))
        .ok()
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().to_str().map(str::to_string))
        .find(|name| name.chars().all(|c| c.is_ascii_digit()) && exists(root, name))
}

fn compat_tool_block(appid: i32, tool: &str) -> String {
    format!(
        "\n\t\t\t\t\t\"{appid}\"\n\t\t\t\t\t{{\n\t\t\t\t\t\t\"name\"\t\t\"{tool}\"\n\t\t\t\t\t\t\"config\"\t\t\"\"\n\t\t\t\t\t\t\"Priority\"\t\t\"250\"\n\t\t\t\t\t}}"
    )
}

fn find_matching_brace(text: &str, open: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut quoted = false;
    let mut escaped = false;
    for (index, character) in text.char_indices().skip_while(|(index, _)| *index < open) {
        if quoted {
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == '"' {
                quoted = false;
            }
            continue;
        }
        match character {
            '"' => quoted = true,
            '{' => depth += 1,
            '}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some(index);
                }
            }
            _ => {}
        }
    }
    None
}

fn ensure_compat_mapping(text: &str, appid: i32, tool: &str) -> Result<String, String> {
    let map_start = text
        .find("\"CompatToolMapping\"")
        .ok_or_else(|| "CompatToolMapping não existe no config.vdf.".to_string())?;
    let open = text[map_start..]
        .find('{')
        .map(|offset| map_start + offset)
        .ok_or_else(|| "CompatToolMapping inválido.".to_string())?;
    let close = find_matching_brace(text, open)
        .ok_or_else(|| "CompatToolMapping sem fechamento.".to_string())?;
    let section = &text[open + 1..close];
    let needle = format!("\"{appid}\"");
    if section.contains(&needle) {
        return Ok(text.to_string());
    }
    let block = compat_tool_block(appid, tool);
    let mut result = String::with_capacity(text.len() + block.len());
    result.push_str(&text[..close]);
    result.push_str(&block);
    result.push('\n');
    result.push_str(&text[close..]);
    Ok(result)
}

fn backup_file(path: &Path) -> Option<PathBuf> {
    if !path.exists() {
        return None;
    }
    let stamp = chrono::Utc::now().format("%Y%m%d-%H%M%S");
    let backup = path.with_file_name(format!(
        "{}.gamesync-{stamp}.bak",
        path.file_name().unwrap_or_default().to_string_lossy()
    ));
    fs::copy(path, &backup).ok()?;
    Some(backup)
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("Não foi possível criar a pasta da Steam: {error}"))?;
    }
    let temporary = path.with_extension("vdf.tmp");
    fs::write(&temporary, bytes)
        .map_err(|error| format!("Não foi possível gravar o shortcuts.vdf: {error}"))?;
    fs::rename(&temporary, path)
        .map_err(|error| format!("Não foi possível concluir o shortcuts.vdf: {error}"))?;
    Ok(())
}

fn write_compat_mapping(
    root: &Path,
    appid: i32,
    tool: &str,
    backup: bool,
) -> Result<Option<PathBuf>, String> {
    let path = root.join("config/config.vdf");
    if !path.exists() {
        return Err("config.vdf da Steam não foi encontrado.".to_string());
    }
    let contents = fs::read_to_string(&path)
        .map_err(|error| format!("Não foi possível ler o config.vdf: {error}"))?;
    let updated = ensure_compat_mapping(&contents, appid, tool)?;
    if updated == contents {
        return Ok(None);
    }
    let backup_path = if backup { backup_file(&path) } else { None };
    atomic_write(&path, updated.as_bytes())?;
    log::info!("Mapeamento Proton {tool} adicionado para o appid {appid}.");
    Ok(backup_path)
}

fn grid_asset_name(appid: i32, kind: &str, extension: &str) -> String {
    format!("{}{kind}.{extension}", appid as u32)
}

fn copy_artwork(
    game_id: &str,
    root: &Path,
    user: &str,
    appid: i32,
    config: &AppConfig,
) -> Vec<String> {
    if !config.steam.copy_artwork {
        return Vec::new();
    }
    let Some(artwork) = config.metadata.custom_artwork.get(game_id) else {
        return Vec::new();
    };
    let grid = root.join("userdata").join(user).join("config/grid");
    if fs::create_dir_all(&grid).is_err() {
        return Vec::new();
    }
    let mut copied = Vec::new();
    for (kind, path) in [
        ("", artwork.grid.as_ref()),
        ("_hero", artwork.hero.as_ref()),
        ("_logo", artwork.logo.as_ref()),
        ("_icon", artwork.icon.as_ref()),
    ] {
        let Some(path) = path else { continue };
        let source = Path::new(path);
        if !source.is_file() {
            continue;
        }
        let extension = source
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or("png");
        let destination = grid.join(grid_asset_name(appid, kind, extension));
        for old_extension in ["png", "jpg", "jpeg", "webp"] {
            let old = grid.join(grid_asset_name(appid, kind, old_extension));
            if old != destination {
                let _ = fs::remove_file(old);
            }
        }
        if fs::copy(source, &destination).is_ok() {
            copied.push(destination.display().to_string());
        }
    }
    copied
}

pub fn remove_artwork_for_game(app_config: &AppConfig, game_id: &str) -> Result<usize, String> {
    let (root, user, path) = context(app_config)?;
    let entries = read_entries(&path)?;
    let Some(appid) = entries.iter().find_map(|entry| {
        let marker = entry_string(entry, "DevkitGameID")?;
        if marker == format!("{MARKER}{game_id}") {
            entry_int(entry, "appid")
        } else {
            None
        }
    }) else {
        return Ok(0);
    };
    let grid = root.join("userdata").join(user).join("config/grid");
    let mut removed = 0;
    for kind in ["", "_hero", "_logo", "_icon"] {
        for extension in ["png", "jpg", "jpeg", "webp"] {
            let path = grid.join(grid_asset_name(appid, kind, extension));
            if fs::remove_file(&path).is_ok() {
                removed += 1;
            }
        }
    }
    Ok(removed)
}

pub fn sync_artwork_for_game(app_config: &AppConfig, game_id: &str) -> Result<usize, String> {
    if !app_config.steam.copy_artwork {
        return Ok(0);
    }
    let (root, user, path) = context(app_config)?;
    let entries = read_entries(&path)?;
    let appid = entries
        .iter()
        .find_map(|entry| {
            let marker = entry_string(entry, "DevkitGameID")?;
            if marker == format!("{MARKER}{game_id}") {
                entry_int(entry, "appid")
            } else {
                None
            }
        })
        .ok_or_else(|| "Esse jogo ainda não tem atalho na Steam.".to_string())?;
    let copied = copy_artwork(game_id, &root, &user, appid, app_config);
    Ok(copied.len())
}

fn shortcut_entry(
    game: &Game,
    executable: &Path,
    appid: i32,
    proton: bool,
    steam_root: &Path,
    config: &AppConfig,
) -> (String, BinValue) {
    // A Steam só aceita StartDir terminado em separador; sem isso o atalho é
    // gravado no arquivo mas não aparece nem abre na biblioteca.
    let exe = executable.display().to_string();
    let mut start_dir = if game.install_path.trim().is_empty() {
        executable
            .parent()
            .map(|parent| parent.display().to_string())
            .unwrap_or_default()
    } else {
        game.install_path.clone()
    };
    if !start_dir.is_empty() && !start_dir.ends_with('\\') && !start_dir.ends_with('/') {
        start_dir.push('\\');
    }
    let launch_options = if proton {
        let compat = steam_root
            .join("steamapps")
            .join("compatdata")
            .join(appid.to_string());
        let compat = compat.display().to_string().replace('\\', "/");
        let root = steam_root.display().to_string().replace('\\', "/");
        format!(
            "STEAM_COMPAT_DATA_PATH=\"{}\" STEAM_COMPAT_CLIENT_INSTALL_PATH=\"{}\" %command%",
            escape_option_path(&compat),
            escape_option_path(&root)
        )
    } else {
        String::new()
    };
    let entries = vec![
        ("appid".to_string(), BinValue::Int(appid)),
        ("AppName".to_string(), BinValue::String(game.name.clone())),
        ("Exe".to_string(), BinValue::String(exe.clone())),
        ("StartDir".to_string(), BinValue::String(start_dir)),
        ("icon".to_string(), BinValue::String(exe)),
        ("ShortcutPath".to_string(), BinValue::String(String::new())),
        (
            "LaunchOptions".to_string(),
            BinValue::String(launch_options),
        ),
        ("IsHidden".to_string(), BinValue::Int(0)),
        ("AllowDesktopConfig".to_string(), BinValue::Int(1)),
        ("AllowOverlay".to_string(), BinValue::Int(1)),
        ("OpenVR".to_string(), BinValue::Int(0)),
        ("Devkit".to_string(), BinValue::Int(0)),
        ("DevkitGameID".to_string(), BinValue::String(marker(game))),
        ("DevkitOverrideAppID".to_string(), BinValue::Int(0)),
        ("LastPlayTime".to_string(), BinValue::UInt64(0)),
        ("FlatpakAppID".to_string(), BinValue::String(String::new())),
        // A Steam grava "sortas" vazio e "tags" como mapa vazio antes de fechar a
        // entrada. Faltando "sortas", ou com a tag dentro de "tags", o cliente
        // descarta a entrada e o atalho some da biblioteca na próxima abertura.
        // Por isso a marca do GameSync fica em "DevkitGameID" (ver MARKER).
        ("sortas".to_string(), BinValue::String(String::new())),
        ("tags".to_string(), BinValue::Map(Vec::new())),
    ];
    let _ = config;
    (game.name.clone(), BinValue::Map(entries))
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamStatus {
    pub steam_found: bool,
    pub steam_path: Option<String>,
    pub user_id: Option<String>,
    pub shortcuts_path: Option<String>,
    pub shortcut_count: usize,
    pub owned_count: usize,
    /// A Steam está aberta: ela só lê o shortcuts.vdf ao iniciar, então os
    /// atalhos gravados agora só aparecem depois de reiniciá-la.
    pub steam_running: bool,
    /// Quantos segundos a Steam está aberta (quando dá para saber).
    pub steam_uptime_seconds: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OwnedShortcut {
    pub appid: i32,
    pub app_name: String,
    pub game_id: String,
    pub exe: String,
    pub proton: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamWriteResult {
    pub added: usize,
    pub updated: usize,
    pub skipped: usize,
    /// Jogos sem executável localizado: não dá para criar atalho.
    pub no_executable: Vec<String>,
    /// Jogos que já pertencem à Steam e não precisam de atalho.
    pub already_steam: Vec<String>,
    pub shortcuts_path: String,
    pub backup_path: Option<String>,
    pub artwork_copied: Vec<String>,
    pub artwork_downloaded: usize,
    pub artwork_matches: Vec<String>,
    pub compatibility_backup: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamRemoveResult {
    pub removed: usize,
    pub shortcuts_path: String,
    pub backup_path: Option<String>,
}

fn context(config: &AppConfig) -> Result<(PathBuf, String, PathBuf), String> {
    let root = steam_root(config).ok_or_else(|| {
        "A instalação da Steam não foi encontrada. Informe o caminho nas configurações.".to_string()
    })?;
    let user = active_user(&root, config.steam.user_id.as_deref())
        .ok_or_else(|| "Nenhum perfil da Steam foi encontrado.".to_string())?;
    let path = root
        .join("userdata")
        .join(&user)
        .join("config/shortcuts.vdf");
    Ok((root, user, path))
}

#[doc(hidden)]
pub fn context_public(config: &AppConfig) -> Result<(PathBuf, String, PathBuf), String> {
    context(config)
}

#[doc(hidden)]
pub fn read_entries_public(path: &Path) -> Result<Vec<(String, BinValue)>, String> {
    read_entries(path)
}

pub fn read_entries(path: &Path) -> Result<Vec<(String, BinValue)>, String> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let bytes =
        fs::read(path).map_err(|error| format!("Não foi possível ler o shortcuts.vdf: {error}"))?;
    if bytes.is_empty() {
        return Ok(Vec::new());
    }
    parse_shortcuts(&bytes).map_err(|error| format!("shortcuts.vdf inválido: {error}"))
}

/// A Steam está rodando? Quando está, ela mantém os atalhos em memória e
/// ignora o que for gravado no arquivo até ser reiniciada.
pub(crate) fn steam_is_running() -> bool {
    #[cfg(windows)]
    {
        let output = std::process::Command::new("tasklist")
            .args(["/FI", "IMAGENAME eq steam.exe", "/NH"])
            .output();
        if let Ok(output) = output {
            let text = String::from_utf8_lossy(&output.stdout).to_lowercase();
            return text.contains("steam.exe");
        }
        false
    }
    #[cfg(not(windows))]
    {
        // No Linux a Steam expõe o PID em ~/.steam/steam.pid.
        dirs::home_dir()
            .map(|home| home.join(".steam/steam.pid"))
            .and_then(|path| std::fs::read_to_string(path).ok())
            .map(|pid| pid.trim().parse::<u32>().ok())
            .flatten()
            .is_some()
    }
}

/// Espera a Steam sumir da lista de processos.
///
/// O fechamento é assíncrono — pedir para sair não quer dizer que já saiu, e
/// abrir uma segunda instância enquanto ela ainda grava o `shortcuts.vdf` deixa
/// a biblioteca pela metade. Por isso o reinício só abre quando ela fecha de
/// fato, dentro de um tempo limite.
fn esperar_steam_fechar(
    ainda_rodando: &dyn Fn() -> bool,
    tentativas: u32,
    intervalo: std::time::Duration,
) -> bool {
    for _ in 0..tentativas {
        if !ainda_rodando() {
            return true;
        }
        std::thread::sleep(intervalo);
    }
    !ainda_rodando()
}

/// Pede à Steam para fechar, como o menu "Sair" faria.
///
/// `steam.exe -shutdown` é o caminho oficial e não depende do protocolo
/// `steam://` estar registrado; se por algum motivo falhar, o protocolo é a
/// segunda tentativa.
fn pedir_fechamento_steam(root: &Path) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW: sem isso um console pisca na tela do usuário.
        const SEM_JANELA: u32 = 0x0800_0000;
        let exe = root.join("steam.exe");
        let exe = if exe.is_file() {
            exe
        } else {
            PathBuf::from("steam.exe")
        };
        let direto = std::process::Command::new(&exe)
            .arg("-shutdown")
            .creation_flags(SEM_JANELA)
            .spawn()
            .map(|_| ());
        if direto.is_ok() {
            return Ok(());
        }
        let via_protocolo = std::process::Command::new("cmd")
            .args(["/C", "start", "", "steam://exit"])
            .creation_flags(SEM_JANELA)
            .spawn()
            .map(|_| ());
        via_protocolo.map_err(|error| {
            format!(
                "Não foi possível pedir para a Steam fechar: {error}. Feche pelo menu Steam → Sair."
            )
        })
    }
    #[cfg(not(windows))]
    {
        let _ = root;
        std::process::Command::new("pkill")
            .args(["-TERM", "-x", "steam"])
            .status()
            .map(|_| ())
            .map_err(|error| format!("Não foi possível pedir para a Steam fechar: {error}"))
    }
}

fn abrir_steam(root: &Path) -> Result<(), String> {
    #[cfg(windows)]
    {
        let exe = root.join("steam.exe");
        if !exe.is_file() {
            return Err(format!("Não encontrei a Steam em {}.", exe.display()));
        }
        std::process::Command::new(exe)
            .current_dir(root)
            .spawn()
            .map(|_| ())
            .map_err(|error| format!("Não foi possível abrir a Steam: {error}"))
    }
    #[cfg(not(windows))]
    {
        let exe = root.join("steam.sh");
        let alvo = if exe.is_file() {
            exe
        } else {
            PathBuf::from("steam")
        };
        std::process::Command::new(alvo)
            .spawn()
            .map(|_| ())
            .map_err(|error| format!("Não foi possível abrir a Steam: {error}"))
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamRestartResult {
    pub was_running: bool,
    pub opened: bool,
}

/// Fecha e reabre a Steam para ela reler o `shortcuts.vdf`.
///
/// Só roda quando o usuário aperta o botão: fechar sozinho a cada atalho
/// atrapalharia quem está adicionando vários jogos seguidos.
pub fn restart(app_config: &AppConfig) -> Result<SteamRestartResult, String> {
    let root = steam_root(app_config)
        .ok_or_else(|| "Não encontrei a instalação da Steam.".to_string())?;
    let estava_rodando = steam_is_running();
    if estava_rodando {
        pedir_fechamento_steam(&root)?;
        let tempo = std::time::Duration::from_millis(500);
        if !esperar_steam_fechar(&steam_is_running, 60, tempo) {
            return Err(
                "A Steam não fechou em 30 segundos. Feche pelo menu Steam → Sair e abra de novo."
                    .to_string(),
            );
        }
        // Ela grava os arquivos de perfil logo antes de encerrar. Abrir em cima
        // disso pode fazer a nova instância descartar o que acabou de ser
        // escrito, então damos um instante depois que o processo sumiu.
        std::thread::sleep(std::time::Duration::from_millis(1500));
    }
    abrir_steam(&root)?;
    Ok(SteamRestartResult {
        was_running: estava_rodando,
        opened: true,
    })
}

pub fn status(app_config: &AppConfig) -> SteamStatus {
    let Some(root) = steam_root(app_config) else {
        return SteamStatus {
            steam_found: false,
            steam_path: None,
            user_id: None,
            shortcuts_path: None,
            shortcut_count: 0,
            owned_count: 0,
            steam_running: steam_is_running(),
            steam_uptime_seconds: None,
        };
    };
    let user = active_user(&root, app_config.steam.user_id.as_deref());
    let path = user.as_ref().map(|user| {
        root.join("userdata")
            .join(user)
            .join("config/shortcuts.vdf")
    });
    let entries = path
        .as_ref()
        .and_then(|path| read_entries(path).ok())
        .unwrap_or_default();
    let owned = entries
        .iter()
        .filter(|entry| {
            entry_string(entry, "DevkitGameID").is_some_and(|value| value.starts_with(MARKER))
        })
        .count();
    SteamStatus {
        steam_found: true,
        steam_path: Some(root.display().to_string()),
        user_id: user,
        shortcuts_path: path.map(|path| path.display().to_string()),
        shortcut_count: entries.len(),
        owned_count: owned,
        steam_running: steam_is_running(),
        steam_uptime_seconds: None,
    }
}

pub fn list_owned(app_config: &AppConfig) -> Result<Vec<OwnedShortcut>, String> {
    let (_, _, path) = context(app_config)?;
    let entries = read_entries(&path)?;
    Ok(entries
        .iter()
        .filter_map(|entry| {
            let game_id = entry_string(entry, "DevkitGameID")?;
            if !game_id.starts_with(MARKER) {
                return None;
            }
            Some(OwnedShortcut {
                appid: entry_int(entry, "appid").unwrap_or_default(),
                app_name: entry_string(entry, "AppName").unwrap_or_default(),
                game_id: game_id.trim_start_matches(MARKER).to_string(),
                exe: entry_string(entry, "Exe").unwrap_or_default(),
                proton: entry_string(entry, "LaunchOptions")
                    .is_some_and(|value| value.contains("STEAM_COMPAT_DATA_PATH")),
            })
        })
        .collect())
}

/// Lê o estado do atalho que já existe para o jogo (se houver).
pub fn shortcut_state_for(
    _app: &tauri::AppHandle,
    app_config: &AppConfig,
    game: &Game,
) -> Option<crate::saves::launcher::SteamShortcutState> {
    let (_, _, path) = context(app_config).ok()?;
    let entries = read_entries(&path).ok()?;
    let marker = marker(game);
    let entry = entries.iter().find(|entry| {
        entry_string(entry, "DevkitGameID").as_deref() == Some(marker.as_str())
    })?;
    Some(crate::saves::launcher::SteamShortcutState {
        shortcut_app_id: entry_int(entry, "appid"),
        steam_app_id: game.steam_app_id,
        app_name: entry_string(entry, "AppName").unwrap_or_else(|| game.name.clone()),
        executable: entry_string(entry, "Exe"),
        launch_options: entry_string(entry, "LaunchOptions").unwrap_or_default(),
        proton: entry_string(entry, "LaunchOptions")
            .is_some_and(|options| options.contains("STEAM_COMPAT_DATA_PATH")),
    })
}

/// Reaplica na Steam deste computador o atalho descrito nos dados do
/// launcher de uma versão. Devolve `true` quando gravou algo.
pub fn restore_shortcut(
    app_config: &AppConfig,
    state: &crate::saves::launcher::SteamShortcutState,
    executable: &Path,
    start_dir: &str,
) -> Result<bool, String> {
    let (root, _, path) = context(app_config)?;
    if !executable.is_file() {
        return Err(format!(
            "O executável {} não existe neste computador.",
            executable.display()
        ));
    }
    let mut entries = read_entries(&path)?;
    let appid = state
        .shortcut_app_id
        .unwrap_or_else(|| signed_app_id(&executable.display().to_string(), &state.app_name));
    let mut start_dir = start_dir.to_string();
    if !start_dir.is_empty() && !start_dir.ends_with('\\') && !start_dir.ends_with('/') {
        start_dir.push('\\');
    }
    let exe = executable.display().to_string();
    let shortcut = BinValue::Map(vec![
        ("appid".to_string(), BinValue::Int(appid)),
        (
            "AppName".to_string(),
            BinValue::String(state.app_name.clone()),
        ),
        ("Exe".to_string(), BinValue::String(exe.clone())),
        ("StartDir".to_string(), BinValue::String(start_dir)),
        ("icon".to_string(), BinValue::String(exe)),
        ("ShortcutPath".to_string(), BinValue::String(String::new())),
        (
            "LaunchOptions".to_string(),
            BinValue::String(state.launch_options.clone()),
        ),
        ("IsHidden".to_string(), BinValue::Int(0)),
        ("AllowDesktopConfig".to_string(), BinValue::Int(1)),
        ("AllowOverlay".to_string(), BinValue::Int(1)),
        ("OpenVR".to_string(), BinValue::Int(0)),
        ("Devkit".to_string(), BinValue::Int(0)),
        (
            "DevkitGameID".to_string(),
            BinValue::String(format!("{MARKER}{}", state.app_name)),
        ),
        ("DevkitOverrideAppID".to_string(), BinValue::Int(0)),
        ("LastPlayTime".to_string(), BinValue::UInt64(0)),
        ("FlatpakAppID".to_string(), BinValue::String(String::new())),
        // Mesma estrutura que a Steam grava: "sortas" vazio e "tags" como mapa vazio.
        ("sortas".to_string(), BinValue::String(String::new())),
        ("tags".to_string(), BinValue::Map(Vec::new())),
    ]);
    let existing = entries.iter().position(|entry| {
        entry_int(entry, "appid") == Some(appid)
            && entry_string(entry, "AppName")
                .is_some_and(|name| name.eq_ignore_ascii_case(&state.app_name))
    });
    match existing {
        Some(index) => entries[index].1 = shortcut,
        None => entries.push((entries.len().to_string(), shortcut)),
    }
    let _ = root;
    if app_config.steam.backup_before_write {
        let _ = backup_file(&path);
    }
    atomic_write(&path, &serialize_shortcuts(&entries)?)?;
    log::info!(
        "Atalho da Steam de {} recriado a partir dos dados do launcher.",
        state.app_name
    );
    Ok(true)
}

/// Remove o atalho criado pelo GameSync para este jogo, se existir.
pub fn remove_shortcut_for_game(app_config: &AppConfig, game_id: &str) -> Result<bool, String> {
    let (_, _, path) = context(app_config)?;
    let mut entries = read_entries(&path)?;
    let before = entries.len();
    let marker = format!("{MARKER}{game_id}");
    entries.retain(|entry| entry_string(entry, "DevkitGameID").as_deref() != Some(marker.as_str()));
    if entries.len() == before {
        return Ok(false);
    }
    if app_config.steam.backup_before_write {
        let _ = backup_file(&path);
    }
    atomic_write(&path, &serialize_shortcuts(&entries)?)?;
    Ok(true)
}

/// Remove entradas que apontam para o mesmo executável de `keep`, mantendo a
/// entrada recém-gravada. Duplicados apareciam quando o nome do jogo mudava
/// entre versões do app (o marcador antigo não era reconhecido).
fn remove_duplicate_entries(
    entries: Vec<(String, BinValue)>,
    target_executable: &str,
    keep: usize,
) -> Vec<(String, BinValue)> {
    if entries.len() < 2 || keep >= entries.len() {
        return entries;
    }
    let mut removed_any = false;
    let mut kept: Vec<(String, BinValue)> = Vec::with_capacity(entries.len());
    for (index, entry) in entries.into_iter().enumerate() {
        if index != keep {
            let same_exe = entry_string(&entry, "Exe")
                .map(|exe| {
                    exe.replace('/', std::path::MAIN_SEPARATOR_STR)
                        .to_lowercase()
                        == target_executable
                })
                .unwrap_or(false);
            if same_exe {
                removed_any = true;
                continue;
            }
        }
        kept.push(entry);
    }
    if !removed_any {
        return kept;
    }
    // A Steam indexa os atalhos por chave numérica sequencial.
    kept.into_iter()
        .enumerate()
        .map(|(index, (_, value))| (index.to_string(), value))
        .collect()
}

/// Remove outras entradas do mesmo jogo (mesmo marcador `gamesync:`),
/// preservando a posição `keep`. Atalhos duplicados sobravam de versões
/// anteriores e deixavam o jogo repetido na biblioteca da Steam.
fn remove_duplicate_marker(
    entries: Vec<(String, BinValue)>,
    marker: &str,
    keep: usize,
) -> Vec<(String, BinValue)> {
    if keep >= entries.len() {
        return entries;
    }
    let mut removed_any = false;
    let mut kept: Vec<(String, BinValue)> = Vec::with_capacity(entries.len());
    for (index, entry) in entries.into_iter().enumerate() {
        if index != keep
            && entry_string(&entry, "DevkitGameID").as_deref() == Some(marker)
        {
            removed_any = true;
            continue;
        }
        kept.push(entry);
    }
    if !removed_any {
        return kept;
    }
    kept.into_iter()
        .enumerate()
        .map(|(index, (_, value))| (index.to_string(), value))
        .collect()
}

pub fn add_games(app_config: &AppConfig, games: &[Game]) -> Result<SteamWriteResult, String> {
    if games.is_empty() {
        return Err("Nenhum jogo foi selecionado.".to_string());
    }
    let (root, user, path) = context(app_config)?;
    let mut entries = read_entries(&path)?;
    let backup_path = if app_config.steam.backup_before_write {
        backup_file(&path)
    } else {
        None
    };
    let mut added = 0;
    let mut updated = 0;
    let mut skipped = 0;
    let mut no_executable: Vec<String> = Vec::new();
    let mut already_steam: Vec<String> = Vec::new();
    let mut artwork_copied = Vec::new();
    let mut compatibility_backup = None;
    for game in games {
        if game.launcher == Launcher::Steam {
            skipped += 1;
            already_steam.push(game.name.clone());
            continue;
        }
        let proton = !cfg!(windows) && app_config.steam.proton_enabled;
        let Some(executable) = find_executable(game, proton) else {
            log::warn!(
                "Executável não encontrado para {}; atalho ignorado.",
                game.name
            );
            skipped += 1;
            no_executable.push(game.name.clone());
            continue;
        };
        let appid = signed_app_id(&executable.display().to_string(), &game.name);
        let marker = marker(game);
        let existing = entries.iter().position(|entry| {
            entry_string(entry, "DevkitGameID").as_deref() == Some(marker.as_str())
                || (entry_int(entry, "appid") == Some(appid)
                    && entry_string(entry, "AppName")
                        .is_some_and(|name| name.eq_ignore_ascii_case(&game.name)))
        });
        let (_, shortcut) = shortcut_entry(game, &executable, appid, proton, &root, app_config);
        // Guarda a posição da entrada recém-gravada: ao atualizar uma entrada
        // existente ela não vai para o fim da lista, e usar "o último" como
        // referência faria a limpeza de duplicados apagar justamente o jogo
        // que acabou de ser corrigido.
        let written = if let Some(index) = existing {
            entries[index].1 = shortcut;
            updated += 1;
            index
        } else {
            entries.push((entries.len().to_string(), shortcut));
            added += 1;
            entries.len() - 1
        };
        // Versões antigas criavam o mesmo jogo com nome ou executável
        // diferentes (por exemplo o nome do pacote do Xbox ao lado do nome
        // amigável), e isso deixava atalhos repetidos na Steam. Remove os
        // duplicados que apontam para o mesmo executável, preservando o que
        // acabou de ser gravado.
        let target = executable
            .display()
            .to_string()
            .replace('/', std::path::MAIN_SEPARATOR_STR)
            .to_lowercase();
        entries = remove_duplicate_entries(entries, &target, written);
        // Duplicados antigos têm o mesmo marcador do jogo. A atualização só
        // reescrevia o primeiro deles e deixava os outros para sempre.
        entries = remove_duplicate_marker(entries, &marker, written);
        artwork_copied.extend(copy_artwork(&game.id, &root, &user, appid, app_config));
        if proton {
            let compat = root
                .join("steamapps")
                .join("compatdata")
                .join(appid.to_string());
            let _ = fs::create_dir_all(&compat);
            compatibility_backup = compatibility_backup.or_else(|| {
                write_compat_mapping(
                    &root,
                    appid,
                    &app_config.steam.proton_tool,
                    app_config.steam.backup_before_write,
                )
                .ok()
                .flatten()
            });
        }
    }
    // Nada de limpeza global aqui. Ela apagava entradas que o usuário ainda vê
    // na Steam (os atalhos antigos duplicados) sempre que outro jogo era
    // gravado, e isso parecia "o atalho não vai". Duplicado só é resolvido
    // quando o próprio jogo é adicionado de novo, em `remove_duplicate_*`.
    if added + updated > 0 {
        let bytes = serialize_shortcuts(&entries)?;
        atomic_write(&path, &bytes)?;
        log::info!(
            "Atalhos Steam atualizados: {added} adicionados, {updated} atualizados, {skipped} ignorados."
        );
    }
    Ok(SteamWriteResult {
        added,
        updated,
        skipped,
        no_executable,
        already_steam,
        shortcuts_path: path.display().to_string(),
        backup_path: backup_path.map(|path| path.display().to_string()),
        artwork_copied,
        artwork_downloaded: 0,
        artwork_matches: Vec::new(),
        compatibility_backup: compatibility_backup.map(|path| path.display().to_string()),
    })
}

/// O atalho pertence a um dos jogos pedidos?
///
/// Compara o marcador inteiro depois de `gamesync:`. Um `starts_with` ingênuo
/// fazia `gamesync:Fortnite` casar com jogos cujo id começasse por "Fortnite",
/// e foi assim que remover um atalho levou os outros junto.
fn marca_pertence(entry: &(String, BinValue), game_ids: &[String]) -> bool {
    let Some(valor) = entry_string(entry, "DevkitGameID") else {
        return false;
    };
    let Some(resto) = valor.strip_prefix(MARKER) else {
        return false;
    };
    // Só ids do GameSync: nunca um nome de jogo que sobrou de versões antigas.
    if resto.is_empty() || resto.len() > 64 {
        return false;
    }
    game_ids.iter().any(|id| id == resto)
}

pub fn remove_games(
    app_config: &AppConfig,
    game_ids: &[String],
) -> Result<SteamRemoveResult, String> {
    if game_ids.is_empty() {
        return Err("Nenhum jogo foi selecionado.".to_string());
    }
    let (_, _, path) = context(app_config)?;
    let entries = read_entries(&path)?;
    let (removed, kept): (Vec<_>, Vec<_>) = entries
        .into_iter()
        .partition(|entry| marca_pertence(entry, game_ids));
    if removed.is_empty() {
        return Err(
            "Nenhum atalho pertencente ao GameSync foi encontrado para os jogos selecionados."
                .to_string(),
        );
    }
    let backup_path = if app_config.steam.backup_before_write {
        backup_file(&path)
    } else {
        None
    };
    let bytes = serialize_shortcuts(&kept)?;
    atomic_write(&path, &bytes)?;
    log::info!("{} atalhos do GameSync removidos da Steam.", removed.len());
    Ok(SteamRemoveResult {
        removed: removed.len(),
        shortcuts_path: path.display().to_string(),
        backup_path: backup_path.map(|path| path.display().to_string()),
    })
}

/// Remove TODOS os atalhos do GameSync, incluindo os de versões antigas (que
/// gravavam o marcador pelo nome do jogo, como `gamesync:Fortnite`). Por isso
/// não reaproveita `remove_games`, que só reconhece ids.
pub fn remove_owned(app_config: &AppConfig) -> Result<SteamRemoveResult, String> {
    let (_, _, path) = context(app_config)?;
    let entries = read_entries(&path)?;
    let (removed, kept): (Vec<(String, BinValue)>, Vec<(String, BinValue)>) =
        entries.into_iter().partition(|entry| {
            entry_string(entry, "DevkitGameID")
                .is_some_and(|value| value.starts_with(MARKER))
        });
    if removed.is_empty() {
        return Err("A Steam não tem atalhos criados pelo GameSync.".to_string());
    }
    let backup_path = if app_config.steam.backup_before_write {
        backup_file(&path)
    } else {
        None
    };
    let bytes = serialize_shortcuts(&kept)?;
    atomic_write(&path, &bytes)?;
    log::info!("{} atalhos do GameSync removidos da Steam.", removed.len());
    Ok(SteamRemoveResult {
        removed: removed.len(),
        shortcuts_path: path.display().to_string(),
        backup_path: backup_path.map(|path| path.display().to_string()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pasta_do_usuario_da_steam_e_a_do_account_id() {
        // O loginusers.vdf guarda o SteamID64, mas a Steam atual grava em
        // userdata/<accountID>. Escrever na pasta do SteamID64 deixa o atalho invisível.
        assert_eq!(
            account_id("76561199130190813").as_deref(),
            Some("1169925085")
        );
        assert_eq!(account_id("76561197960265728").as_deref(), Some("0"));
        assert_eq!(account_id("1169925085"), None);
        assert_eq!(account_id("abc"), None);
    }

    #[test]
    fn prefere_a_pasta_do_account_id_mesmo_com_a_do_steam_id_64_presente() {
        let raiz = std::env::temp_dir().join(format!(
            "gamesync-userdata-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = fs::remove_dir_all(&raiz);
        fs::create_dir_all(raiz.join("config")).unwrap();
        // O loginusers.vdf só traz o SteamID64, sem "MostRecent".
        fs::write(
            raiz.join("config/loginusers.vdf"),
            "\"users\"\n{\n\t\"76561199130190813\"\n\t{\n\t\t\"AccountName\"\t\t\"teste\"\n\t}\n}\n",
        )
        .unwrap();

        // Só a pasta antiga existe: ela é a única opção.
        fs::create_dir_all(raiz.join("userdata/76561199130190813/config")).unwrap();
        assert_eq!(
            active_user(&raiz, None).as_deref(),
            Some("76561199130190813")
        );

        // A Steam atual cria a pasta do accountID. Ela precisa ganhar mesmo que a
        // pasta antiga continue ali e tenha um shortcuts.vdf mais recente — foi
        // assim que os atalhos do GameSync acabaram fora da biblioteca.
        fs::create_dir_all(raiz.join("userdata/1169925085/config")).unwrap();
        fs::write(raiz.join("userdata/1169925085/config/shortcuts.vdf"), b"x").unwrap();
        fs::write(
            raiz.join("userdata/76561199130190813/config/shortcuts.vdf"),
            b"yy",
        )
        .unwrap();
        assert_eq!(active_user(&raiz, None).as_deref(), Some("1169925085"));

        // Configurado explicitamente com qualquer uma das duas formas, cai no accountID.
        assert_eq!(
            active_user(&raiz, Some("76561199130190813")).as_deref(),
            Some("1169925085")
        );
        assert_eq!(
            active_user(&raiz, Some("1169925085")).as_deref(),
            Some("1169925085")
        );
        let _ = fs::remove_dir_all(&raiz);
    }

    fn fixture() -> Vec<(String, BinValue)> {
        vec![
            (
                "0".to_string(),
                BinValue::Map(vec![
                    ("appid".to_string(), BinValue::Int(-12345)),
                    (
                        "AppName".to_string(),
                        BinValue::String("Meu Jogo".to_string()),
                    ),
                    (
                        "Exe".to_string(),
                        BinValue::String("C:\\Jogo\\jogo.exe".to_string()),
                    ),
                    (
                        "DevkitGameID".to_string(),
                        BinValue::String("gamesync:abc".to_string()),
                    ),
                    ("LastPlayTime".to_string(), BinValue::UInt64(42)),
                ]),
            ),
            (
                "1".to_string(),
                BinValue::Map(vec![
                    ("appid".to_string(), BinValue::Int(-999)),
                    (
                        "AppName".to_string(),
                        BinValue::String("Outro Jogo".to_string()),
                    ),
                    (
                        "DevkitGameID".to_string(),
                        BinValue::String("steam:123".to_string()),
                    ),
                ]),
            ),
        ]
    }

    /// O reinício só pode abrir a Steam depois que ela fechou de verdade, senão
    /// a nova instância sobe em cima da que ainda está gravando o perfil.
    #[test]
    fn espera_a_steam_fechar_antes_de_reabrir() {
        use std::cell::Cell;
        use std::time::Duration;

        // Fecha na terceira checagem: precisa esperar e então dar verdadeiro.
        let checagens = Cell::new(0);
        let fecha_logo = || {
            checagens.set(checagens.get() + 1);
            checagens.get() < 3
        };
        let fechou = esperar_steam_fechar(&fecha_logo, 10, Duration::from_millis(1));
        assert!(fechou, "deveria detectar o fechamento");
        assert_eq!(checagens.get(), 3, "parou de checar cedo demais");

        // Já estava fechada: não precisa esperar nenhuma checagem extra.
        let ja_fechada = Cell::new(0);
        let nunca_roda = || {
            ja_fechada.set(ja_fechada.get() + 1);
            false
        };
        assert!(esperar_steam_fechar(&nunca_roda, 10, Duration::from_millis(1)));
        assert_eq!(ja_fechada.get(), 1);

        // Não fecha dentro do tempo: devolve falso para o comando avisar em vez
        // de abrir uma segunda Steam.
        let sempre_roda = || true;
        assert!(!esperar_steam_fechar(
            &sempre_roda,
            3,
            Duration::from_millis(1)
        ));
    }

    /// O arquivo tem de terminar com o fechamento do mapa raiz, como o que a
    /// Steam grava. O dela, com um atalho de 336 bytes, termina em `08 08 08
    /// 08`; a nossa versão parava em `08 08 08` e a Steam recusava o arquivo
    /// inteiro na abertura.
    #[test]
    fn arquivo_termina_com_o_byte_de_fim_do_mapa_raiz() {
        let bytes = serialize_shortcuts(&fixture()).unwrap();
        assert_eq!(bytes.first(), Some(&0x00), "começa em 00 shortcuts");
        assert_eq!(bytes.last(), Some(&0x08), "falta o 0x08 final do mapa raiz");
        assert!(parse_shortcuts(&bytes).is_ok());
        // Era o nosso caso: o arquivo terminava no 0x08 que fecha a lista de
        // atalhos, sem o que fecha o mapa raiz. Com um atalho só, os dois
        // coincidem, então tiramos os dois últimos bytes de fim para simular.
        let sem_fim_raiz = &bytes[..bytes.len() - 1];
        assert!(parse_shortcuts(sem_fim_raiz).is_ok());
        let sem_nenhum_fim = serialize_shortcuts(&fixture())
            .map(|mut v| {
                v.pop();
                v.pop();
                v
            })
            .unwrap();
        assert!(parse_shortcuts(&sem_nenhum_fim).is_err());
    }

    #[test]
    fn binary_shortcuts_round_trip() {
        let entries = fixture();
        let bytes = serialize_shortcuts(&entries).unwrap();
        let parsed = parse_shortcuts(&bytes).unwrap();
        assert_eq!(parsed, entries);
        assert_eq!(entry_string(&parsed[0], "AppName").unwrap(), "Meu Jogo");
        assert_eq!(
            entry_string(&parsed[0], "DevkitGameID").unwrap(),
            "gamesync:abc"
        );
    }

    /// A Steam identifica cada atalho pela chave no `shortcuts.vdf`. Chave
    /// repetida faz o atalho ser descartado, e buraco na sequência (0, 1, 3,
    /// 4…) o deixa fora da biblioteca. Foi exatamente o que aconteceu: o app
    /// gravava as chaves com `entries.len()` e depois apagava os duplicados,
    /// deixando arquivos como 0, 1, 3, 4, 5, 6, 6 — 7 atalhos no arquivo, mas
    /// só alguns apareciam na Steam.
    #[test]
    fn chaves_quebradas_sao_renumeradas_ao_gravar() {
        let quebradas = vec![
            ("0".to_string(), shortcut_with("Fall Guys", r"D:\j\a.exe")),
            ("1".to_string(), shortcut_with("GTA", r"D:\j\b.exe")),
            ("3".to_string(), shortcut_with("Smm2recomp", r"D:\j\c.exe")),
            ("4".to_string(), shortcut_with("Forza", r"D:\j\d.exe")),
            ("6".to_string(), shortcut_with("Fortnite", r"D:\j\e.exe")),
            ("6".to_string(), shortcut_with("Scam", r"D:\j\f.exe")),
        ];
        let bytes = serialize_shortcuts(&quebradas).unwrap();
        let parsed = parse_shortcuts(&bytes).unwrap();
        let chaves: Vec<&str> = parsed.iter().map(|(chave, _)| chave.as_str()).collect();
        assert_eq!(
            chaves,
            ["0", "1", "2", "3", "4", "5"],
            "as chaves precisam ser 0..N-1 sem repetir nem faltar"
        );
    }

    #[test]
    fn grid_artwork_filenames_use_appid_and_suffix() {
        assert_eq!(grid_asset_name(-123, "", "png"), "4294967173.png");
        assert_eq!(grid_asset_name(42, "_hero", "webp"), "42_hero.webp");
        assert_eq!(grid_asset_name(42, "_logo", "jpg"), "42_logo.jpg");
        assert_eq!(grid_asset_name(42, "_icon", "png"), "42_icon.png");
    }

    #[test]
    fn removing_app_owned_shortcut_keeps_other_entries() {
        let entries = fixture();
        let markers = vec!["gamesync:abc".to_string()];
        let (removed, kept): (Vec<_>, Vec<_>) = entries.into_iter().partition(|entry| {
            entry_string(entry, "DevkitGameID").is_some_and(|value| markers.contains(&value))
        });
        assert_eq!(removed.len(), 1);
        assert_eq!(kept.len(), 1);
        assert_eq!(entry_string(&kept[0], "AppName").unwrap(), "Outro Jogo");
    }

    #[test]
    fn escolhe_o_executavel_do_jogo_e_nao_ferramentas() {
        // Estrutura real do Smm2recomp: o jogo fica na raiz e o compilador em zig\.
        let root = std::env::temp_dir().join(format!("gs-exe-{}", uuid::Uuid::new_v4()));
        let _ = std::fs::create_dir_all(root.join("zig"));
        let _ = std::fs::create_dir_all(root.join("python"));
        for file in ["smm2recomp.exe", "zig/zig.exe", "python/python.exe"] {
            let _ = std::fs::write(root.join(file), b"x");
        }
        let game = Game::new(
            crate::games::Launcher::Manual,
            "Smm2recomp".to_string(),
            root.display().to_string(),
        );
        let picked = find_executable(&game, false).expect("deveria achar um executável");
        assert_eq!(
            picked.file_name().unwrap().to_string_lossy().to_lowercase(),
            "smm2recomp.exe",
            "não deve escolher o compilador (zig.exe) nem o python"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn nao_duplica_atalho_do_mesmo_executavel() {
        let keep = shortcut_with("Forza Horizon 2", r"D:\Jogo\jogo.exe");
        let antigo = shortcut_with("(Forza Horizon 2) Pacote 1.0 x64", r"D:\Jogo\jogo.exe");
        let outro = shortcut_with("Outro Jogo", r"D:\Outro\outro.exe");
        let entries = vec![
            ("0".to_string(), antigo),
            ("1".to_string(), keep),
            ("2".to_string(), outro),
        ];
        let result = remove_duplicate_entries(entries, r"d:\jogo\jogo.exe", 1);
        assert_eq!(result.len(), 2, "o duplicado deveria sair");
        // As chaves precisam voltar a ser sequenciais para a Steam.
        assert_eq!(result[0].0, "0");
        assert_eq!(result[1].0, "1");
    }

    #[test]
    fn remover_um_jogo_nao_apaga_os_outros() {
        // 11/12 17:19:24 — remover UM atalho apagou os sete do GameSync.
        let ids = [
            "4bc48cf99746ab7a8d63",
            "f9467ece17474d50d954",
            "2ed68ccb307fa7dd876d",
            "19b614863fa226b3265d",
            "ac9fd3ab917fc7cfb729",
            "0139d78dc20664e93628",
            "98e019f042202ae5f75b",
        ];
        let entries: Vec<(String, BinValue)> = ids
            .iter()
            .enumerate()
            .map(|(i, id)| {
                (
                    i.to_string(),
                    shortcut_with_marker(
                        &format!("Jogo {i}"),
                        &format!(r"D:\Jogo{i}\jogo.exe"),
                        &format!("gamesync:{id}"),
                    ),
                )
            })
            .collect();
        // Semear um marcador antigo no formato por nome, que é o que o arquivo
        // do usuário tinha ("gamesync:Fortnite").
        let antigo = shortcut_with_marker("Fortnite", r"D:\Epic\Fortnite.exe", "gamesync:Fortnite");
        let mut todas = entries;
        todas.push(("7".to_string(), antigo));

        let removidos = vec![ids[0].to_string()];
        let (removed, kept): (Vec<(String, BinValue)>, Vec<(String, BinValue)>) = todas
            .into_iter()
            .partition(|entry| marca_pertence(entry, &removidos));
        assert_eq!(removed.len(), 1, "deveria remover só o jogo pedido");
        assert!(kept.len() >= 7, "os outros {} atalhos sumiram", 8 - kept.len());
    }

    #[test]
    fn remover_pelas_JOGADORAS_do_app_preserva_os_outros() {
        // Reproduz o arquivo REAL do usuário: 7 atalhos, incluindo o duplicado
        // "Fortnite" e o antigo marcador por nome. Remover UM jogo não pode
        // levar os outros — foi o que aconteceu em 11/12 às 17:19:24.
        let reais = [
            ("(Forza Horizon 2) Anthem 1.0.0.64 x64", r"D:\Games\FH2\azimuth.exe"),
            ("Fall Guys", r"D:\Epic games\FallGuys\RunFallGuys.exe"),
            ("Fortnite", r"D:\Epic games\Fortnite\FortniteBootstrapper.exe"),
            ("Grand Theft Auto V Enhanced", r"D:\Games\GTA5\GTA5_Enhanced.exe"),
            ("Grand Theft Auto San Andreas", r"D:\Games\GTA_SA\gta_sa.exe"),
            ("Fortnite", r"D:\Epic games\Fortnite\FortniteBootstrapper.exe"),
            ("Forza Horizon 2", r"D:\Games\FH2\azimuth.exe"),
            ("Scam With Your Friends", r"D:\Games\SW\Scam With Your Friends.exe"),
            ("Smm2recomp", r"D:\Games\Recomps\smm2recomp\smm2recomp.exe"),
        ];
        let marcadores = [
            "gamesync:c5f0359f34f308d2b3e0",
            "gamesync:4bc48cf99746ab7a8d63",
            "gamesync:Fortnite",
            "gamesync:2ed68ccb307fa7dd876d",
            "gamesync:19b614863fa226b3265d",
            "gamesync:f9467ece17474d50d954",
            "gamesync:98e019f042202ae5f75b",
            "gamesync:0139d78dc20664e93628",
            "gamesync:ac9fd3ab917fc7cfb729",
        ];
        let entries: Vec<(String, BinValue)> = reais
            .iter()
            .zip(marcadores.iter())
            .enumerate()
            .map(|(i, ((nome, exe), marca))| (i.to_string(), shortcut_with_marker(nome, exe, marca)))
            .collect();
        assert_eq!(entries.len(), 9);

        // Remover apenas o Smm2recomp.
        let (removed, kept): (Vec<(String, BinValue)>, Vec<(String, BinValue)>) = entries
            .into_iter()
            .partition(|entry| marca_pertence(entry, &["ac9fd3ab917fc7cfb729".to_string()]));
        assert_eq!(removed.len(), 1, "deveria sair só o Smm2recomp");
        assert_eq!(kept.len(), 8, "os outros 8 atalhos têm de ficar");
        let restantes: Vec<String> = kept
            .iter()
            .filter_map(|entry| entry_string(entry, "AppName"))
            .collect();
        for esperado in ["Fall Guys", "Scam With Your Friends", "Grand Theft Auto San Andreas"] {
            assert!(
                restantes.iter().any(|nome| nome == esperado),
                "{esperado} sumiu; sobraram: {restantes:?}"
            );
        }

        // A remoção total continua removendo tudo, inclusive o marcador antigo.
        let removidos_todos = kept
            .iter()
            .filter(|entry| {
                entry_string(entry, "DevkitGameID")
                    .is_some_and(|valor| valor.starts_with(MARKER))
            })
            .count();
        assert_eq!(removidos_todos, 8, "a remoção total deve alcançar todos");
    }

    #[test]
    fn limpeza_de_um_jogo_nao_toca_nos_outros() {
        // As limpezas por jogo só podem mexer nas entradas daquele jogo.
        let entries: Vec<(String, BinValue)> = [
            ("Fall Guys", "gamesync:4bc48cf99746ab7a8d63"),
            ("Fortnite", "gamesync:Fortnite"),
            ("Grand Theft Auto V Enhanced", "gamesync:2ed68ccb307fa7dd876d"),
            ("Smm2recomp", "gamesync:ac9fd3ab917fc7cfb729"),
        ]
        .iter()
        .enumerate()
        .map(|(i, (nome, marca))| {
            (
                i.to_string(),
                shortcut_with_marker(nome, &format!(r"D:\J\{i}.exe"), marca),
            )
        })
        .collect();
        let total = entries.len();
        // Marcador e executável de um jogo que NÃO está no arquivo.
        let depois = remove_duplicate_marker(entries.clone(), "gamesync:00000000000abcde", 0);
        assert_eq!(
            depois.len(),
            total,
            "remove_duplicate_marker apagou atalhos de outros jogos"
        );
        let depois = remove_duplicate_entries(depois, r"d:\j\999.exe", 0);
        assert_eq!(
            depois.len(),
            total,
            "remove_duplicate_entries apagou atalhos de outros jogos"
        );
        // As chaves continuam sequenciais, senão a Steam descarta as entradas.
        for (i, (chave, _)) in depois.iter().enumerate() {
            assert_eq!(chave, &i.to_string(), "chave fora de sequência: {chave}");
        }
    }

    fn shortcut_with_marker(name: &str, exe: &str, marker: &str) -> BinValue {
        BinValue::Map(vec![
            ("AppName".to_string(), BinValue::String(name.to_string())),
            ("Exe".to_string(), BinValue::String(exe.to_string())),
            (
                "DevkitGameID".to_string(),
                BinValue::String(marker.to_string()),
            ),
        ])
    }

    #[test]
    fn duplicado_do_proprio_jogo_e_resolvido_sem_tocar_nos_outros() {
        // O duplicado antigo (marcador por nome) do MESMO executável sai
        // quando o jogo é adicionado de novo, e só ele.
        let exe = r"D:\Epic\Fortnite\Fortnite.exe";
        let antigo = shortcut_with_marker("Fortnite", exe, "gamesync:Fortnite");
        let novo = shortcut_with_marker("Fortnite", exe, "gamesync:f9467ece17474d50d954");
        let outro = shortcut_with_marker("Outro Jogo", r"D:\Outro\outro.exe", "gamesync:abc");
        let entries = vec![
            ("0".to_string(), antigo),
            ("1".to_string(), outro),
            ("2".to_string(), novo),
        ];
        let chave = exe.replace('/', std::path::MAIN_SEPARATOR_STR).to_lowercase();
        let result = remove_duplicate_entries(entries, &chave, 2);
        assert_eq!(result.len(), 2, "o Fortnite antigo deveria sair");
        // A entrada do outro jogo continua intacta, e as chaves em sequência.
        assert_eq!(result[0].0, "0");
        assert_eq!(
            entry_string(&result[0], "AppName").as_deref(),
            Some("Outro Jogo")
        );
        assert_eq!(result[1].0, "1");
        assert_eq!(
            entry_string(&result[1], "AppName").as_deref(),
            Some("Fortnite")
        );
    }

    /// A entrada precisa ter exatamente os campos que a Steam grava, na mesma
    /// ordem, e "sortas"/"tags" no fim como mapa vazio. Faltando "sortas" (ou com
    /// texto dentro de "tags") a Steam descarta a entrada e o atalho desaparece
    /// da biblioteca na próxima abertura — foi o que aconteceu com 7 atalhos.
    #[test]
    fn entrada_tem_os_campos_que_a_steam_grava() {
        let mut game = Game::new(Launcher::Epic, "Fortnite".to_string(), r"D:\Epic".to_string());
        game.executable = Some(r"D:\Epic\Fortnite.exe".to_string());
        let entry = shortcut_entry(
            &game,
            Path::new(r"D:\Epic\Fortnite.exe"),
            -889168114,
            false,
            Path::new(r"C:\Steam"),
            &AppConfig::default(),
        )
        .1;
        let itens = match &entry {
            BinValue::Map(itens) => itens,
            _ => panic!("entrada deveria ser um mapa"),
        };
        let campos: Vec<&str> = itens.iter().map(|(k, _)| k.as_str()).collect();
        let esperado = [
            "appid",
            "AppName",
            "Exe",
            "StartDir",
            "icon",
            "ShortcutPath",
            "LaunchOptions",
            "IsHidden",
            "AllowDesktopConfig",
            "AllowOverlay",
            "OpenVR",
            "Devkit",
            "DevkitGameID",
            "DevkitOverrideAppID",
            "LastPlayTime",
            "FlatpakAppID",
            "sortas",
            "tags",
        ];
        assert_eq!(campos, esperado, "campos fora do que a Steam grava");
        let tags = itens.iter().find(|(k, _)| k == "tags").map(|(_, v)| v);
        assert_eq!(
            tags,
            Some(&BinValue::Map(Vec::new())),
            "\"tags\" precisa ser um mapa vazio"
        );
        let sortas = itens.iter().find(|(k, _)| k == "sortas").map(|(_, v)| v);
        assert_eq!(sortas, Some(&BinValue::String(String::new())));

        // E sobrevive a gravar e reler, com o mesmo conteúdo.
        let gravado = serialize_shortcuts(&[("0".to_string(), entry.clone())]).unwrap();
        let relido = parse_shortcuts(&gravado).unwrap();
        assert_eq!(relido.len(), 1);
        match &relido[0].1 {
            BinValue::Map(itens) => {
                let campos: Vec<&str> = itens.iter().map(|(k, _)| k.as_str()).collect();
                assert_eq!(campos, esperado);
            }
            _ => panic!("entrada relida deveria ser um mapa"),
        }
    }

    fn shortcut_with(name: &str, exe: &str) -> BinValue {
        BinValue::Map(vec![
            ("AppName".to_string(), BinValue::String(name.to_string())),
            ("Exe".to_string(), BinValue::String(exe.to_string())),
        ])
    }

    #[test]
    fn generated_appid_is_stable_and_has_high_bit() {
        let first = signed_app_id("C:\\Jogo\\jogo.exe", "Meu Jogo");
        let second = signed_app_id("C:\\Jogo\\jogo.exe", "Meu Jogo");
        assert_eq!(first, second);
        assert_ne!(first, 0);
        assert_eq!((first as u32) & 0x8000_0000, 0x8000_0000);
    }

    #[test]
    fn proton_launch_options_include_prefix() {
        let game = Game::new(
            Launcher::Epic,
            "Jogo".to_string(),
            "/games/Jogo".to_string(),
        );
        let config = AppConfig::default();
        let (_, value) = shortcut_entry(
            &game,
            Path::new("/games/Jogo/jogo.exe"),
            -42,
            true,
            Path::new("/home/jony/.steam/steam"),
            &config,
        );
        let launch = value
            .get("LaunchOptions")
            .and_then(BinValue::as_str)
            .unwrap();
        assert!(launch.contains("STEAM_COMPAT_DATA_PATH"));
        assert!(launch.contains("compatdata/-42"));
        assert!(launch.contains("%command%"));
    }

    fn compat_fixture() -> &'static str {
        r#"
        "InstallConfigStore"
        {
            "Software"
            {
                "Valve"
                {
                    "Steam"
                    {
                        "CompatToolMapping"
                        {
                            "123"
                            {
                                "name" "proton_9"
                                "config" ""
                                "Priority" "250"
                            }
                        }
                    }
                }
            }
        }
        "#
    }

    #[test]
    fn compat_mapping_is_inserted_once() {
        let fixture = compat_fixture();
        let once = ensure_compat_mapping(fixture, 456, "proton_experimental").unwrap();
        assert!(once.contains("\"456\""));
        assert!(once.contains("proton_experimental"));
        assert_eq!(once.matches("\"456\"").count(), 1);
        let twice = ensure_compat_mapping(&once, 456, "proton_experimental").unwrap();
        assert_eq!(once, twice);
        assert_eq!(twice.matches("\"456\"").count(), 1);
    }
}
