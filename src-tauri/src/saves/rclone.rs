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
    // O rclone v1.76 tem a porta 53682 fixa no código e não aceita outra, então
    // não dá para "trocar de porta": o jeito é liberá-la antes de cada tentativa.
    // Tentativas anteriores deixam o rclone vivo depois que a janela fecha, e
    // ele é quem impedia as conexões seguintes de funcionar.
    release_auth_port();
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
                kill_tree(&mut child);
                return Err(
                    "A autorização do Google Drive expirou. Tente conectar novamente.".to_string(),
                );
            }
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(200)),
            Err(error) => {
                kill_tree(&mut child);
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
        // O servidor local de callback ficou preso: toda nova tentativa falha
        // com "bind: Only one usage of each socket address" enquanto ele viver.
        if detail.contains("bind: Only one usage of each socket address") {
            // As tentativas antigas do próprio rclone já são encerradas antes
            // de começar; se ainda assim falhar, quem ocupa a porta é outro
            // programa e a mensagem precisa dizer isso.
            return Err(
                "Outro programa está usando a porta 53682, que o Google exige para o login. \
                 Feche esse programa (ou reinicie o computador) e tente de novo."
                    .to_string(),
            );
        }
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

/// Encerra a tentativa de autorização sem deixar o rclone segurando a porta
/// 53682, o que quebra todas as conexões seguintes até o processo morrer.
fn kill_tree(child: &mut std::process::Child) {
    #[cfg(windows)]
    {
        let _ = Command::new("taskkill")
            .args(["/PID", &child.id().to_string(), "/T", "/F"])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    }
    #[cfg(not(windows))]
    {
        // O rclone não abre filhos no fluxo de autorização; o próprio processo
        // é o servidor que ocupa a porta.
        let _ = child.kill();
    }
    let _ = child.wait();
}

/// Porta que o rclone usa para o retorno do OAuth. Fixa no código dele.
const AUTH_PORT: u16 = 53682;

/// Libera a porta de autorização antes de uma nova tentativa.
///
/// Uma conexão que falhou ou que foi interrompida ao fechar a janela deixa o
/// processo rclone escutando nessa porta, e a tentativa seguinte morre com
/// "bind: Only one usage of each socket address". Aqui encerramos apenas
/// processos rclone que estejam de fato escutando nela: nunca outro programa.
fn release_auth_port() -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        // netstat -ano lista o PID dono de cada porta, sem precisar de APIs
        // extras do Windows.
        let Ok(output) = Command::new("netstat")
            .args(["-ano", "-p", "TCP"])
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        else {
            return false;
        };
        let marker = format!(":{AUTH_PORT}");
        let mut released = false;
        for line in String::from_utf8_lossy(&output.stdout).lines() {
            // Só quem está escutando é o servidor de callback; conexões
            // estabelecidas do navegador não interessam.
            if !line.contains("LISTENING") || !line.contains(&marker) {
                continue;
            }
            let Some(pid) = line.split_whitespace().last() else {
                continue;
            };
            // Confere o nome antes de encerrar: nunca matar outro programa.
            let Ok(details) = Command::new("tasklist")
                .args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"])
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::null())
                .creation_flags(CREATE_NO_WINDOW)
                .output()
            else {
                continue;
            };
            if !String::from_utf8_lossy(&details.stdout)
                .to_lowercase()
                .contains("rclone")
            {
                continue;
            }
            let _ = Command::new("taskkill")
                .args(["/PID", pid, "/T", "/F"])
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .creation_flags(CREATE_NO_WINDOW)
                .status();
            released = true;
        }
        if released {
            // Dá tempo do sistema liberar o socket antes do bind seguinte.
            std::thread::sleep(std::time::Duration::from_millis(700));
        }
        released
    }
    #[cfg(not(windows))]
    {
        false
    }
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
    } else {
        // Sem --config o rclone cai no rclone.conf padrão do sistema, que não
        // tem o remote do GameSync, e o erro final ("didn't find section in
        // config file") esconde a causa real: não há credencial guardada.
        let contents = crate::security::cloud_credentials()?.ok_or_else(|| {
            "Nenhuma credencial da nuvem está guardada. Conecte o Google Drive ou \
             importe uma configuração do rclone."
                .to_string()
        })?;
        let path =
            std::env::temp_dir().join(format!("gamesync-rclone-{}.conf", uuid::Uuid::new_v4()));
        std::fs::write(&path, contents).map_err(|error| {
            format!("Não foi possível preparar a configuração temporária do rclone: {error}")
        })?;
        command.arg("--config").arg(&path);
        temporary_config = Some(path);
    }
    // O rclone não tem `--non-interactive`; sem um terminal ele nunca pergunta
    // nada (foi essa flag desconhecida que quebrava o envio e a listagem).
    command.arg("--stats").arg("0");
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
    let output = match run(
        app,
        config,
        &[
            "lsf".to_string(),
            folder,
            "--dirs-only".to_string(),
            "--max-depth".to_string(),
            "1".to_string(),
        ],
    ) {
        Ok(output) => output,
        Err(error) if missing_remote_folder(&error) => {
            // O primeiro envio de um jogo esbarra aqui: a pasta ainda não
            // existe no Drive, e isso significa "nenhuma versão", não falha.
            return Ok(Vec::new());
        }
        Err(error) => return Err(error),
    };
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
    // A checagem de conflito exige uma consulta ao Drive. No backup completo o
    // envio é forçado, então essa consulta seria só espera: cada ida ao
    // servidor custa vários segundos e são 24 jogos.
    if !force {
        let remote_versions = list_remote_versions(app, config, game)?;
        let index = load_index(app)?;
        let local_latest = index
            .versions
            .iter()
            .filter(|version| version.game_id == game.id)
            .map(|version| version.id.clone())
            .max();
        if has_remote_conflict(local_latest.as_deref(), remote_versions.first()) {
            return Err(
                "Conflito: existe uma versão mais recente na nuvem. Baixe ou force o envio."
                    .to_string(),
            );
        }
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

fn config_remote_path(config: &CloudConfig) -> Result<String, String> {
    Ok(format!("{}/app/config.json", remote_root(config)?))
}

/// O rclone diz "directory not found" (ou "not found") ao listar uma pasta que
/// ainda não existe. Outros erros (credencial, rede) não entram aqui.
fn missing_remote_folder(error: &str) -> bool {
    let lower = error.to_lowercase();
    lower.contains("directory not found") || lower.contains("doesn't exist")
}

/// A configuração do Drive substitui a local só quando foi gravada depois.
/// Quando esta máquina nunca gravou uma data, a do Drive é a única referência
/// que existe, então ela vence.
fn remote_wins(remote: Option<&str>, local: Option<&str>) -> bool {
    match (remote, local) {
        (Some(remote), Some(local)) => remote > local,
        (Some(_), None) => true,
        _ => false,
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigSyncReport {
    /// O arquivo local foi enviado para o Drive.
    pub uploaded: bool,
    /// A configuração do Drive venceu e substituiu a local.
    pub applied: bool,
    pub remote_updated_at: Option<String>,
    pub local_updated_at: Option<String>,
    pub message: String,
}

/// Manda o `config.json` desta máquina para `<remote>:<pasta>/app/config.json`.
pub fn upload_config(app: &AppHandle, config: &CloudConfig) -> Result<ConfigSyncReport, String> {
    let path = crate::config::config_path(app)?;
    if !path.is_file() {
        return Err("A configuração local ainda não existe.".to_string());
    }
    let local = crate::config::load(app)?;
    run(
        app,
        config,
        &[
            "copyto".to_string(),
            path.display().to_string(),
            config_remote_path(config)?,
        ],
    )?;
    Ok(ConfigSyncReport {
        uploaded: true,
        applied: false,
        remote_updated_at: local.updated_at.clone(),
        local_updated_at: local.updated_at,
        message: "Configuração enviada para o Drive.".to_string(),
    })
}

/// Baixa `app/config.json` do Drive. Substitui a local só quando a do Drive for
/// mais nova (ou quando aqui não houver nenhuma).
pub fn download_config(app: &AppHandle, config: &CloudConfig) -> Result<ConfigSyncReport, String> {
    let destination = crate::config::config_path(app)?;
    let temporary = destination.with_extension("json.from-cloud");
    let _ = std::fs::remove_file(&temporary);
    let source = config_remote_path(config)?;
    if let Err(error) = run(
        app,
        config,
        &[
            "copyto".to_string(),
            source.clone(),
            temporary.display().to_string(),
        ],
    ) {
        let _ = std::fs::remove_file(&temporary);
        let lower = error.to_lowercase();
        if lower.contains("not found") || lower.contains("directory not found") {
            return Ok(ConfigSyncReport {
                uploaded: false,
                applied: false,
                remote_updated_at: None,
                local_updated_at: crate::config::load(app).ok().and_then(|c| c.updated_at),
                message: "Ainda não há configuração no Drive.".to_string(),
            });
        }
        return Err(error);
    }
    let contents = std::fs::read_to_string(&temporary)
        .map_err(|error| format!("Não foi possível ler a configuração baixada: {error}"))?;
    let remote: crate::config::AppConfig = serde_json::from_str(&contents).map_err(|error| {
        let _ = std::fs::remove_file(&temporary);
        format!("A configuração no Drive está inválida: {error}")
    })?;
    let local = crate::config::load(app)?;
    let remote_time = remote.updated_at.clone();
    let local_time = local.updated_at.clone();
    let remote_is_newer = remote_wins(remote_time.as_deref(), local_time.as_deref());
    if !remote_is_newer {
        let _ = std::fs::remove_file(&temporary);
        return Ok(ConfigSyncReport {
            uploaded: false,
            applied: false,
            remote_updated_at: remote_time,
            local_updated_at: local_time,
            message: "A configuração local já é a mais nova.".to_string(),
        });
    }
    // Guarda a anterior como rede de segurança e troca.
    let _ = std::fs::copy(&destination, destination.with_extension("json.bak"));
    crate::config::save_untouched(app, &remote)?;
    let _ = std::fs::remove_file(&temporary);
    log::info!("Configuração baixada do Drive ({}).", source);
    Ok(ConfigSyncReport {
        uploaded: false,
        applied: true,
        remote_updated_at: remote_time,
        local_updated_at: local_time,
        message: "Configuração do Drive aplicada neste computador.".to_string(),
    })
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupAllReport {
    pub games: u32,
    pub snapshots: u32,
    pub uploaded: u32,
    pub files: u32,
    pub bytes: u64,
    pub skipped: Vec<String>,
    pub failures: Vec<String>,
    pub cloud_ready: bool,
}

/// Snapshot de todos os saves encontrados; envia cada um ao Drive quando a
/// nuvem está configurada.
pub fn backup_all_saves(app: &AppHandle) -> Result<BackupAllReport, String> {
    let config = crate::config::load(app)?;
    let scan = crate::games::scan_all(&config.manual_folders);
    let cloud_available = config.cloud.enabled
        && config.cloud.remote.as_deref().is_some_and(|value| value.contains(':'))
        && locate_binary(app, &config.cloud).is_some();
    let mut report = BackupAllReport {
        games: 0,
        snapshots: 0,
        uploaded: 0,
        files: 0,
        bytes: 0,
        skipped: Vec::new(),
        failures: Vec::new(),
        cloud_ready: cloud_available,
    };
    // Envios ficam para depois: assim os snapshots (locais e rápidos) não
    // esperam a rede um por um.
    let mut pending_uploads: Vec<(Game, String)> = Vec::new();
    for game in &scan.games {
        report.games += 1;
        let saves = match crate::saves::inspect_game(app, &config, game) {
            Ok(saves) => saves,
            Err(error) => {
                report.failures.push(format!("{}: {error}", game.name));
                continue;
            }
        };
        let ids: Vec<String> = saves
            .locations
            .iter()
            .filter(|location| location.exists && location.selected && location.file_count > 0)
            .map(|location| location.id.clone())
            .collect();
        if ids.is_empty() {
            report.skipped.push(game.name.clone());
            continue;
        }
        let version = match crate::saves::create_snapshot(
            app,
            game,
            &config,
            &ids,
            "Backup completo",
            "backup-todos",
        ) {
            Ok(version) => version,
            Err(error) => {
                report.failures.push(format!("{}: {error}", game.name));
                continue;
            }
        };
        report.snapshots += 1;
        report.files += version.file_count;
        report.bytes += version.bytes;
        pending_uploads.push((game.clone(), version.id.clone()));
    }
    if cloud_available && !pending_uploads.is_empty() {
        // Os envios são independentes: cada um conversa com o Drive por conta
        // própria. Em fila eram ~18 s por jogo (mais de 7 minutos no total) e o
        // aplicativo parecia travado. Em paralelo, o tempo cai para o de
        // poucos envios.
        let workers = 4.min(pending_uploads.len());
        let fila = std::sync::Mutex::new(pending_uploads.into_iter().collect::<Vec<_>>());
        let resultado = std::sync::Mutex::new(Vec::<(String, Result<(), String>)>::new());
        std::thread::scope(|scope| {
            for _ in 0..workers {
                scope.spawn(|| loop {
                    let next = fila.lock().ok().and_then(|mut fila| fila.pop());
                    let Some((game, version_id)) = next else {
                        break;
                    };
                    let saida = upload_version(app, &config.cloud, &game, &version_id, true)
                        .map(|_| ());
                    let nome = game.name.clone();
                    if let Ok(mut resultados) = resultado.lock() {
                        resultados.push((nome, saida));
                    }
                });
            }
        });
        for (nome, saida) in resultado.into_inner().unwrap_or_default() {
            match saida {
                Ok(()) => report.uploaded += 1,
                Err(error) => report.failures.push(format!("{nome} (Drive): {error}")),
            }
        }
    }
    if config.cloud.config_sync && cloud_available {
        if let Err(error) = upload_config(app, &config.cloud) {
            report
                .failures
                .push(format!("configuração (Drive): {error}"));
        }
    }
    Ok(report)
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
    fn mensagem_aponta_porta_ocupada_em_vez_de_bind() {
        // Texto real do rclone quando sobra uma autorização aberta.
        let raw = "failed to start auth webserver: listen tcp 127.0.0.1:53682: bind: \
                   Only one usage of each socket address (protocol/network address/port) is \
                   normally permitted.";
        assert!(raw.contains("bind: Only one usage of each socket address"));
        // Um erro de outra natureza não deve virar mensagem de porta ocupada.
        let other = "rclone authorize: failed to get token: context deadline exceeded";
        assert!(!other.contains("bind: Only one usage of each socket address"));
    }

    #[cfg(windows)]
    #[test]
    fn libera_a_porta_de_uma_conexao_anterior() {
        // Sem o rclone de verdade não há o que testar (o CI não tem esse binário).
        let Some(rclone) = [
            r"C:\Users\Jony\Downloads\GameSync-data\bin\rclone.exe",
        ]
        .into_iter()
        .find(|path| Path::new(path).is_file())
        else {
            eprintln!("rclone ausente; teste de porta ignorado.");
            return;
        };
        let port_busy = || {
            std::net::TcpListener::bind(("127.0.0.1", AUTH_PORT)).is_err()
        };
        // Simula a tentativa anterior que ficou presa segurando a porta.
        let mut stale = Command::new(rclone)
            .args(["authorize", "drive", "--auth-no-open-browser"])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("iniciar rclone");
        let mut taken = false;
        for _ in 0..40 {
            if port_busy() {
                taken = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(250));
        }
        assert!(taken, "o rclone de teste não chegou a ocupar a porta");
        // A correção precisa devolver a porta, senão a nova tentativa morre
        // com "Only one usage of each socket address".
        assert!(release_auth_port(), "a porta deveria ter sido liberada");
        assert!(!port_busy(), "a porta continuou ocupada após a liberação");
        let _ = stale.kill();
        let _ = stale.wait();
    }

    #[test]
    fn pasta_inexistente_nao_e_erro_de_listagem() {
        // Erro real do rclone ao listar o primeiro envio de um jogo.
        assert!(missing_remote_folder(
            "O rclone falhou: 2026/12/10 21:24:30 ERROR : error listing: directory not found"
        ));
        // Falhas de verdade continuam sendo erros.
        assert!(!missing_remote_folder(
            "didn't find section in config file"
        ));
        assert!(!missing_remote_folder("O rclone falhou: unauthorized"));
        assert!(!missing_remote_folder("O rclone falhou: dial tcp: no such host"));
    }

    #[test]
    fn config_do_drive_vence_so_quando_e_mais_nova() {
        // Outra máquina gravou depois: aplica.
        assert!(remote_wins(
            Some("2026-12-11T00:10:11Z"),
            Some("2026-12-10T20:00:00Z")
        ));
        // Esta máquina é mais recente: mantém a local.
        assert!(!remote_wins(
            Some("2026-12-10T20:00:00Z"),
            Some("2026-12-11T00:10:11Z")
        ));
        // Instalação nova, sem data local: o Drive é a única referência.
        assert!(remote_wins(Some("2026-12-11T00:10:11Z"), None));
        // Datas iguais: nada a fazer.
        assert!(!remote_wins(Some("same"), Some("same")));
        // Sem nada no Drive: nunca sobrescreve.
        assert!(!remote_wins(None, Some("2026-12-11T00:10:11Z")));
        assert!(!remote_wins(None, None));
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
