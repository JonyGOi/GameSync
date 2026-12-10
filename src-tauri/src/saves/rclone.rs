use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Serialize;
use tauri::{AppHandle, Manager};

use crate::config::CloudConfig;
use crate::games::Game;
use crate::saves::{load_index, load_snapshot, save_index, versions_root};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudVersion {
    pub id: String,
    pub size: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudCredentialsStatus {
    pub configured: bool,
    pub source: Option<String>,
    pub hint: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudStatus {
    pub available: bool,
    pub binary: Option<String>,
    pub version: Option<String>,
    pub remote: Option<String>,
    pub configured: bool,
    pub message: String,
    pub versions: Vec<CloudVersion>,
    pub latest_local: Option<String>,
    pub conflict: bool,
}

fn binary_candidates(app: &AppHandle, config: &CloudConfig) -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(path) = config
        .rclone_path
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        candidates.push(PathBuf::from(path));
    }
    if let Ok(resources) = app.path().resource_dir() {
        let name = if cfg!(windows) {
            "rclone.exe"
        } else {
            "rclone"
        };
        candidates.push(resources.join(name));
        candidates.push(resources.join("bin").join(name));
        candidates.push(resources.join("resources").join(name));
    }
    candidates
}

#[cfg(all(feature = "portable", windows))]
pub fn extract_portable_binary() -> Option<PathBuf> {
    static RCLONE: &[u8] = include_bytes!("../../resources/rclone.exe");
    let path = crate::paths::portable_root()?
        .join("bin")
        .join("rclone.exe");
    if std::fs::metadata(&path)
        .map(|metadata| metadata.len() == RCLONE.len() as u64)
        .unwrap_or(false)
    {
        return Some(path);
    }
    let parent = path.parent()?;
    std::fs::create_dir_all(parent).ok()?;
    let temporary = path.with_extension("tmp");
    std::fs::write(&temporary, RCLONE).ok()?;
    std::fs::rename(&temporary, &path).ok()?;
    Some(path)
}

pub fn locate_binary(app: &AppHandle, config: &CloudConfig) -> Option<PathBuf> {
    #[cfg(all(feature = "portable", windows))]
    if let Some(path) = extract_portable_binary() {
        return Some(path);
    }
    for candidate in binary_candidates(app, config) {
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    let name = if cfg!(windows) {
        "rclone.exe"
    } else {
        "rclone"
    };
    let mut probe = Command::new(name);
    probe.arg("version");
    hide_console_window(&mut probe);
    let output = probe.output().ok()?;
    if output.status.success() {
        return Some(PathBuf::from(name));
    }
    None
}

fn remote_root(config: &CloudConfig) -> Result<String, String> {
    let remote = config
        .remote
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| "Configure o remote do rclone, por exemplo gdrive:.".to_string())?;
    if !remote.contains(':') {
        return Err(
            "O remote precisa incluir o nome configurado no rclone (ex.: gdrive:).".to_string(),
        );
    }
    let folder = config.folder.trim().trim_matches('/');
    let folder = if folder.is_empty() {
        "GameSync"
    } else {
        folder
    };
    Ok(format!("{}/{folder}", remote.trim_end_matches('/')))
}

fn slug(value: &str) -> String {
    let mut output = String::new();
    for character in value.chars() {
        if character.is_ascii_alphanumeric() || character == '-' || character == '_' {
            output.push(character);
        } else if character == ' ' {
            output.push('-');
        }
    }
    output.truncate(80);
    if output.is_empty() {
        "game".to_string()
    } else {
        output
    }
}

fn game_remote(config: &CloudConfig, game: &Game) -> Result<String, String> {
    Ok(format!(
        "{}/games/{}",
        remote_root(config)?,
        slug(&format!("{}-{}", game.name, game.id))
    ))
}

pub const GOOGLE_DRIVE_REMOTE: &str = "gamesync-drive";

fn open_browser(url: &str) {
    let _ = tauri_plugin_opener::open_url(url, None::<&str>);
}

#[cfg(windows)]
fn hide_console_window(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn hide_console_window(_command: &mut Command) {}

fn extract_oauth_token(output: &str) -> Result<serde_json::Value, String> {
    let start = output
        .find('{')
        .ok_or_else(|| "O rclone não retornou o token de autorização.".to_string())?;
    let end = output
        .rfind('}')
        .ok_or_else(|| "Token de autorização incompleto.".to_string())?;
    let token: serde_json::Value = serde_json::from_str(&output[start..=end]).map_err(|error| {
        format!("Não foi possível interpretar o token do Google Drive: {error}")
    })?;
    if token.get("access_token").is_none() && token.get("refresh_token").is_none() {
        return Err("O Google não devolveu um token válido.".to_string());
    }
    Ok(token)
}

fn upsert_remote(existing: &str, block: &str) -> String {
    let header = format!("[{GOOGLE_DRIVE_REMOTE}]");
    let mut output = Vec::new();
    let mut inside = false;
    let mut replaced = false;
    for line in existing.lines() {
        if line.trim().starts_with('[') {
            if inside {
                inside = false;
            }
            if line.trim() == header {
                if !replaced {
                    output.push(block.trim_end().to_string());
                    replaced = true;
                }
                inside = true;
                continue;
            }
        }
        if !inside {
            output.push(line.to_string());
        }
    }
    if !replaced {
        if !output.is_empty() && !output.last().is_some_and(|line| line.is_empty()) {
            output.push(String::new());
        }
        output.push(block.trim_end().to_string());
    }
    format!("{}\n", output.join("\n").trim_end())
}

pub fn authorize_google_drive(
    app: &AppHandle,
    config: &CloudConfig,
) -> Result<serde_json::Value, String> {
    if config
        .remote_config_path
        .as_deref()
        .is_some_and(|value| !value.trim().is_empty())
    {
        return Err(
            "Remova o caminho de configuração personalizada do rclone para usar a conexão automática."
                .to_string(),
        );
    }
    let binary = locate_binary(app, config).ok_or_else(|| {
        "O rclone não foi encontrado. Instale o rclone ou use a versão portátil do GameSync."
            .to_string()
    })?;
    let mut command = Command::new(&binary);
    command
        .args(["authorize", "drive", "--auth-no-open-browser"])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    hide_console_window(&mut command);
    let mut child = command.spawn().map_err(|error| {
        format!("Não foi possível iniciar a conexão com o Google Drive: {error}")
    })?;
    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| "Não foi possível ler a autorização do rclone.".to_string())?;
    let mut stderr = child
        .stderr
        .take()
        .ok_or_else(|| "Não foi possível acompanhar a autorização do rclone.".to_string())?;
    let stdout_reader = std::thread::spawn(move || {
        use std::io::Read;
        let mut output = String::new();
        let _ = stdout.read_to_string(&mut output);
        output
    });
    let stderr_reader = std::thread::spawn(move || {
        use std::io::{BufRead, BufReader, Read};
        let mut reader = BufReader::new(&mut stderr);
        let mut captured = String::new();
        let mut line = String::new();
        loop {
            line.clear();
            match reader.read_line(&mut line) {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    if let Some(url) = line
                        .split_whitespace()
                        .find(|part| part.starts_with("http://127.0.0.1:53682/auth"))
                    {
                        open_browser(url.trim());
                    }
                    captured.push_str(&line);
                }
            }
        }
        let mut rest = String::new();
        let _ = reader.read_to_string(&mut rest);
        captured.push_str(&rest);
        captured
    });
    let started = std::time::Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if started.elapsed() > std::time::Duration::from_secs(300) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(
                    "A autorização do Google Drive expirou. Tente conectar novamente.".to_string(),
                );
            }
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(200)),
            Err(error) => {
                let _ = child.kill();
                return Err(format!(
                    "Falha ao acompanhar a autorização do Google: {error}"
                ));
            }
        }
    }
    let status = child
        .wait()
        .map_err(|error| format!("Falha ao concluir a autorização do Google: {error}"))?;
    let stdout = stdout_reader.join().unwrap_or_default();
    let stderr = stderr_reader.join().unwrap_or_default();
    if !status.success() {
        let detail = format!("{stderr}\n{stdout}");
        if detail.contains("rate_limit_exceeded") {
            return Err(
                "O Google bloqueou temporariamente o login automático (erro 403: rate_limit_exceeded). \
                 Esse limite é do aplicativo público usado pelo rclone, não da sua conta. \
                 Aguarde algumas horas e tente de novo. Em Avançado, você também pode usar uma \
                 configuração própria do rclone se já tiver uma."
                    .to_string(),
            );
        }
        let detail: String = stderr.trim().chars().take(700).collect();
        return Err(format!("O Google Drive não autorizou a conexão. {detail}"));
    }
    extract_oauth_token(&stdout)
}

pub fn save_google_drive_token(token: &serde_json::Value) -> Result<(), String> {
    let block = format!(
        "[{GOOGLE_DRIVE_REMOTE}]\ntype = drive\nscope = drive\ntoken = {}\n",
        token
    );
    let existing = crate::security::cloud_credentials()?.unwrap_or_default();
    crate::security::set_cloud_credentials(&upsert_remote(&existing, &block))
}

fn remove_remote(existing: &str, remote: &str) -> String {
    let header = format!("[{remote}]");
    let mut output = Vec::new();
    let mut inside = false;
    for line in existing.lines() {
        if line.trim().starts_with('[') {
            inside = line.trim() == header;
        }
        if !inside {
            output.push(line.to_string());
        }
    }
    output.join("\n").trim_end().to_string()
}

pub fn remove_google_drive_token() -> Result<(), String> {
    let Some(existing) = crate::security::cloud_credentials()? else {
        return Ok(());
    };
    let remaining = remove_remote(&existing, GOOGLE_DRIVE_REMOTE);
    if remaining.is_empty() {
        crate::security::delete_cloud_credentials()
    } else {
        crate::security::set_cloud_credentials(&format!("{remaining}\n"))
    }
}

fn run(app: &AppHandle, config: &CloudConfig, arguments: &[String]) -> Result<String, String> {
    let binary = locate_binary(app, config).ok_or_else(|| {
        "O rclone não foi encontrado. Instale o rclone ou informe o caminho nas configurações."
            .to_string()
    })?;
    let mut command = Command::new(&binary);
    command.args(arguments);
    hide_console_window(&mut command);
    let mut temporary_config: Option<PathBuf> = None;
    if let Some(path) = config
        .remote_config_path
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        command.arg("--config").arg(path);
    } else if let Some(contents) = crate::security::cloud_credentials()? {
        let path =
            std::env::temp_dir().join(format!("gamesync-rclone-{}.conf", uuid::Uuid::new_v4()));
        std::fs::write(&path, contents).map_err(|error| {
            format!("Não foi possível preparar a configuração temporária do rclone: {error}")
        })?;
        command.arg("--config").arg(&path);
        temporary_config = Some(path);
    }
    command.arg("--non-interactive").arg("--stats").arg("0");
    let output = command.output();
    if let Some(path) = temporary_config {
        let _ = std::fs::remove_file(path);
    }
    let output = output.map_err(|error| format!("Não foi possível executar o rclone: {error}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if !output.status.success() {
        let detail = if stderr.is_empty() { stdout } else { stderr };
        return Err(format!("O rclone falhou: {detail}"));
    }
    Ok(stdout)
}

pub fn list_remote_versions(
    app: &AppHandle,
    config: &CloudConfig,
    game: &Game,
) -> Result<Vec<CloudVersion>, String> {
    let folder = game_remote(config, game)?;
    let output = run(
        app,
        config,
        &[
            "lsf".to_string(),
            folder,
            "--dirs-only".to_string(),
            "--max-depth".to_string(),
            "1".to_string(),
        ],
    )?;
    let mut versions: Vec<CloudVersion> = output
        .lines()
        .map(|line| line.trim().trim_end_matches('/'))
        .filter(|line| !line.is_empty())
        .map(|line| CloudVersion {
            id: line.to_string(),
            size: None,
        })
        .collect();
    versions.sort_by(|left, right| right.id.cmp(&left.id));
    Ok(versions)
}

fn has_remote_conflict(local: Option<&str>, remote: Option<&CloudVersion>) -> bool {
    match (local, remote) {
        (Some(local), Some(remote)) => remote.id.as_str() > local,
        _ => false,
    }
}

pub fn versions_to_delete(versions: &[CloudVersion], keep: u8) -> Vec<String> {
    let keep = usize::from(keep.clamp(1, 5));
    versions
        .iter()
        .skip(keep)
        .map(|version| version.id.clone())
        .collect()
}

pub fn status(app: &AppHandle, config: &CloudConfig, game: Option<&Game>) -> CloudStatus {
    let Some(binary) = locate_binary(app, config) else {
        return CloudStatus {
            available: false,
            binary: None,
            version: None,
            remote: config.remote.clone(),
            configured: false,
            message: "rclone não encontrado. Instale o rclone e reinicie o GameSync.".to_string(),
            versions: Vec::new(),
            latest_local: None,
            conflict: false,
        };
    };
    let mut version_command = Command::new(&binary);
    version_command.arg("version");
    hide_console_window(&mut version_command);
    let version = version_command
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| {
            String::from_utf8_lossy(&output.stdout)
                .lines()
                .next()
                .unwrap_or_default()
                .trim()
                .to_string()
        });
    let latest_local = game.and_then(|game| {
        load_index(app)
            .ok()?
            .versions
            .into_iter()
            .filter(|item| item.game_id == game.id)
            .map(|item| item.id)
            .max()
    });
    let versions = match game {
        Some(game) => list_remote_versions(app, config, game).unwrap_or_default(),
        None => Vec::new(),
    };
    let credentials = crate::security::cloud_credentials().ok().flatten();
    let conflict = has_remote_conflict(latest_local.as_deref(), versions.first());
    CloudStatus {
        available: true,
        binary: Some(binary.display().to_string()),
        version,
        remote: config.remote.clone(),
        configured: config
            .remote
            .as_deref()
            .map(|value| value.contains(':'))
            .unwrap_or(false)
            && (remote_config_exists(config) || credentials.is_some()),
        message: if game.is_some() && config.enabled {
            "Pronto para sincronizar.".to_string()
        } else {
            "rclone disponível.".to_string()
        },
        versions,
        latest_local,
        conflict,
    }
}

pub fn upload_version(
    app: &AppHandle,
    config: &CloudConfig,
    game: &Game,
    version_id: &str,
    force: bool,
) -> Result<CloudStatus, String> {
    if !config.enabled {
        return Err("Ative a sincronização na nuvem nas configurações.".to_string());
    }
    let remote_versions = list_remote_versions(app, config, game)?;
    let index = load_index(app)?;
    let local_latest = index
        .versions
        .iter()
        .filter(|version| version.game_id == game.id)
        .map(|version| version.id.clone())
        .max();
    if !force && has_remote_conflict(local_latest.as_deref(), remote_versions.first()) {
        return Err(
            "Conflito: existe uma versão mais recente na nuvem. Baixe ou force o envio."
                .to_string(),
        );
    }
    let local_dir = versions_root(app)?.join(version_id);
    if !local_dir.join("snapshot.json").is_file() {
        return Err("A versão local não foi encontrada.".to_string());
    }
    let target = format!("{}/{version_id}", game_remote(config, game)?);
    run(
        app,
        config,
        &[
            "copy".to_string(),
            local_dir.display().to_string(),
            target,
            "--create-empty-src-dirs".to_string(),
        ],
    )?;
    let versions = list_remote_versions(app, config, game)?;
    for old in versions_to_delete(&versions, config.keep_versions) {
        let path = format!("{}/{}", game_remote(config, game)?, old);
        let _ = run(
            app,
            config,
            &["purge".to_string(), path, "--rmdirs".to_string()],
        );
        log::info!("Versão antiga removida da nuvem: {old}");
    }
    Ok(status(app, config, Some(game)))
}

pub fn download_version(
    app: &AppHandle,
    config: &CloudConfig,
    game: &Game,
    version_id: &str,
) -> Result<String, String> {
    if !version_id
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || character == '-' || character == '_')
    {
        return Err("Versão remota inválida.".to_string());
    }
    let destination = versions_root(app)?.join(version_id);
    if destination.exists() {
        return Err("Esta versão já existe localmente.".to_string());
    }
    let source = format!("{}/{version_id}", game_remote(config, game)?);
    run(
        app,
        config,
        &[
            "copy".to_string(),
            source,
            destination.display().to_string(),
        ],
    )?;
    let record = load_snapshot(app, version_id)?;
    if record.version.game_id != game.id {
        let _ = std::fs::remove_dir_all(&destination);
        return Err("A versão baixada pertence a outro jogo.".to_string());
    }
    let mut index = load_index(app)?;
    if !index
        .versions
        .iter()
        .any(|version| version.id == record.version.id)
    {
        index.versions.push(record.version.clone());
        save_index(app, &index)?;
    }
    log::info!("Versão {version_id} baixada da nuvem para {}", game.name);
    Ok(record.version.id)
}

pub fn credentials_status() -> CloudCredentialsStatus {
    let mut configured = false;
    let mut source = None;
    if let Ok(Some(_)) = crate::security::cloud_credentials() {
        configured = true;
        source = Some("Cofre do sistema".to_string());
    }
    CloudCredentialsStatus {
        configured,
        source,
        hint: "Cole o conteúdo do rclone.conf; ele fica no cofre do sistema e nunca é gravado no config.json."
            .to_string(),
    }
}

pub fn remote_config_exists(config: &CloudConfig) -> bool {
    config
        .remote_config_path
        .as_deref()
        .filter(|value| !value.trim().is_empty())
        .map(Path::new)
        .map(Path::exists)
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conflict_detects_newer_remote_version() {
        let remote = CloudVersion {
            id: "20260109-120000-bbbb".to_string(),
            size: None,
        };
        assert!(has_remote_conflict(
            Some("20260108-120000-aaaa"),
            Some(&remote)
        ));
        assert!(!has_remote_conflict(
            Some("20260110-120000-cccc"),
            Some(&remote)
        ));
        assert!(!has_remote_conflict(None, Some(&remote)));
        assert!(!has_remote_conflict(Some("20260108-120000-aaaa"), None));
    }

    #[test]
    fn retention_keeps_newest_versions() {
        let versions: Vec<CloudVersion> = ["v5", "v4", "v3", "v2", "v1"]
            .into_iter()
            .map(|id| CloudVersion {
                id: id.to_string(),
                size: None,
            })
            .collect();
        assert_eq!(versions_to_delete(&versions, 5), Vec::<String>::new());
        assert_eq!(versions_to_delete(&versions, 3), vec!["v2", "v1"]);
        assert_eq!(versions_to_delete(&versions, 0).len(), 4);
    }

    #[test]
    fn slug_is_filesystem_safe() {
        assert_eq!(slug("Baldur's Gate 3"), "Baldurs-Gate-3");
        assert_eq!(slug("../../"), "game");
    }

    #[test]
    fn extracts_google_token_from_rclone_output() {
        let output = "Paste the following into your remote machine --->\n{\"access_token\":\"a\",\"refresh_token\":\"r\",\"expiry\":\"2030-01-01T00:00:00Z\"}\n<---End paste";
        let token = extract_oauth_token(output).unwrap();
        assert_eq!(token["refresh_token"], "r");
    }

    #[test]
    fn google_remote_removal_keeps_other_sections() {
        let existing =
            "[outro]\ntype = s3\n\n[gamesync-drive]\ntype = drive\ntoken = {\"old\":true}\n";
        let remaining = remove_remote(existing, GOOGLE_DRIVE_REMOTE);
        assert!(remaining.contains("[outro]\ntype = s3"));
        assert!(!remaining.contains("gamesync-drive"));
        assert_eq!(
            remove_remote("[gamesync-drive]\ntype = drive\n", GOOGLE_DRIVE_REMOTE),
            ""
        );
    }

    #[test]
    fn google_remote_replaces_only_gamesync_section() {
        let existing =
            "[outro]\ntype = s3\n\n[gamesync-drive]\ntype = drive\ntoken = {\"old\":true}\n";
        let merged = upsert_remote(
            existing,
            "[gamesync-drive]\ntype = drive\ntoken = {\"new\":true}",
        );
        assert!(merged.contains("[outro]\ntype = s3"));
        assert!(merged.contains("\"new\":true"));
        assert!(!merged.contains("\"old\":true"));
    }
}
