use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Manager};
use url::Url;

use crate::config::{self, ArtworkFilters, GameArtwork};
use crate::games::Game;
use crate::security;

const API_BASE: &str = "https://www.steamgriddb.com/api/v2";
const CACHE_TTL: Duration = Duration::from_secs(60 * 60 * 12);
const MAX_IMAGE_BYTES: u64 = 25 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamGridDbStatus {
    pub configured: bool,
    pub hint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameSearchResult {
    pub id: u64,
    pub name: String,
    pub release_date: Option<i64>,
    pub verified: bool,
    pub types: Vec<String>,
    pub steam_app_id: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtworkAsset {
    pub id: u64,
    pub url: String,
    pub thumb: String,
    pub width: u32,
    pub height: u32,
    pub style: String,
    pub mime: String,
    pub author: String,
    pub score: i64,
    pub upvotes: i64,
    pub downvotes: i64,
    pub nsfw: bool,
    pub humor: bool,
    pub epilepsy: bool,
    pub language: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtworkGallery {
    pub sgdb_game_id: u64,
    pub game_name: String,
    pub steam_app_id: Option<u32>,
    pub grid: Vec<ArtworkAsset>,
    pub hero: Vec<ArtworkAsset>,
    pub logo: Vec<ArtworkAsset>,
    pub icon: Vec<ArtworkAsset>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtworkQuery {
    pub asset_type: String,
    pub dimensions: Option<Vec<String>>,
    pub styles: Option<Vec<String>>,
    pub mimes: Option<Vec<String>>,
    pub nsfw: Option<bool>,
    pub humor: Option<bool>,
    pub epilepsy: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectedArtwork {
    pub asset_type: String,
    pub image_id: u64,
    pub url: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppliedArtwork {
    pub sgdb_game_id: u64,
    pub artwork: GameArtwork,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CacheDocument {
    fetched_at: i64,
    payload: Value,
}

fn api_url(path: &str, query: &[(&str, String)]) -> String {
    let mut url = format!("{API_BASE}/{}", path.trim_start_matches('/'));
    let pairs: Vec<(String, String)> = query
        .iter()
        .filter(|(_, value)| !value.is_empty())
        .map(|(key, value)| (key.to_string(), value.clone()))
        .collect();
    if !pairs.is_empty() {
        url.push('?');
        url.push_str(
            &url::form_urlencoded::Serializer::new(String::new())
                .extend_pairs(pairs)
                .finish(),
        );
    }
    url
}

async fn request(key: &str, url: &str) -> Result<Value, String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(18))
        .user_agent("GameSync/1.0")
        .build()
        .map_err(|error| format!("Não foi possível preparar a conexão: {error}"))?;
    let response = client
        .get(url)
        .bearer_auth(key)
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|error| format!("Não foi possível acessar a SteamGridDB: {error}"))?;
    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|error| format!("Resposta inválida da SteamGridDB: {error}"))?;
    if !status.is_success() {
        return Err(match status.as_u16() {
            401 => "A chave da SteamGridDB foi recusada. Confira a chave nas configurações."
                .to_string(),
            404 => "A SteamGridDB não encontrou esse jogo.".to_string(),
            429 => "Limite de consultas da SteamGridDB atingido. Aguarde um pouco.".to_string(),
            _ => format!("SteamGridDB respondiu com HTTP {}.", status.as_u16()),
        });
    }
    let document: Value = serde_json::from_str(&body)
        .map_err(|error| format!("A resposta da SteamGridDB não é um JSON válido: {error}"))?;
    if document.get("success").and_then(Value::as_bool) != Some(true) {
        let message = document
            .get("error")
            .and_then(Value::as_str)
            .unwrap_or("erro desconhecido");
        return Err(format!("A SteamGridDB recusou a consulta: {message}"));
    }
    Ok(document.get("data").cloned().unwrap_or(Value::Null))
}

fn cache_path(app: &AppHandle, key: &str) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_cache_dir()
        .map_err(|error| format!("Pasta de cache indisponível: {error}"))?
        .join("steamgriddb");
    fs::create_dir_all(&dir).map_err(|error| format!("Não foi possível criar o cache: {error}"))?;
    let hash = hex::encode(Sha256::digest(key.as_bytes()));
    Ok(dir.join(format!("{}.json", &hash[..32])))
}

fn read_cache(app: &AppHandle, key: &str) -> Option<(i64, Value)> {
    let path = cache_path(app, key).ok()?;
    let contents = fs::read_to_string(path).ok()?;
    let cache: CacheDocument = serde_json::from_str(&contents).ok()?;
    Some((cache.fetched_at, cache.payload))
}

fn write_cache(app: &AppHandle, key: &str, payload: &Value) {
    let Some(path) = cache_path(app, key).ok() else {
        return;
    };
    let document = CacheDocument {
        fetched_at: chrono::Utc::now().timestamp(),
        payload: payload.clone(),
    };
    if let Ok(json) = serde_json::to_vec(&document) {
        let temporary = path.with_extension("json.tmp");
        if fs::write(&temporary, json).is_ok() {
            let _ = fs::rename(temporary, path);
        }
    }
}

async fn cached_request(app: &AppHandle, key: &str, url: &str) -> Result<Value, String> {
    let now = chrono::Utc::now().timestamp();
    let cached = read_cache(app, url);
    if let Some((fetched_at, payload)) = &cached {
        if now.saturating_sub(*fetched_at) < CACHE_TTL.as_secs() as i64 {
            return Ok(payload.clone());
        }
    }
    match request(key, url).await {
        Ok(payload) => {
            write_cache(app, url, &payload);
            Ok(payload)
        }
        Err(error) => {
            if let Some((_, payload)) = cached {
                log::warn!("SteamGridDB indisponível; usando cache: {error}");
                Ok(payload)
            } else {
                Err(error)
            }
        }
    }
}

fn key_or_error() -> Result<String, String> {
    security::steamgriddb_key()?.ok_or_else(|| {
        "Configure sua chave da SteamGridDB nas configurações para buscar capas.".to_string()
    })
}

pub fn status() -> Result<SteamGridDbStatus, String> {
    let key = security::steamgriddb_key()?;
    Ok(SteamGridDbStatus {
        configured: key.is_some(),
        hint: key.map(|_| "••••••••".to_string()),
    })
}

pub async fn validate_and_store_key(key: &str) -> Result<SteamGridDbStatus, String> {
    let key = key.trim();
    if key.len() < 16
        || key.len() > 256
        || !key.chars().all(|character| character.is_ascii_graphic())
    {
        return Err("Essa chave não parece uma chave válida da SteamGridDB.".to_string());
    }
    let url = api_url("search/autocomplete/portal", &[]);
    request(key, &url).await?;
    security::set_steamgriddb_key(key)?;
    log::info!("Chave da SteamGridDB validada e guardada no cofre do sistema.");
    status()
}

pub fn remove_key() -> Result<SteamGridDbStatus, String> {
    security::delete_steamgriddb_key()?;
    status()
}

fn string_value(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

fn u64_value(value: &Value, key: &str) -> u64 {
    value.get(key).and_then(Value::as_u64).unwrap_or_default()
}

fn bool_value(value: &Value, key: &str) -> bool {
    value.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn i64_value(value: &Value, key: &str) -> i64 {
    value.get(key).and_then(Value::as_i64).unwrap_or_default()
}

pub async fn search(app: &AppHandle, query: &str) -> Result<Vec<GameSearchResult>, String> {
    let query = query.trim();
    if query.len() < 2 {
        return Ok(Vec::new());
    }
    let key = key_or_error()?;
    let encoded: String = url::form_urlencoded::byte_serialize(query.as_bytes()).collect();
    let url = api_url(&format!("search/autocomplete/{encoded}"), &[]);
    let payload = cached_request(app, &key, &url).await?;
    let items = payload.as_array().cloned().unwrap_or_default();
    let mut results: Vec<GameSearchResult> = items
        .iter()
        .map(|item| GameSearchResult {
            id: u64_value(item, "id"),
            name: string_value(item, "name"),
            release_date: item.get("release_date").and_then(Value::as_i64),
            verified: bool_value(item, "verified"),
            types: item
                .get("types")
                .and_then(Value::as_array)
                .map(|types| {
                    types
                        .iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default(),
            steam_app_id: item
                .get("steam_appid")
                .and_then(Value::as_u64)
                .map(|value| value as u32),
        })
        .filter(|item| item.id > 0)
        .collect();
    results.sort_by(|left, right| {
        right
            .verified
            .cmp(&left.verified)
            .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
    });
    results.truncate(30);
    Ok(results)
}

fn asset_from(value: &Value) -> ArtworkAsset {
    ArtworkAsset {
        id: u64_value(value, "id"),
        url: string_value(value, "url"),
        thumb: string_value(value, "thumb"),
        width: u64_value(value, "width") as u32,
        height: u64_value(value, "height") as u32,
        style: string_value(value, "style"),
        mime: string_value(value, "mime"),
        author: string_value(value, "author"),
        score: i64_value(value, "score"),
        upvotes: i64_value(value, "upvotes"),
        downvotes: i64_value(value, "downvotes"),
        nsfw: bool_value(value, "nsfw"),
        humor: bool_value(value, "humor"),
        epilepsy: bool_value(value, "epilepsy"),
        language: string_value(value, "language"),
    }
}

fn dimensions(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(str::to_string)
        .collect()
}

async fn fetch_assets(
    app: &AppHandle,
    endpoint: &str,
    sgdb_game_id: u64,
    filters: &ArtworkFilters,
) -> Result<Vec<ArtworkAsset>, String> {
    let key = key_or_error()?;
    let mut query = vec![
        ("dimensions", filters.dimensions.join(",")),
        ("styles", filters.styles.join(",")),
        ("mimes", filters.mimes.join(",")),
        ("nsfw", filters.nsfw.to_string()),
        ("humor", filters.humor.to_string()),
        ("epilepsy", filters.epilepsy.to_string()),
    ];
    if endpoint == "grids" {
        query.push(("types", "static".to_string()));
    }
    let url = api_url(&format!("{endpoint}/game/{sgdb_game_id}"), &query);
    let payload = cached_request(app, &key, &url).await?;
    let mut assets: Vec<ArtworkAsset> = payload
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .map(asset_from)
        .filter(|asset| !asset.url.is_empty())
        .collect();
    assets.sort_by(|left, right| rank_asset(right).cmp(&rank_asset(left)));
    Ok(assets)
}

pub fn rank_asset(asset: &ArtworkAsset) -> i64 {
    let portrait = if asset.height > asset.width { 600 } else { 0 };
    let style = match asset.style.as_str() {
        "alternate" => 120,
        "no_logo" => 85,
        "material" => 60,
        "blur" => 20,
        _ => 0,
    };
    asset.upvotes * 3 - asset.downvotes * 2 + asset.score / 10 + portrait + style
}

pub async fn gallery(app: &AppHandle, sgdb_game_id: u64) -> Result<ArtworkGallery, String> {
    let key = key_or_error()?;
    let game_url = api_url(&format!("games/{sgdb_game_id}"), &[]);
    let game = cached_request(app, &key, &game_url).await?;
    let filters = config::load(app)?.metadata;
    let grid = fetch_assets(app, "grids", sgdb_game_id, &filters.grid).await?;
    let hero = fetch_assets(app, "heroes", sgdb_game_id, &filters.hero).await?;
    let logo = fetch_assets(app, "logos", sgdb_game_id, &filters.logo).await?;
    let icon = fetch_assets(app, "icons", sgdb_game_id, &filters.icon).await?;
    Ok(ArtworkGallery {
        sgdb_game_id,
        game_name: string_value(&game, "name"),
        steam_app_id: game
            .get("steam_appid")
            .and_then(Value::as_u64)
            .map(|value| value as u32),
        grid,
        hero,
        logo,
        icon,
    })
}

pub async fn gallery_filtered(
    app: &AppHandle,
    sgdb_game_id: u64,
    request: ArtworkQuery,
) -> Result<Vec<ArtworkAsset>, String> {
    let endpoint = match request.asset_type.as_str() {
        "grid" => "grids",
        "hero" => "heroes",
        "logo" => "logos",
        "icon" => "icons",
        _ => return Err("Tipo de arte inválido.".to_string()),
    };
    let defaults = match endpoint {
        "grids" => ArtworkFilters::grid(),
        "heroes" => ArtworkFilters::hero(),
        "logos" => ArtworkFilters::logo(),
        _ => ArtworkFilters::icon(),
    };
    let filters = ArtworkFilters {
        dimensions: request
            .dimensions
            .map(|items| {
                items
                    .into_iter()
                    .flat_map(|item| dimensions(&item))
                    .collect::<Vec<String>>()
            })
            .filter(|items| !items.is_empty())
            .unwrap_or(defaults.dimensions),
        styles: request
            .styles
            .filter(|items| !items.is_empty())
            .unwrap_or(defaults.styles),
        mimes: request
            .mimes
            .filter(|items| !items.is_empty())
            .unwrap_or(defaults.mimes),
        nsfw: request.nsfw.unwrap_or(defaults.nsfw),
        humor: request.humor.unwrap_or(defaults.humor),
        epilepsy: request.epilepsy.unwrap_or(defaults.epilepsy),
    };
    fetch_assets(app, endpoint, sgdb_game_id, &filters).await
}

fn sanitize_component(value: &str) -> String {
    value
        .chars()
        .filter(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
        .collect()
}

fn artwork_dir(app: &AppHandle, game_id: &str) -> Result<PathBuf, String> {
    let component = sanitize_component(game_id);
    if component.is_empty() {
        return Err("Identificador de jogo inválido.".to_string());
    }
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|error| format!("Pasta de dados indisponível: {error}"))?
        .join("artwork")
        .join(component);
    fs::create_dir_all(&dir)
        .map_err(|error| format!("Não foi possível criar a pasta de artes: {error}"))?;
    Ok(dir)
}

fn image_extension(mime: &str, url: &str) -> Result<&'static str, String> {
    match mime {
        "image/png" => Ok("png"),
        "image/jpeg" | "image/jpg" => Ok("jpg"),
        "image/webp" => Ok("webp"),
        _ => {
            let path = Url::parse(url)
                .map(|value| value.path().to_lowercase())
                .unwrap_or_default();
            if path.ends_with(".png") {
                Ok("png")
            } else if path.ends_with(".jpg") || path.ends_with(".jpeg") {
                Ok("jpg")
            } else if path.ends_with(".webp") {
                Ok("webp")
            } else {
                Err("Formato de imagem não suportado.".to_string())
            }
        }
    }
}

fn valid_image_magic(bytes: &[u8], extension: &str) -> bool {
    match extension {
        "png" => bytes.starts_with(&[0x89, b'P', b'N', b'G']),
        "jpg" => bytes.starts_with(&[0xFF, 0xD8]),
        "webp" => bytes.len() > 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP",
        _ => false,
    }
}

async fn download_image(url: &str) -> Result<(Vec<u8>, &'static str), String> {
    let parsed = Url::parse(url).map_err(|_| "URL de imagem inválida.".to_string())?;
    if parsed.scheme() != "https"
        || !parsed
            .host_str()
            .is_some_and(|host| host.ends_with("steamgriddb.com"))
    {
        return Err("A SteamGridDB retornou uma URL de imagem não confiável.".to_string());
    }
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .user_agent("GameSync/1.0")
        .build()
        .map_err(|error| format!("Não foi possível preparar o download: {error}"))?;
    let response = client
        .get(url)
        .send()
        .await
        .map_err(|error| format!("Falha ao baixar a imagem: {error}"))?;
    if !response.status().is_success() {
        return Err(format!(
            "A imagem respondeu com HTTP {}.",
            response.status().as_u16()
        ));
    }
    if response.content_length().unwrap_or(0) > MAX_IMAGE_BYTES {
        return Err("A imagem é maior que o limite de 25 MB.".to_string());
    }
    let mime = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_string();
    let extension = image_extension(&mime, url)?;
    let bytes = response
        .bytes()
        .await
        .map_err(|error| format!("Não foi possível ler a imagem: {error}"))?;
    if bytes.len() as u64 > MAX_IMAGE_BYTES {
        return Err("A imagem é maior que o limite de 25 MB.".to_string());
    }
    if !valid_image_magic(&bytes, extension) {
        return Err("O arquivo baixado não é uma imagem PNG, JPEG ou WebP válida.".to_string());
    }
    Ok((bytes.to_vec(), extension))
}

async fn store_asset(
    app: &AppHandle,
    game_id: &str,
    asset_type: &str,
    image_id: u64,
    url: &str,
) -> Result<String, String> {
    let kind = match asset_type {
        "grid" => "grid",
        "hero" => "hero",
        "logo" => "logo",
        "icon" => "icon",
        _ => return Err("Tipo de arte inválido.".to_string()),
    };
    let (bytes, extension) = download_image(url).await?;
    let dir = artwork_dir(app, game_id)?;
    let path = dir.join(format!("{kind}-{image_id}.{extension}"));
    let temporary = path.with_extension(format!("{extension}.tmp"));
    fs::write(&temporary, &bytes)
        .map_err(|error| format!("Não foi possível guardar a imagem: {error}"))?;
    fs::rename(&temporary, &path)
        .map_err(|error| format!("Não foi possível concluir a gravação da imagem: {error}"))?;
    Ok(path.display().to_string())
}

pub async fn apply_selected(
    app: &AppHandle,
    game_id: &str,
    sgdb_game_id: u64,
    selections: Vec<SelectedArtwork>,
) -> Result<AppliedArtwork, String> {
    if game_id.trim().is_empty() || selections.is_empty() {
        return Err("Escolha pelo menos uma arte para aplicar.".to_string());
    }
    let mut config = config::load(app)?;
    let mut artwork = config
        .metadata
        .custom_artwork
        .get(game_id)
        .cloned()
        .unwrap_or_default();
    artwork.sgdb_game_id = Some(sgdb_game_id);
    for selection in selections {
        let path = store_asset(
            app,
            game_id,
            &selection.asset_type,
            selection.image_id,
            &selection.url,
        )
        .await?;
        match selection.asset_type.as_str() {
            "grid" => artwork.grid = Some(path),
            "hero" => artwork.hero = Some(path),
            "logo" => artwork.logo = Some(path),
            "icon" => artwork.icon = Some(path),
            _ => {}
        }
        artwork
            .selected
            .insert(selection.asset_type, selection.image_id.to_string());
    }
    artwork.updated_at =
        Some(chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true));
    config
        .metadata
        .custom_artwork
        .insert(game_id.to_string(), artwork.clone());
    config::save(app, &config)?;
    log::info!("Artes personalizadas aplicadas ao jogo {game_id} (SteamGridDB {sgdb_game_id}).");
    Ok(AppliedArtwork {
        sgdb_game_id,
        artwork,
    })
}

pub async fn apply_best(
    app: &AppHandle,
    game_id: &str,
    sgdb_game_id: u64,
) -> Result<AppliedArtwork, String> {
    let gallery = gallery(app, sgdb_game_id).await?;
    let mut selections = Vec::new();
    for (kind, assets) in [
        ("grid", &gallery.grid),
        ("hero", &gallery.hero),
        ("logo", &gallery.logo),
        ("icon", &gallery.icon),
    ] {
        if let Some(asset) = assets.first() {
            selections.push(SelectedArtwork {
                asset_type: kind.to_string(),
                image_id: asset.id,
                url: asset.url.clone(),
            });
        }
    }
    if selections.is_empty() {
        return Err("A SteamGridDB não tem artes para este jogo.".to_string());
    }
    apply_selected(app, game_id, sgdb_game_id, selections).await
}

pub fn clear_artwork(app: &AppHandle, game_id: &str) -> Result<(), String> {
    let mut config = config::load(app)?;
    if let Some(artwork) = config.metadata.custom_artwork.remove(game_id) {
        if let Ok(dir) = artwork_dir(app, game_id) {
            let _ = fs::remove_dir_all(dir);
        }
        for path in [artwork.grid, artwork.hero, artwork.logo, artwork.icon]
            .into_iter()
            .flatten()
        {
            let _ = fs::remove_file(path);
        }
    }
    config::save(app, &config)?;
    Ok(())
}

pub fn apply_config(games: &mut [Game], config: &config::AppConfig) {
    for game in games {
        if let Some(artwork) = config.metadata.custom_artwork.get(&game.id) {
            game.sgdb_game_id = artwork.sgdb_game_id;
            game.local_cover = artwork.grid.clone();
            game.local_hero = artwork.hero.clone();
            game.local_logo = artwork.logo.clone();
            game.local_icon = artwork.icon.clone();
        }
    }
}

pub fn cache_size(app: &AppHandle) -> u64 {
    let Some(dir) = app
        .path()
        .app_cache_dir()
        .ok()
        .map(|dir| dir.join("steamgriddb"))
    else {
        return 0;
    };
    walkdir::WalkDir::new(dir)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
        .filter_map(|entry| entry.metadata().ok().map(|metadata| metadata.len()))
        .sum()
}

pub fn clear_cache(app: &AppHandle) -> Result<(), String> {
    if let Ok(dir) = app.path().app_cache_dir() {
        let path = dir.join("steamgriddb");
        if path.exists() {
            fs::remove_dir_all(&path)
                .map_err(|error| format!("Não foi possível limpar o cache: {error}"))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asset(id: u64, width: u32, height: u32, style: &str, upvotes: i64) -> ArtworkAsset {
        ArtworkAsset {
            id,
            url: String::new(),
            thumb: String::new(),
            width,
            height,
            style: style.to_string(),
            mime: "image/png".to_string(),
            author: String::new(),
            score: 0,
            upvotes,
            downvotes: 0,
            nsfw: false,
            humor: false,
            epilepsy: false,
            language: String::new(),
        }
    }

    #[test]
    fn best_artwork_prefers_portrait_alternate_and_votes() {
        let portrait = asset(1, 600, 900, "alternate", 5);
        let wide = asset(2, 1920, 1080, "alternate", 80);
        let generic = asset(3, 600, 900, "", 1);
        assert!(rank_asset(&portrait) > rank_asset(&generic));
        assert!(rank_asset(&portrait) > rank_asset(&wide));
    }

    #[test]
    fn rejects_paths_and_untrusted_image_hosts() {
        assert!(sanitize_component("../abc")
            .chars()
            .all(|item| item.is_ascii_alphanumeric()));
        let parsed = Url::parse("https://evil.example/cover.png").unwrap();
        assert!(!parsed.host_str().unwrap().ends_with("steamgriddb.com"));
    }
}
