use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use tauri::AppHandle;
use url::Url;

use crate::args;
use crate::config::{self, ArtworkFilters, GameArtwork};
use crate::games::Game;
use crate::i18n::{self, Msg};
use crate::security;

const API_BASE: &str = "https://www.steamgriddb.com/api/v2";
const STEAM_STORE_SEARCH: &str = "https://store.steampowered.com/api/storesearch/";
const STEAM_CDN: &str = "https://cdn.cloudflare.steamstatic.com/steam/apps";
const STEAM_ASSETS: &str = "https://shared.akamai.steamstatic.com/store_item_assets/steam/apps";
const GOG_CATALOG: &str = "https://catalog.gog.com/v1/catalog";
const WIKIPEDIA_API: &str = "https://en.wikipedia.org/w/api.php";
const YOUTUBE_SEARCH: &str = "https://www.youtube.com/results";
const BING_IMAGES: &str = "https://www.bing.com/images/search";
const BROWSER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
const YOUTUBE_IMAGE: &str = "https://i.ytimg.com/vi";
const USER_AGENT: &str = "GameSync/1.3.3 (+https://github.com/JonyGOi/GameSync)";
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
    /// Endereço original na web quando a imagem já está no cache local.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub source_url: Option<String>,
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

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AutoArtworkReport {
    pub game_id: String,
    pub source: String,
    pub match_name: String,
    pub steam_app_id: Option<u32>,
    pub sgdb_game_id: Option<u64>,
    pub applied: Vec<String>,
    pub artwork: GameArtwork,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtworkSourceMatch {
    pub source: String,
    pub external_id: String,
    pub name: String,
    pub subtitle: Option<String>,
    pub thumb: Option<String>,
    pub verified: bool,
}

#[derive(Debug, Clone)]
struct GogProduct {
    id: String,
    slug: String,
    title: String,
    cover_vertical: Option<String>,
    cover_horizontal: Option<String>,
    logo: Option<String>,
    background: Option<String>,
}

#[derive(Debug, Clone)]
struct WikipediaProduct {
    page_id: u64,
    title: String,
    image_url: String,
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
        .user_agent(USER_AGENT)
        .build()
        .map_err(|error| i18n::t_error(Msg::ArtworkConnectionPrepareFailed, &error))?;
    let response = client
        .get(url)
        .bearer_auth(key)
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|error| i18n::t_error(Msg::ArtworkSgdbAccessFailed, &error))?;
    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|error| i18n::t_error(Msg::ArtworkSgdbInvalidResponse, &error))?;
    if !status.is_success() {
        return Err(match status.as_u16() {
            401 => i18n::t(Msg::ArtworkSgdbKeyRejected, &[]),
            404 => i18n::t(Msg::ArtworkSgdbGameNotFound, &[]),
            429 => i18n::t(Msg::ArtworkSgdbRateLimited, &[]),
            _ => i18n::t_with(
                Msg::ArtworkSgdbHttpError,
                args!["status" => status.as_u16()],
            ),
        });
    }
    let document: Value = serde_json::from_str(&body)
        .map_err(|error| i18n::t_error(Msg::ArtworkSgdbInvalidJson, &error))?;
    if document.get("success").and_then(Value::as_bool) != Some(true) {
        let message = document
            .get("error")
            .and_then(Value::as_str)
            .unwrap_or("erro desconhecido");
        return Err(i18n::t_with(Msg::ArtworkSgdbKeyRejected, args!["message" => message]));
    }
    Ok(document.get("data").cloned().unwrap_or(Value::Null))
}

fn cache_path(app: &AppHandle, key: &str) -> Result<PathBuf, String> {
    let dir = crate::paths::cache_dir(app)?.join("steamgriddb");
    fs::create_dir_all(&dir).map_err(|error| i18n::t_error(Msg::ArtworkCacheCreateFailed, &error))?;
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
    security::steamgriddb_key()?.ok_or_else(|| i18n::t(Msg::ArtworkSgdbKeyMissing, &[]))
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
        return Err(i18n::t(Msg::ArtworkSgdbKeyInvalid, &[]));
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
        source_url: None,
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
        _ => return Err(i18n::t(Msg::ArtworkKindInvalid, &[])),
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

/// Nota mínima para uma fonte aparecer na lista de artes.
const MIN_SOURCE_SCORE: i32 = 300;

fn normalized_title(value: &str) -> String {
    value
        .to_lowercase()
        .split(|character: char| !character.is_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn compact_title(value: &str) -> String {
    value
        .chars()
        .filter(|character| character.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

fn title_tokens(value: &str) -> BTreeSet<String> {
    value
        .to_lowercase()
        .split(|character: char| !character.is_alphanumeric())
        .filter(|part| !part.is_empty())
        .map(str::to_string)
        .collect()
}

fn split_camel_case(value: &str) -> String {
    let mut output = String::with_capacity(value.len() + 8);
    let mut previous: Option<char> = None;
    for character in value.chars() {
        let boundary = previous.is_some_and(|last| {
            (character.is_uppercase() && last.is_lowercase())
                || (character.is_ascii_digit() && last.is_ascii_alphabetic())
                || (character.is_alphabetic() && last.is_ascii_digit())
        });
        if boundary {
            output.push(' ');
        }
        output.push(character);
        previous = Some(character);
    }
    output
}

fn executable_title(raw: &str) -> String {
    let file = raw
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or(raw)
        .trim()
        .trim_end_matches(".exe")
        .trim_end_matches(".x86_64")
        .trim_end_matches(".x86")
        .trim_end_matches(".appimage")
        .trim_end_matches(".run");
    let spaced = split_camel_case(&file.replace(['_', '-', '.'], " "));
    let ignored = [
        "launcher", "launch", "win64", "win32", "x64", "x86", "shipping", "client", "binaries",
        "binary", "bin", "app", "start", "play", "release", "retail", "steam", "epic", "gog",
        "rockstar", "ubisoft", "amazon", "engine", "ue4", "ue5", "unity", "crsdk", "final", "game",
        "games",
    ];
    let words: Vec<&str> = spaced
        .split_whitespace()
        .filter(|word| !ignored.contains(&word.to_lowercase().as_str()))
        .filter(|word| {
            let lower = word.to_lowercase();
            !(lower.len() > 1
                && lower.starts_with('v')
                && lower[1..]
                    .chars()
                    .all(|character| character.is_ascii_digit() || character == '.'))
        })
        .collect();
    if words.is_empty() {
        let cleaned = file.replace(['_', '-', '.'], " ");
        cleaned
            .split_whitespace()
            .map(|word| {
                let mut characters = word.chars();
                match characters.next() {
                    Some(first) => format!("{}{}", first.to_uppercase(), characters.as_str()),
                    None => String::new(),
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    } else {
        words.join(" ")
    }
}

fn known_alias(compact: &str) -> Option<&'static str> {
    match compact {
        "gta5" | "gtav" | "grandtheftauto5" | "grandtheftautov" => Some("Grand Theft Auto V"),
        "gta4" | "gtaiv" | "grandtheftauto4" => Some("Grand Theft Auto IV"),
        "rdr2" | "reddeadredemption2" => Some("Red Dead Redemption 2"),
        "bg3" | "baldursgate3" => Some("Baldur's Gate 3"),
        "cp2077" | "cyberpunk2077" => Some("Cyberpunk 2077"),
        "efootball" => Some("eFootball"),
        "fc24" => Some("EA SPORTS FC 24"),
        "fc25" => Some("EA SPORTS FC 25"),
        "re4" | "residentevil4" => Some("Resident Evil 4"),
        "re2" | "residentevil2" => Some("Resident Evil 2"),
        "re3" | "residentevil3" => Some("Resident Evil 3"),
        "tlou" | "tlou1" | "thelastofus" => Some("The Last of Us Part I"),
        "gow" | "godofwar" => Some("God of War"),
        "mk1" | "mortalkombat1" => Some("Mortal Kombat 1"),
        "acvalhalla" | "assassinscreedvalhalla" => Some("Assassin's Creed Valhalla"),
        "acodyssey" | "assassinscreedodyssey" => Some("Assassin's Creed Odyssey"),
        "acorigins" | "assassinscreedorigins" => Some("Assassin's Creed Origins"),
        "acmirage" | "assassinscreedmirage" => Some("Assassin's Creed Mirage"),
        "farcry5" => Some("Far Cry 5"),
        "farcry6" => Some("Far Cry 6"),
        "watchdogs2" => Some("Watch Dogs 2"),
        "watchdogslegion" => Some("Watch Dogs: Legion"),
        "nfsheat" => Some("Need for Speed Heat"),
        "nfspayback" => Some("Need for Speed Payback"),
        "horizonzerodawn" => Some("Horizon Zero Dawn"),
        "horizonforbiddenwest" => Some("Horizon Forbidden West"),
        "spiderman" | "marvelsspiderman" => Some("Marvel's Spider-Man Remastered"),
        "spiderman2" | "marvelsspiderman2" => Some("Marvel's Spider-Man 2"),
        "them" => Some("The Elder Scrolls Online"),
        "eso" => Some("The Elder Scrolls Online"),
        "forzahorizon5" => Some("Forza Horizon 5"),
        "forzahorizon4" => Some("Forza Horizon 4"),
        "haloinfinite" => Some("Halo Infinite"),
        "destiny2" => Some("Destiny 2"),
        "warframe" => Some("Warframe"),
        "roblox" => Some("Roblox"),
        "minecraft" => Some("Minecraft"),
        "terraria" => Some("Terraria"),
        "stardewvalley" => Some("Stardew Valley"),
        "hollowknight" => Some("Hollow Knight"),
        "celeste" => Some("Celeste"),
        "hades" => Some("Hades"),
        "hades2" => Some("Hades II"),
        "balatro" => Some("Balatro"),
        "palworld" => Some("Palworld"),
        "helldivers2" => Some("HELLDIVERS 2"),
        "silenthill2" => Some("SILENT HILL 2"),
        "alanwake2" => Some("Alan Wake 2"),
        "liesofp" => Some("Lies of P"),
        "starfield" => Some("Starfield"),
        "diablo4" => Some("Diablo IV"),
        "overwatch2" => Some("Overwatch 2"),
        "apexlegends" => Some("Apex Legends"),
        "rainbowsixsiege" => Some("Rainbow Six Siege"),
        "r6siege" => Some("Rainbow Six Siege"),
        "deadbydaylight" => Some("Dead by Daylight"),
        "dbd" => Some("Dead by Daylight"),
        "leagueoflegends" => Some("League of Legends"),
        "valorant" => Some("VALORANT"),
        "cs2" => Some("Counter-Strike 2"),
        "csgo" => Some("Counter-Strike 2"),
        "pubg" => Some("PUBG: BATTLEGROUNDS"),
        "fortnite" => Some("Fortnite"),
        "genshinimpact" => Some("Genshin Impact"),
        "honkaistarrail" => Some("Honkai: Star Rail"),
        "wutheringwaves" => Some("Wuthering Waves"),
        _ => None,
    }
}

fn add_query(terms: &mut Vec<String>, value: &str) {
    let cleaned = value
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim()
        .trim_matches(['-', '_', '.', ' '])
        .to_string();
    if cleaned.len() >= 2
        && cleaned.len() <= 90
        && !terms
            .iter()
            .any(|existing| existing.eq_ignore_ascii_case(&cleaned))
    {
        terms.push(cleaned);
    }
}

fn query_terms(game: &Game) -> Vec<String> {
    let mut terms = Vec::new();
    add_query(&mut terms, &game.name);
    if let Some(executable) = game.executable.as_deref() {
        add_query(&mut terms, &executable_title(executable));
    }
    let folder = std::path::Path::new(&game.install_path)
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_default();
    add_query(&mut terms, &executable_title(&folder));

    let seeds = terms.clone();
    for seed in seeds {
        if let Some(alias) = known_alias(&compact_title(&seed)) {
            add_query(&mut terms, alias);
        }
    }
    if let Some(executable) = game.executable.as_deref() {
        if let Some(alias) = known_alias(&compact_title(&executable_title(executable))) {
            add_query(&mut terms, alias);
        }
    }
    add_query(&mut terms, &game.name);
    terms.truncate(6);
    terms
}

fn bigram_dice(left: &str, right: &str) -> f64 {
    let left: Vec<char> = left.chars().collect();
    let right: Vec<char> = right.chars().collect();
    if left.len() < 2 || right.len() < 2 {
        return if left == right { 1.0 } else { 0.0 };
    }
    let mut left_pairs = BTreeSet::new();
    for pair in left.windows(2) {
        left_pairs.insert((pair[0], pair[1]));
    }
    let mut right_pairs = BTreeSet::new();
    for pair in right.windows(2) {
        right_pairs.insert((pair[0], pair[1]));
    }
    let overlap = left_pairs.intersection(&right_pairs).count();
    (2.0 * overlap as f64) / (left_pairs.len() + right_pairs.len()) as f64
}

fn score_title(query: &str, candidate: &str, verified: bool, same_app: bool) -> i32 {
    let query_normalized = normalized_title(query);
    let candidate_normalized = normalized_title(candidate);
    let query_compact = compact_title(query);
    let candidate_compact = compact_title(candidate);
    let alias_matches = known_alias(&query_compact).is_some_and(|alias| {
        normalized_title(alias) == candidate_normalized || compact_title(alias) == candidate_compact
    }) || known_alias(&candidate_compact).is_some_and(|alias| {
        normalized_title(alias) == query_normalized || compact_title(alias) == query_compact
    });
    let mut score = if query_normalized == candidate_normalized {
        1000
    } else if query_compact == candidate_compact {
        960
    } else if alias_matches {
        990
    } else if candidate_normalized.contains(&query_normalized)
        || query_normalized.contains(&candidate_normalized)
    {
        840
    } else {
        0
    };
    let query_tokens = title_tokens(query);
    let candidate_tokens = title_tokens(candidate);
    if !query_tokens.is_empty() && !candidate_tokens.is_empty() {
        let overlap = query_tokens.intersection(&candidate_tokens).count() as f64;
        let coverage = overlap / query_tokens.len() as f64;
        let precision = overlap / candidate_tokens.len() as f64;
        let token_score = (coverage * 720.0 + precision * 180.0) as i32;
        let dice = (bigram_dice(&query_compact, &candidate_compact) * 240.0) as i32;
        score = score.max(token_score).max(dice);
        if query_tokens.is_subset(&candidate_tokens) && candidate_tokens.len() > query_tokens.len()
        {
            score -= 35;
        }
    }
    if verified {
        score += 25;
    }
    if same_app {
        score += 220;
    }
    score.max(0)
}

#[derive(Debug, Clone)]
struct MatchCandidate {
    name: String,
    source: &'static str,
    sgdb_id: Option<u64>,
    steam_app_id: Option<u32>,
    gog_id: Option<String>,
    wiki_page_id: Option<u64>,
    video_id: Option<String>,
    score: i32,
}

fn looks_like_extra(name: &str) -> bool {
    let lower = name.to_lowercase();
    [
        "soundtrack",
        "demo",
        "artbook",
        "art book",
        "season pass",
        "dlc",
    ]
    .iter()
    .any(|word| {
        lower.ends_with(&format!(" {word}"))
            || lower.ends_with(&format!(": {word}"))
            || lower.contains(&format!("({word}"))
            || lower.contains(&format!(" - {word}"))
    })
}

async fn steam_store_search(term: &str) -> Result<Vec<(u32, String)>, String> {
    let encoded: String = url::form_urlencoded::byte_serialize(term.as_bytes()).collect();
    let url = format!("{STEAM_STORE_SEARCH}?term={encoded}&l=portuguese&cc=BR");
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .user_agent(USER_AGENT)
        .build()
        .map_err(|error| i18n::t_error(Msg::ArtworkSteamStorePrepareFailed, &error))?;
    let response = client
        .get(url)
        .send()
        .await
        .map_err(|error| i18n::t_error(Msg::ArtworkSteamStoreSearchFailed, &error))?;
    if !response.status().is_success() {
        return Err(i18n::t_with(
            Msg::ArtworkSteamStoreHttpError,
            args!["status" => response.status().as_u16()],
        ));
    }
    let body = response
        .text()
        .await
        .map_err(|error| i18n::t_error(Msg::ArtworkSteamStoreInvalidResponse, &error))?;
    let document: Value = serde_json::from_str(&body)
        .map_err(|error| i18n::t_error(Msg::ArtworkSteamStoreInvalidJson, &error))?;
    Ok(document
        .get("items")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let id = item.get("id").and_then(Value::as_u64)? as u32;
                    let name = item.get("name").and_then(Value::as_str)?.to_string();
                    if id == 0 || looks_like_extra(&name) {
                        return None;
                    }
                    Some((id, name))
                })
                .collect()
        })
        .unwrap_or_default())
}

fn encoded_query(term: &str) -> String {
    url::form_urlencoded::byte_serialize(term.as_bytes()).collect()
}

async fn json_request(url: &str, context: &str) -> Result<Value, String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(18))
        .user_agent(USER_AGENT)
        .build()
        .map_err(|error| {
        i18n::t_with(Msg::ArtworkRemotePrepareFailed, args![
            "context" => context,
            "error" => error,
        ])
    })?;
    let response = client
        .get(url)
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|error| {
        i18n::t_with(Msg::ArtworkRemoteRequestFailed, args!["context" => context, "error" => error])
    })?;
    if !response.status().is_success() {
        return Err(i18n::t_with(
            Msg::ArtworkRemoteHttpError,
            args!["context" => context, "status" => response.status().as_u16()],
        ));
    }
    response
        .json::<Value>()
        .await
        .map_err(|error| {
        i18n::t_with(Msg::ArtworkRemoteInvalidResponse, args!["context" => context, "error" => error])
    })
}

fn normalized_source_url(value: &str) -> String {
    if value.starts_with("//") {
        format!("https:{value}")
    } else {
        value.to_string()
    }
}

fn gog_queries(term: &str) -> Vec<String> {
    let mut queries = vec![term.trim().to_string()];
    let ignored = ["the", "of", "and", "a", "an", "de", "do", "da"];
    if let Some(token) = term
        .split(|character: char| !character.is_alphanumeric())
        .filter(|token| token.len() >= 4 && !ignored.contains(&token.to_lowercase().as_str()))
        .max_by_key(|token| token.len())
    {
        if !token.eq_ignore_ascii_case(term.trim()) {
            queries.push(token.to_string());
        }
    }
    queries
}

async fn gog_fetch(query: &str) -> Result<Vec<GogProduct>, String> {
    let encoded = encoded_query(query).replace('+', "%20");
    let url = format!("{GOG_CATALOG}?query={encoded}&limit=10&countryCode=US&locale=en-US");
    let document = json_request(&url, "a loja da GOG").await?;
    let mut products = Vec::new();
    for item in document
        .get("products")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if !matches!(
            item.get("productType").and_then(Value::as_str),
            Some("game") | Some("pack")
        ) {
            continue;
        }
        let title = item
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if title.trim().is_empty() || looks_like_extra(title) {
            continue;
        }
        let id = item.get("id").and_then(|value| {
            value
                .as_str()
                .map(str::to_string)
                .or_else(|| value.as_u64().map(|id| id.to_string()))
        });
        let slug = item.get("slug").and_then(Value::as_str);
        let cover_vertical = item.get("coverVertical").and_then(Value::as_str);
        let (Some(id), Some(slug), Some(cover_vertical)) = (id, slug, cover_vertical) else {
            continue;
        };
        products.push(GogProduct {
            id,
            slug: slug.to_string(),
            title: title.to_string(),
            cover_vertical: Some(normalized_source_url(cover_vertical)),
            cover_horizontal: item
                .get("coverHorizontal")
                .and_then(Value::as_str)
                .map(normalized_source_url),
            logo: item
                .get("logo")
                .and_then(Value::as_str)
                .map(normalized_source_url),
            background: item
                .get("galaxyBackgroundImage")
                .and_then(Value::as_str)
                .map(normalized_source_url),
        });
    }
    Ok(products)
}

fn gog_title_matches(term: &str, title: &str) -> bool {
    if score_title(term, title, false, false) < 470 {
        return false;
    }
    if term.split_whitespace().count() > 1 {
        return true;
    }
    let query_tokens = title_tokens(term);
    title_tokens(title).difference(&query_tokens).all(|token| {
        [
            "edition",
            "remastered",
            "definitive",
            "deluxe",
            "ultimate",
            "complete",
            "goty",
            "game",
            "of",
            "the",
            "year",
            "director",
            "cut",
            "enhanced",
            "gold",
            "classic",
        ]
        .contains(&token.as_str())
    })
}

async fn gog_store_search(term: &str) -> Result<Vec<GogProduct>, String> {
    let mut seen = BTreeSet::new();
    for query in gog_queries(term) {
        let Ok(products) = gog_fetch(&query).await else {
            continue;
        };
        let relevant: Vec<GogProduct> = products
            .into_iter()
            .filter(|product| gog_title_matches(term, &product.title))
            .collect();
        if relevant.is_empty() {
            continue;
        }
        return Ok(relevant
            .into_iter()
            .filter(|product| seen.insert(product.id.clone()))
            .collect());
    }
    Ok(Vec::new())
}

async fn gog_lookup(id: &str, slug: &str) -> Result<GogProduct, String> {
    let term = slug.replace(['-', '_'], " ");
    for product in gog_store_search(&term).await.unwrap_or_default() {
        if product.id == id {
            return Ok(product);
        }
    }
    Err(i18n::t(Msg::ArtworkGogProductUnavailable, &[]))
}

async fn wikipedia_search(term: &str) -> Result<Vec<WikipediaProduct>, String> {
    let search = format!("{term} video game");
    let url = format!(
        "{WIKIPEDIA_API}?action=query&generator=search&gsrsearch={}&gsrlimit=4&prop=pageimages%7Cinfo&piprop=original&pilicense=any&inprop=url&format=json&origin=*",
        encoded_query(&search)
    );
    let document = json_request(&url, "a Wikipedia").await?;
    let mut products = Vec::new();
    for page in document
        .get("query")
        .and_then(|query| query.get("pages"))
        .and_then(Value::as_object)
        .into_iter()
        .flat_map(|pages| pages.values())
    {
        let page_id = page.get("pageid").and_then(Value::as_u64).unwrap_or(0);
        let title = page
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let original = page.get("original");
        let image_url = original
            .and_then(|value| value.get("source"))
            .and_then(Value::as_str);
        let width = original
            .and_then(|value| value.get("width"))
            .and_then(Value::as_u64)
            .unwrap_or(0) as u32;
        let height = original
            .and_then(|value| value.get("height"))
            .and_then(Value::as_u64)
            .unwrap_or(0) as u32;
        // Capas oficiais de jogos antigos costumam ter menos de 280px de largura.
        let (Some(image_url), true) = (image_url, page_id > 0 && height > width && width >= 200)
        else {
            continue;
        };
        let lower = image_url.to_lowercase();
        if lower.ends_with(".svg") || lower.ends_with(".gif") {
            continue;
        }
        products.push(WikipediaProduct {
            page_id,
            title: title.replace(" (video game)", ""),
            image_url: normalized_source_url(image_url),
        });
    }
    Ok(products)
}

fn empty_gallery(name: &str, steam_app_id: Option<u32>) -> ArtworkGallery {
    ArtworkGallery {
        sgdb_game_id: 0,
        game_name: name.to_string(),
        steam_app_id,
        grid: Vec::new(),
        hero: Vec::new(),
        logo: Vec::new(),
        icon: Vec::new(),
    }
}

fn url_asset_id(url: &str) -> u64 {
    let digest = Sha256::digest(url.as_bytes());
    u64::from_be_bytes(digest[..8].try_into().unwrap_or([0; 8]))
}

fn external_asset(url: &str, kind: &str, width: u32, height: u32) -> ArtworkAsset {
    ArtworkAsset {
        id: url_asset_id(url),
        url: url.to_string(),
        thumb: url.to_string(),
        width,
        height,
        style: match kind {
            "grid" => "official",
            "hero" => "official",
            "logo" => "official",
            _ => "official",
        }
        .to_string(),
        mime: if url.to_lowercase().ends_with(".png") {
            "image/png".to_string()
        } else {
            "image/jpeg".to_string()
        },
        author: String::new(),
        score: 100,
        upvotes: 100,
        downvotes: 0,
        nsfw: false,
        humor: false,
        epilepsy: false,
        language: String::new(),
        source_url: None,
    }
}

fn gog_gallery(product: &GogProduct) -> ArtworkGallery {
    let mut gallery = empty_gallery(&product.title, None);
    if let Some(url) = product.cover_vertical.as_deref() {
        gallery.grid.push(external_asset(url, "grid", 600, 900));
    }
    if let Some(url) = product.cover_horizontal.as_deref() {
        gallery.hero.push(external_asset(url, "hero", 1920, 620));
    }
    if let Some(url) = product.background.as_deref() {
        let asset = external_asset(url, "hero", 1920, 620);
        if gallery.hero.first().map(|hero| hero.url.as_str()) != Some(url) {
            gallery.hero.push(asset);
        }
    }
    if let Some(url) = product.logo.as_deref() {
        gallery.logo.push(external_asset(url, "logo", 512, 512));
    }
    gallery
}

async fn wikipedia_gallery(page_id: u64) -> Result<ArtworkGallery, String> {
    let url = format!(
        "{WIKIPEDIA_API}?action=query&pageids={page_id}&prop=pageimages%7Cinfo&piprop=original&pilicense=any&inprop=url&format=json&origin=*"
    );
    let document = json_request(&url, "a Wikipedia").await?;
    let page = document
        .get("query")
        .and_then(|query| query.get("pages"))
        .and_then(Value::as_object)
        .and_then(|pages| pages.values().next())
        .ok_or_else(|| i18n::t(Msg::ArtworkWikipediaPageNotFound, &[]))?;
    let title = page.get("title").and_then(Value::as_str).unwrap_or("Jogo");
    let original = page.get("original");
    let image_url = original
        .and_then(|value| value.get("source"))
        .and_then(Value::as_str);
    let width = original
        .and_then(|value| value.get("width"))
        .and_then(Value::as_u64)
        .unwrap_or(0) as u32;
    let height = original
        .and_then(|value| value.get("height"))
        .and_then(Value::as_u64)
        .unwrap_or(0) as u32;
    let Some(image_url) = image_url else {
        return Err(i18n::t(Msg::ArtworkWikipediaNoCover, &[]));
    };
    let mut gallery = empty_gallery(title, None);
    gallery.grid.push(external_asset(
        &normalized_source_url(image_url),
        "grid",
        width.max(600),
        height.max(900),
    ));
    Ok(gallery)
}

async fn steamgriddb_game_for_app(
    app: &AppHandle,
    key: &str,
    steam_app_id: u32,
) -> Option<(u64, String)> {
    let url = api_url(&format!("games/steam/{steam_app_id}"), &[]);
    let payload = cached_request(app, key, &url).await.ok()?;
    let id = u64_value(&payload, "id");
    if id == 0 {
        return None;
    }
    Some((id, string_value(&payload, "name")))
}

pub async fn search_sources(
    app: &AppHandle,
    query: &str,
) -> Result<Vec<ArtworkSourceMatch>, String> {
    let term = query.trim();
    if term.len() < 2 {
        return Err(i18n::t(Msg::ArtworkSearchQueryTooShort, &[]));
    }
    let mut scored: Vec<(i32, ArtworkSourceMatch)> = Vec::new();
    let mut seen = BTreeSet::new();
    let mut push = |score: i32, item: ArtworkSourceMatch| {
        // Semelhança fraca (ex.: "Fall Guys" x "Family Guy") só polui a lista.
        if score < MIN_SOURCE_SCORE {
            return;
        }
        let key = format!("{}:{}", item.source, normalized_title(&item.name));
        if seen.insert(key) {
            scored.push((score, item));
        }
    };

    if let Ok(results) = search(app, term).await {
        for result in results.into_iter().take(8) {
            push(
                score_title(term, &result.name, result.verified, false) + 40,
                ArtworkSourceMatch {
                    source: "SteamGridDB".to_string(),
                    external_id: result.id.to_string(),
                    name: result.name,
                    subtitle: Some("SteamGridDB".to_string()),
                    thumb: None,
                    verified: result.verified,
                },
            );
        }
    }

    if let Ok(results) = steam_store_search(term).await {
        for (app_id, name) in results.into_iter().take(8) {
            push(
                score_title(term, &name, false, false) + 20,
                ArtworkSourceMatch {
                    source: "Steam".to_string(),
                    external_id: app_id.to_string(),
                    name,
                    subtitle: Some(format!("Steam · App {app_id}")),
                    thumb: Some(format!("{STEAM_CDN}/{app_id}/header.jpg")),
                    verified: true,
                },
            );
        }
    }

    if let Ok(results) = gog_store_search(term).await {
        for product in results.into_iter().take(8) {
            push(
                score_title(term, &product.title, false, false) + 10,
                ArtworkSourceMatch {
                    source: "GOG".to_string(),
                    external_id: format!("{}|{}", product.id, product.slug),
                    name: product.title,
                    subtitle: Some("GOG".to_string()),
                    thumb: product.cover_vertical,
                    verified: false,
                },
            );
        }
    }

    if let Ok(results) = wikipedia_search(term).await {
        for product in results.into_iter().take(4) {
            push(
                score_title(term, &product.title, false, false),
                ArtworkSourceMatch {
                    source: "Wikipedia".to_string(),
                    external_id: product.page_id.to_string(),
                    name: product.title,
                    subtitle: Some("Wikipedia".to_string()),
                    thumb: Some(product.image_url),
                    verified: false,
                },
            );
        }
    }

    // Sites especializados (via Bing). Quando a busca padrão acha a capa
    // certa fica em segundo plano (nota baixa), mas continua disponível: jogos
    // da Steam às vezes têm capa fraca ou sem versão na horizontal, e a
    // escolha manual precisa poder buscar na web.
    let has_strong = scored.iter().any(|(score, _)| *score >= 840);
    scored.push((
        if has_strong { 780 } else { 850 },
        ArtworkSourceMatch {
            source: "Imagens".to_string(),
            external_id: format!("{term} cover art"),
            name: format!("{term} (capas da web)"),
            subtitle: Some("Sites de capas · via Bing Imagens".to_string()),
            thumb: None,
            verified: false,
        },
    ));

    scored.sort_by(|left, right| {
        right
            .0
            .cmp(&left.0)
            .then_with(|| left.1.name.cmp(&right.1.name))
    });
    Ok(scored.into_iter().take(20).map(|(_, item)| item).collect())
}

// ---------- Bing Imagens (capas de sites especializados) ----------

/// Uma imagem encontrada no Bing Imagens, já com as dimensões reais do arquivo.
#[derive(Debug, Clone)]
struct WebImage {
    url: String,
    width: u32,
    height: u32,
}

/// Extrai as URLs originais (`murl`) da página de resultados do Bing.
fn bing_image_urls(html: &str) -> Vec<String> {
    let mut urls: Vec<String> = Vec::new();
    for (marker, stop) in [
        ("murl&quot;:&quot;", "&quot;"),
        ("\"murl\":\"", "\""),
    ] {
        let mut cursor = 0;
        while let Some(found) = html[cursor..].find(marker) {
            let start = cursor + found + marker.len();
            let rest = &html[start..];
            let Some(end) = rest.find(stop) else {
                break;
            };
            cursor = start;
            if end == 0 || end > 600 {
                continue;
            }
            let url = rest[..end].replace("\\/", "/").replace("&amp;", "&");
            let lower = url.to_lowercase();
            if !lower.starts_with("https://") {
                continue;
            }
            if !(lower.contains(".jpg")
                || lower.contains(".jpeg")
                || lower.contains(".png")
                || lower.contains(".webp"))
            {
                continue;
            }
            if lower.contains("bing.net")
                || lower.contains("bing.com")
                || lower.contains("gstatic.com")
            {
                continue;
            }
            if !urls.iter().any(|existing| existing == &url) {
                urls.push(url);
            }
        }
    }
    urls
}

async fn bing_image_search(term: &str, limit: usize) -> Result<Vec<String>, String> {
    let url = format!(
        "{BING_IMAGES}?q={}&form=HDRSC2&first=1&qft=+filterui:imagesize-large",
        encoded_query(term)
    );
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(18))
        .user_agent(BROWSER_AGENT)
        .build()
        .map_err(|error| i18n::t_error(Msg::ArtworkImagesPrepareFailed, &error))?;
    let response = client
        .get(&url)
        .send()
        .await
        .map_err(|error| i18n::t_error(Msg::ArtworkImagesSearchFailed, &error))?;
    if !response.status().is_success() {
        return Err(i18n::t_with(
            Msg::ArtworkImagesHttpError,
            args!["status" => response.status().as_u16()],
        ));
    }
    let html = response
        .text()
        .await
        .map_err(|error| i18n::t_error(Msg::ArtworkImagesReadFailed, &error))?;
    let mut urls = bing_image_urls(&html);
    urls.truncate(limit);
    Ok(urls)
}

/// Descobre largura e altura lendo apenas o cabeçalho PNG/JPEG/WebP, sem
/// baixar a imagem inteira.
async fn probe_image_size(url: &str) -> Option<(u32, u32)> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(12))
        .user_agent(BROWSER_AGENT)
        .build()
        .ok()?;
    let mut response = client.get(url).send().await.ok()?;
    if !response.status().is_success() {
        return None;
    }
    if response.content_length().unwrap_or(0) > MAX_IMAGE_BYTES {
        return None;
    }
    let mut bytes = Vec::with_capacity(64 * 1024);
    while bytes.len() < 96 * 1024 {
        if image_size_from_bytes(&bytes).is_some() {
            break;
        }
        match response.chunk().await {
            Ok(Some(chunk)) => {
                bytes.extend_from_slice(&chunk);
                if bytes.len() as u64 > MAX_IMAGE_BYTES {
                    return None;
                }
            }
            Ok(None) => break,
            Err(_) => break,
        }
    }
    image_size_from_bytes(&bytes)
}

/// Lê as dimensões de um cabeçalho PNG, JPEG ou WebP.
fn image_size_from_bytes(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() > 24 && bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        let width = u32::from_be_bytes(bytes[16..20].try_into().ok()?);
        let height = u32::from_be_bytes(bytes[20..24].try_into().ok()?);
        return Some((width, height));
    }
    if bytes.len() > 30 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        if &bytes[12..16] == b"VP8X" {
            let width = 1 + u32::from_le_bytes([bytes[24], bytes[25], bytes[26], 0]);
            let height = 1 + u32::from_le_bytes([bytes[27], bytes[28], bytes[29], 0]);
            return Some((width, height));
        }
        if &bytes[12..16] == b"VP8 " {
            let width = (u16::from_le_bytes([bytes[26], bytes[27]]) & 0x3fff) as u32;
            let height = (u16::from_le_bytes([bytes[28], bytes[29]]) & 0x3fff) as u32;
            return Some((width, height));
        }
    }
    if bytes.starts_with(&[0xFF, 0xD8]) {
        let mut index = 2;
        // Precisa de 9 bytes a partir de `index` para ler o bloco SOF.
        while index + 9 <= bytes.len() {
            if bytes[index] != 0xFF {
                index += 1;
                continue;
            }
            let marker = bytes[index + 1];
            // SOF0..SOF15, exceto DHT (C4), JPG (C8) e DAC (CC).
            if (0xC0..=0xCF).contains(&marker) && marker != 0xC4 && marker != 0xC8 && marker != 0xCC
            {
                let height = u16::from_be_bytes([bytes[index + 5], bytes[index + 6]]) as u32;
                let width = u16::from_be_bytes([bytes[index + 7], bytes[index + 8]]) as u32;
                return Some((width, height));
            }
            let length = u16::from_be_bytes([bytes[index + 2], bytes[index + 3]]) as usize;
            if length < 2 {
                return None;
            }
            index += 2 + length;
        }
    }
    None
}

/// Proporção e tamanho mínimo aceitos por tipo de arte.
fn web_image_allowed(kind: &str, width: u32, height: u32) -> bool {
    if width < 200 || height < 200 {
        return false;
    }
    let ratio = width as f32 / height as f32;
    match kind {
        // Capa vertical: de 2:3 (0,67) a 4:5 (0,8), com folga.
        "grid" => (0.60..=0.86).contains(&ratio) && width >= 400,
        // Banner horizontal: de 16:9 a 21:9.
        "hero" => (1.60..=2.30).contains(&ratio) && width >= 1280,
        // Logo costuma vir com transparência e quase quadrado.
        "logo" => (0.70..=1.40).contains(&ratio) && width >= 256,
        "icon" => (0.80..=1.25).contains(&ratio),
        _ => false,
    }
}

/// Busca imagens e mantém só as que têm a proporção certa, para a arte não
/// sair cortada na hora de aplicar.
async fn web_image_candidates(term: &str) -> Vec<WebImage> {
    let Ok(urls) = bing_image_search(term, 20).await else {
        return Vec::new();
    };
    let targets: Vec<String> = urls.into_iter().take(16).collect();
    let mut probes = Vec::with_capacity(targets.len());
    for url in targets {
        probes.push(async move {
            let size = probe_image_size(&url).await;
            (url, size)
        });
    }
    let mut found = Vec::new();
    for (url, size) in join_all(probes).await {
        let Some((width, height)) = size else {
            continue;
        };
        found.push(WebImage {
            url,
            width,
            height,
        });
    }
    found
}

/// Roda as tarefas ao mesmo tempo, mantendo a ordem original. Em série, 16
/// imagens levavam vários segundos para aparecer.
async fn join_all<F>(futures: Vec<F>) -> Vec<F::Output>
where
    F: std::future::Future,
{
    use std::pin::Pin;
    use std::task::{Context, Poll};

    const PARALLEL_JOBS: usize = 8;

    // Anda todas as tarefas juntas: cada `poll` avança as que estão prontas
    // e guarda as que ainda esperam, sem bloquear as outras.
    let mut running: Vec<(usize, Pin<Box<F>>)> = futures
        .into_iter()
        .enumerate()
        .map(|(index, future)| (index, Box::pin(future)))
        .collect();
    let total = running.len();
    let mut slots: Vec<Option<F::Output>> = (0..total).map(|_| None).collect();
    std::future::poll_fn(move |cx: &mut Context<'_>| {
        let mut pending = Vec::with_capacity(running.len());
        let mut queued = 0usize;
        for (index, mut future) in running.drain(..) {
            if let Some(output) = slots[index].as_ref() {
                let _ = output;
                continue;
            }
            if queued >= PARALLEL_JOBS {
                pending.push((index, future));
                continue;
            }
            match future.as_mut().poll(cx) {
                Poll::Ready(output) => slots[index] = Some(output),
                Poll::Pending => {
                    queued += 1;
                    pending.push((index, future));
                }
            }
        }
        running = pending;
        if running.is_empty() {
            Poll::Ready(slots.drain(..).flatten().collect())
        } else {
            Poll::Pending
        }
    })
    .await
}

const YOUTUBE_ID_KEY: &str = "\"videoId\":\"";

fn youtube_video_ids(html: &str, limit: usize) -> Vec<String> {
    let mut ids = Vec::new();
    let mut cursor = 0;
    while ids.len() < limit {
        let Some(marker) = html[cursor..].find("videoRenderer") else {
            break;
        };
        let rest = &html[cursor + marker..];
        let Some(key) = rest.find(YOUTUBE_ID_KEY) else {
            break;
        };
        let start = key + YOUTUBE_ID_KEY.len();
        let Some(end) = rest[start..].find('"') else {
            break;
        };
        cursor += marker + start + end;
        let id = rest[start..start + end].trim().to_string();
        if !(4..=16).contains(&id.len()) {
            continue;
        }
        if !id
            .chars()
            .all(|character| character.is_alphanumeric() || character == '-' || character == '_')
        {
            continue;
        }
        if !ids.iter().any(|existing| existing == &id) {
            ids.push(id);
        }
    }
    ids
}

/// Confirma que a miniatura em alta resolução existe para o vídeo.
async fn youtube_thumbnail_ok(video_id: &str) -> bool {
    let url = format!("{YOUTUBE_IMAGE}/{video_id}/maxresdefault.jpg");
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(12))
        .user_agent(USER_AGENT)
        .build();
    let Ok(client) = client else {
        return false;
    };
    matches!(client.head(url).send().await, Ok(response) if response.status().is_success())
}

fn youtube_source_for(query: &str, video_id: &str) -> MatchCandidate {
    MatchCandidate {
        name: query.to_string(),
        source: "YouTube",
        sgdb_id: None,
        steam_app_id: None,
        gog_id: None,
        wiki_page_id: None,
        video_id: Some(video_id.to_string()),
        score: 0,
    }
}

async fn find_candidates(app: &AppHandle, game: &Game) -> Vec<MatchCandidate> {
    let terms = query_terms(game);
    let key = security::steamgriddb_key().ok().flatten();
    let mut candidates = Vec::new();
    let mut seen = BTreeSet::new();

    if let Some(key) = key.as_deref() {
        if let Some(steam_app_id) = game.steam_app_id {
            if let Some((id, name)) = steamgriddb_game_for_app(app, key, steam_app_id).await {
                seen.insert(format!("sgdb:{id}"));
                candidates.push(MatchCandidate {
                    name,
                    source: "SteamGridDB",
                    sgdb_id: Some(id),
                    steam_app_id: Some(steam_app_id),
                    gog_id: None,
                    wiki_page_id: None,
                    video_id: None,
                    score: 2000,
                });
            }
        }
        for term in terms.iter().take(4) {
            let Ok(results) = search(app, term).await else {
                continue;
            };
            for result in results {
                if !seen.insert(format!("sgdb:{}", result.id)) {
                    continue;
                }
                let score = score_title(term, &result.name, result.verified, false);
                candidates.push(MatchCandidate {
                    name: result.name,
                    source: "SteamGridDB",
                    sgdb_id: Some(result.id),
                    steam_app_id: result.steam_app_id,
                    gog_id: None,
                    wiki_page_id: None,
                    video_id: None,
                    score: score + 40,
                });
            }
        }
    }

    for term in terms.iter().take(4) {
        let Ok(results) = steam_store_search(term).await else {
            continue;
        };
        for (steam_app_id, name) in results {
            let key = format!("steam:{steam_app_id}");
            if !seen.insert(key) {
                continue;
            }
            let same_app = game.steam_app_id == Some(steam_app_id);
            let score = score_title(term, &name, false, same_app);
            candidates.push(MatchCandidate {
                name,
                source: "Steam",
                sgdb_id: None,
                steam_app_id: Some(steam_app_id),
                gog_id: None,
                wiki_page_id: None,
                video_id: None,
                score,
            });
        }
    }

    for term in terms.iter().take(2) {
        let Ok(results) = gog_store_search(term).await else {
            continue;
        };
        for product in results {
            if !seen.insert(format!("gog:{}", product.id)) {
                continue;
            }
            let score = score_title(term, &product.title, false, false) + 15;
            candidates.push(MatchCandidate {
                name: product.title.clone(),
                source: "GOG",
                sgdb_id: None,
                steam_app_id: None,
                gog_id: Some(format!("{}|{}", product.id, product.slug)),
                wiki_page_id: None,
                video_id: None,
                score,
            });
        }
    }

    if let Some(term) = terms.first() {
        if let Ok(results) = wikipedia_search(term).await {
            for product in results {
                if !seen.insert(format!("wiki:{}", product.page_id)) {
                    continue;
                }
                let score = score_title(term, &product.title, false, false) + 5;
                candidates.push(MatchCandidate {
                    name: product.title,
                    source: "Wikipedia",
                    sgdb_id: None,
                    steam_app_id: None,
                    gog_id: None,
                    wiki_page_id: Some(product.page_id),
                    video_id: None,
                    score,
                });
            }
        }
    }

    candidates.sort_by_key(|candidate| std::cmp::Reverse(candidate.score));
    candidates
}

/// Arte do trailer oficial no YouTube, usada quando nenhuma outra fonte
/// encontrou o jogo (títulos que saíram da loja da Steam, por exemplo).
async fn youtube_fallback(game: &Game) -> Vec<MatchCandidate> {
    let terms = query_terms(game);
    let mut candidates = Vec::new();
    if let Some(term) = terms.first() {
        let query = format!("{term} game trailer");
        let encoded: String = url::form_urlencoded::byte_serialize(query.as_bytes()).collect();
        let url = format!("{YOUTUBE_SEARCH}?search_query={encoded}&sp=EgIQAQ%253D%253D");
        if let Ok(client) = reqwest::Client::builder()
            .timeout(Duration::from_secs(20))
            .user_agent(USER_AGENT)
            .build()
        {
            if let Ok(response) = client
                .get(url)
                .header("Accept-Language", "en-US,en;q=0.9")
                .send()
                .await
            {
                if let Ok(body) = response.text().await {
                    for video_id in youtube_video_ids(&body, 5) {
                        if youtube_thumbnail_ok(&video_id).await {
                            candidates.push(youtube_source_for(term, &video_id));
                            break;
                        }
                    }
                }
            }
        }
    }

    candidates
}

fn missing_kinds(artwork: &GameArtwork) -> Vec<String> {
    [
        ("grid", artwork.grid.is_some()),
        ("hero", artwork.hero.is_some()),
        ("logo", artwork.logo.is_some()),
        ("icon", artwork.icon.is_some()),
    ]
    .into_iter()
    .filter(|(_, present)| !present)
    .map(|(kind, _)| kind.to_string())
    .collect()
}

fn steam_asset_id(app_id: u32, kind: &str) -> u64 {
    let offset = match kind {
        "grid" => 1,
        "hero" => 2,
        "logo" => 3,
        _ => 4,
    };
    u64::from(app_id) * 10 + offset
}

async fn fill_from_steam(
    app: &AppHandle,
    game: &Game,
    steam_app_id: u32,
    missing: &[String],
) -> Result<Vec<String>, String> {
    let mut artwork = config::load(app)?
        .metadata
        .custom_artwork
        .get(&game.id)
        .cloned()
        .unwrap_or_default();
    let mut applied = Vec::new();
    for kind in missing {
        let legacy = format!("{STEAM_CDN}/{steam_app_id}");
        let assets = format!("{STEAM_ASSETS}/{steam_app_id}");
        let urls: Vec<String> = match kind.as_str() {
            "grid" => vec![
                format!("{STEAM_ASSETS}/{steam_app_id}/library_600x900_2x.jpg"),
                format!("{assets}/library_600x900_2x.jpg"),
                format!("{legacy}/library_600x900_2x.jpg"),
                format!("{STEAM_ASSETS}/{steam_app_id}/library_600x900.jpg"),
                format!("{assets}/library_600x900.jpg"),
                format!("{legacy}/library_600x900.jpg"),
            ],
            "hero" => vec![
                format!("{STEAM_ASSETS}/{steam_app_id}/library_hero.jpg"),
                format!("{assets}/library_hero.jpg"),
                format!("{legacy}/library_hero.jpg"),
                format!("{assets}/header.jpg"),
                format!("{legacy}/header.jpg"),
            ],
            "logo" => vec![
                format!("{STEAM_ASSETS}/{steam_app_id}/logo.png"),
                format!("{assets}/logo.png"),
                format!("{legacy}/logo.png"),
            ],
            _ => Vec::new(),
        };
        let image_id = steam_asset_id(steam_app_id, kind);
        for url in urls {
            match store_asset(app, &game.id, kind, image_id, &url).await {
                Ok(path) => {
                    match kind.as_str() {
                        "grid" => artwork.grid = Some(path),
                        "hero" => artwork.hero = Some(path),
                        "logo" => artwork.logo = Some(path),
                        "icon" => artwork.icon = Some(path),
                        _ => {}
                    }
                    artwork.selected.insert(kind.clone(), image_id.to_string());
                    applied.push(kind.clone());
                    break;
                }
                Err(error) => log::debug!("Arte Steam indisponível em {url}: {error}"),
            }
        }
    }
    if applied.is_empty() {
        return Err(i18n::t(Msg::ArtworkSteamNoPublicArt, &[]));
    }
    if artwork.source.is_none() {
        artwork.source = Some("Steam".to_string());
    }
    artwork.updated_at =
        Some(chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true));
    let mut config = config::load(app)?;
    config
        .metadata
        .custom_artwork
        .insert(game.id.clone(), artwork);
    config::save(app, &config)?;
    Ok(applied)
}

async fn remote_image_exists(url: &str) -> bool {
    let Ok(client) = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .user_agent(USER_AGENT)
        .build()
    else {
        return false;
    };
    client
        .head(url)
        .send()
        .await
        .map(|response| response.status().is_success())
        .unwrap_or(false)
}

pub async fn source_gallery(
    app: &AppHandle,
    source: &str,
    external_id: &str,
) -> Result<ArtworkGallery, String> {
    match source {
        "SteamGridDB" => {
            let id = external_id
                .parse::<u64>()
                .map_err(|_| i18n::t(Msg::ArtworkSgdbIdInvalid, &[]))?;
            gallery(app, id).await
        }
        "Steam" => {
            let app_id = external_id
                .parse::<u32>()
                .map_err(|_| i18n::t(Msg::ArtworkSteamAppIdInvalid, &[]))?;
            let mut gallery = empty_gallery(&format!("Steam {app_id}"), Some(app_id));
            let base = format!("{STEAM_CDN}/{app_id}");
            for (url, kind, width, height) in [
                (format!("{base}/library_600x900_2x.jpg"), "grid", 600, 900),
                (format!("{base}/library_600x900.jpg"), "grid", 600, 900),
                (format!("{base}/library_hero.jpg"), "hero", 1920, 620),
                (format!("{base}/logo.png"), "logo", 512, 512),
            ] {
                if remote_image_exists(&url).await {
                    let asset = external_asset(&url, kind, width, height);
                    match kind {
                        "grid" => gallery.grid.push(asset),
                        "hero" => gallery.hero.push(asset),
                        "logo" => gallery.logo.push(asset),
                        _ => {}
                    }
                }
            }
            if gallery.grid.is_empty() && gallery.hero.is_empty() && gallery.logo.is_empty() {
                return Err(i18n::t(Msg::ArtworkSteamNoPublicArtApp, &[]));
            }
            Ok(gallery)
        }
        "GOG" => {
            let (id, slug) = external_id
                .split_once('|')
                .ok_or_else(|| i18n::t(Msg::ArtworkGogIdInvalid, &[]))?;
            let product = gog_lookup(id, slug).await?;
            Ok(gog_gallery(&product))
        }
        "Wikipedia" => {
            let page_id = external_id
                .parse::<u64>()
                .map_err(|_| i18n::t(Msg::ArtworkWikipediaPageInvalid, &[]))?;
            wikipedia_gallery(page_id).await
        }
        "YouTube" => {
            if external_id.is_empty() {
                return Err(i18n::t(Msg::ArtworkYoutubeVideoInvalid, &[]));
            }
            Ok(youtube_gallery(external_id))
        }
        "Imagens" => {
            let mut gallery = web_gallery(external_id).await?;
            localize_web_assets(app, &mut gallery).await?;
            Ok(gallery)
        }
        _ => Err(i18n::t_with(Msg::ArtworkSourceInvalid, args!["source" => source])),
    }
}


/// Baixa as imagens da web para o cache local e troca a URL remota pelo
/// caminho do arquivo: o WebView só mostra arquivos locais e os hosts fixos
/// do CSP, então sem isso a grade ficaria com imagens quebradas.
async fn localize_web_assets(app: &AppHandle, gallery: &mut ArtworkGallery) -> Result<(), String> {
    let buckets = [
        &mut gallery.grid,
        &mut gallery.hero,
        &mut gallery.logo,
        &mut gallery.icon,
    ];
    let mut targets: Vec<String> = Vec::new();
    for bucket in buckets {
        for asset in bucket.iter() {
            if !targets.iter().any(|url| url == &asset.url) {
                targets.push(asset.url.clone());
            }
        }
    }
    let dir = crate::paths::cache_dir(app)
        .map_err(|error| i18n::t_error(Msg::ArtworkCacheOpenFailed, &error))?
        .join("web");
    if std::fs::create_dir_all(&dir).is_err() {
        return Ok(());
    }
    // Baixa todas ao mesmo tempo: antes eram segundos por imagem.
    let downloads = targets
        .into_iter()
        .map(|url| {
            let dir = dir.clone();
            async move {
                let hash = hex::encode(Sha256::digest(url.as_bytes()));
                let extension = if url.to_lowercase().contains(".png") {
                    "png"
                } else if url.to_lowercase().contains(".webp") {
                    "webp"
                } else {
                    "jpg"
                };
                let path = dir.join(format!("{}.{extension}", &hash[..32]));
                // Já baixada numa consulta anterior: reaproveita o arquivo.
                if path.is_file() {
                    return Some((url, path.to_string_lossy().to_string()));
                }
                let client = reqwest::Client::builder()
                    .timeout(Duration::from_secs(15))
                    .user_agent(BROWSER_AGENT)
                    .build()
                    .ok()?;
                let response = client.get(&url).send().await.ok()?;
                if !response.status().is_success() {
                    return None;
                }
                let bytes = response.bytes().await.ok()?;
                if bytes.len() < 1024 || bytes.len() as u64 > MAX_IMAGE_BYTES {
                    return None;
                }
                std::fs::write(&path, &bytes).ok()?;
                Some((url, path.to_string_lossy().to_string()))
            }
        })
        .collect::<Vec<_>>();
    let local: std::collections::BTreeMap<String, String> = join_all(downloads)
        .await
        .into_iter()
        .flatten()
        .collect();
    let buckets = [
        &mut gallery.grid,
        &mut gallery.hero,
        &mut gallery.logo,
        &mut gallery.icon,
    ];
    for bucket in buckets {
        for asset in bucket.iter_mut() {
            if let Some(path) = local.get(&asset.url) {
                // A galeria mostra o arquivo local, mas a URL de origem fica
                // guardada aqui: é ela que o "Aplicar" precisa conhecer.
                asset.source_url = Some(asset.url.clone());
                asset.thumb = path.clone();
                asset.url = path.clone();
            }
        }
    }
    Ok(())
}

/// Monta a galeria a partir das imagens da web: capas verticais no grid,
/// banners no hero e arquivos com transparência como logo.
async fn web_gallery(term: &str) -> Result<ArtworkGallery, String> {
    let images = web_image_candidates(term).await;
    remember_web_images(images.iter().map(|image| image.url.clone()));
    if images.is_empty() {
        return Err(i18n::t(Msg::ArtworkImagesNoSuitable, &[]));
    }
    let clean_name = term
        .trim_end_matches(" cover art")
        .trim_end_matches(" box art")
        .trim();
    let mut gallery = empty_gallery(clean_name, None);
    for image in images {
        let url = image.url.clone();
        let (width, height) = (image.width, image.height);
        for kind in ["grid", "hero", "logo", "icon"] {
            if !web_image_allowed(kind, width, height) {
                continue;
            }
            let bucket = match kind {
                "grid" => &mut gallery.grid,
                "hero" => &mut gallery.hero,
                "logo" => &mut gallery.logo,
                _ => &mut gallery.icon,
            };
            if bucket.len() >= 12 {
                continue;
            }
            if bucket.iter().any(|existing| existing.url == url) {
                continue;
            }
            let mime = if url.to_lowercase().contains(".png") {
                "image/png"
            } else {
                "image/jpeg"
            };
            bucket.push(ArtworkAsset {
                mime: mime.to_string(),
                style: if kind == "logo" { "png" } else { "capa" }.to_string(),
                ..external_asset(&url, kind, width, height)
            });
        }
    }
    if gallery.grid.is_empty() && gallery.hero.is_empty() && gallery.logo.is_empty() {
        return Err(i18n::t(Msg::ArtworkImagesWrongSize, &[]));
    }
    Ok(gallery)
}

fn youtube_gallery(video_id: &str) -> ArtworkGallery {
    let base = format!("{YOUTUBE_IMAGE}/{video_id}");
    let mut gallery = empty_gallery("YouTube", None);
    gallery.grid.push(external_asset(
        &format!("{base}/maxresdefault.jpg"),
        "grid",
        1280,
        720,
    ));
    gallery.hero.push(external_asset(
        &format!("{base}/maxresdefault.jpg"),
        "hero",
        1280,
        720,
    ));
    gallery.logo.push(external_asset(
        &format!("{base}/hqdefault.jpg"),
        "logo",
        480,
        360,
    ));
    gallery.icon.push(external_asset(
        &format!("{base}/mqdefault.jpg"),
        "icon",
        320,
        180,
    ));
    gallery
}


/// Última alternativa antes do YouTube: capas de sites especializados via
/// Bing, já filtradas por proporção para não sair cortadas.
async fn fill_from_web(
    app: &AppHandle,
    game: &Game,
    missing: &[String],
) -> Result<Vec<String>, String> {
    let gallery = web_gallery(&format!("{} cover art", game.name)).await?;
    let mut selections = Vec::new();
    let mut kinds = Vec::new();
    for kind in missing {
        let assets = match kind.as_str() {
            "grid" => &gallery.grid,
            "hero" => &gallery.hero,
            "logo" => &gallery.logo,
            "icon" => &gallery.icon,
            _ => continue,
        };
        if let Some(asset) = assets.first() {
            selections.push(SelectedArtwork {
                asset_type: kind.clone(),
                image_id: asset.id,
                url: asset.url.clone(),
            });
            kinds.push(kind.clone());
        }
    }
    if selections.is_empty() {
        return Err(i18n::t(Msg::ArtworkImagesNoSuitable, &[]));
    }
    apply_external_source(app, &game.id, "Imagens", selections).await?;
    Ok(kinds)
}

async fn fill_from_youtube(
    app: &AppHandle,
    game: &Game,
    video_id: &str,
    missing: &[String],
) -> Result<Vec<String>, String> {
    let gallery = youtube_gallery(video_id);
    let mut selections = Vec::new();
    let mut kinds = Vec::new();
    for kind in missing {
        // A capa do vídeo serve como capa vertical (grid) ou banner (hero).
        let assets = match kind.as_str() {
            "hero" => &gallery.hero,
            "grid" => &gallery.grid,
            "icon" => &gallery.icon,
            _ => continue,
        };
        if let Some(asset) = assets.first() {
            selections.push(SelectedArtwork {
                asset_type: kind.clone(),
                image_id: asset.id,
                url: asset.url.clone(),
            });
            kinds.push(kind.clone());
        }
    }
    if selections.is_empty() {
        return Err(i18n::t(Msg::ArtworkYoutubeMissingKinds, &[]));
    }
    apply_external_source(app, &game.id, "YouTube", selections).await?;
    Ok(kinds)
}

async fn fill_from_source(
    app: &AppHandle,
    game: &Game,
    source: &str,
    external_id: &str,
    missing: &[String],
) -> Result<Vec<String>, String> {
    let gallery = source_gallery(app, source, external_id).await?;
    let mut selections = Vec::new();
    let mut kinds = Vec::new();
    for kind in missing {
        let assets = match kind.as_str() {
            "grid" => &gallery.grid,
            "hero" => &gallery.hero,
            "logo" => &gallery.logo,
            "icon" => &gallery.icon,
            _ => continue,
        };
        if let Some(asset) = assets.first() {
            selections.push(SelectedArtwork {
                asset_type: kind.clone(),
                image_id: asset.id,
                url: asset.url.clone(),
            });
            kinds.push(kind.clone());
        }
    }
    if selections.is_empty() {
        return Err(i18n::t_with(Msg::ArtworkSourceNoArt, args!["source" => source]));
    }
    apply_external_source(app, &game.id, source, selections).await?;
    Ok(kinds)
}

async fn fill_from_steamgriddb(
    app: &AppHandle,
    game: &Game,
    sgdb_id: u64,
    missing: &[String],
) -> Result<Vec<String>, String> {
    let gallery = gallery(app, sgdb_id).await?;
    let mut selections = Vec::new();
    for kind in missing {
        let assets = match kind.as_str() {
            "grid" => &gallery.grid,
            "hero" => &gallery.hero,
            "logo" => &gallery.logo,
            "icon" => &gallery.icon,
            _ => continue,
        };
        if let Some(asset) = assets.first() {
            selections.push(SelectedArtwork {
                asset_type: kind.clone(),
                image_id: asset.id,
                url: asset.url.clone(),
            });
        }
    }
    if selections.is_empty() {
        return Err(i18n::t(Msg::ArtworkSgdbNoArt, &[]));
    }
    apply_selected(app, &game.id, sgdb_id, selections).await?;
    Ok(missing.to_vec())
}

pub async fn auto_apply(
    app: &AppHandle,
    game: &Game,
    overwrite: bool,
) -> Result<AutoArtworkReport, String> {
    let config = config::load(app)?;
    let existing = config
        .metadata
        .custom_artwork
        .get(&game.id)
        .cloned()
        .unwrap_or_default();
    let missing = if overwrite {
        vec![
            "grid".to_string(),
            "hero".to_string(),
            "logo".to_string(),
            "icon".to_string(),
        ]
    } else {
        missing_kinds(&existing)
    };
    if missing.is_empty() {
        return Ok(AutoArtworkReport {
            game_id: game.id.clone(),
            source: existing
                .source
                .clone()
                .unwrap_or_else(|| "Arte existente".to_string()),
            match_name: game.name.clone(),
            steam_app_id: game.steam_app_id,
            sgdb_game_id: existing.sgdb_game_id,
            applied: Vec::new(),
            artwork: existing,
        });
    }

    let mut candidates = find_candidates(app, game).await;
    // A busca no YouTube só roda quando as fontes principais não trouxeram nada:
    // a arte do trailer é a última alternativa para jogos fora da loja da Steam.
    let has_primary = candidates.iter().any(|candidate| candidate.score >= 470);
    if !has_primary {
        candidates.extend(youtube_fallback(game).await);
    }
    let mut errors = Vec::new();
    // O resultado do YouTube vem com score 0 e é avaliado por último.
    for candidate in candidates.iter() {
        let result = match candidate.source {
            "SteamGridDB" => {
                let Some(sgdb_id) = candidate.sgdb_id else {
                    continue;
                };
                fill_from_steamgriddb(app, game, sgdb_id, &missing).await
            }
            "Steam" => {
                let Some(steam_app_id) = candidate.steam_app_id else {
                    continue;
                };
                fill_from_steam(app, game, steam_app_id, &missing).await
            }
            "GOG" => {
                let Some(gog_id) = candidate.gog_id.as_deref() else {
                    continue;
                };
                fill_from_source(app, game, "GOG", gog_id, &missing).await
            }
            "Wikipedia" => {
                let Some(page_id) = candidate.wiki_page_id else {
                    continue;
                };
                fill_from_source(app, game, "Wikipedia", &page_id.to_string(), &missing).await
            }
            _ => continue,
        };
        match result {
            Ok(applied) => {
                let mut applied = applied;
                if let Some(steam_app_id) = candidate.steam_app_id {
                    let remaining = config::load(app)?
                        .metadata
                        .custom_artwork
                        .get(&game.id)
                        .map(missing_kinds)
                        .unwrap_or_default();
                    if !remaining.is_empty() {
                        if let Ok(extra) =
                            fill_from_steam(app, game, steam_app_id, &remaining).await
                        {
                            applied.extend(extra);
                        }
                    }
                }
                if applied.is_empty() {
                    errors.push(i18n::t_with(
                        Msg::ArtworkAutoNoArtFor,
                        args!["game" => candidate.name],
                    ));
                    continue;
                }
                let artwork = config::load(app)?
                    .metadata
                    .custom_artwork
                    .get(&game.id)
                    .cloned()
                    .unwrap_or_default();
                log::info!(
                    "Artes automáticas de {} aplicadas a {} ({} tipos)",
                    candidate.source,
                    game.name,
                    applied.len()
                );
                return Ok(AutoArtworkReport {
                    game_id: game.id.clone(),
                    source: candidate.source.to_string(),
                    match_name: candidate.name.clone(),
                    steam_app_id: candidate.steam_app_id,
                    sgdb_game_id: candidate.sgdb_id.or(artwork.sgdb_game_id),
                    applied,
                    artwork,
                });
            }
            Err(error) => errors.push(format!("{}: {error}", candidate.name)),
        }
    }

    // Sites especializados: capa oficial de verdade, melhor que o quadro de
    // um trailer.
    if missing.iter().any(|kind| kind == "grid" || kind == "hero") {
        match fill_from_web(app, game, &missing).await {
            Ok(applied) if !applied.is_empty() => {
                let artwork = config::load(app)?
                    .metadata
                    .custom_artwork
                    .get(&game.id)
                    .cloned()
                    .unwrap_or_default();
                if artwork.grid.is_some() || artwork.hero.is_some() {
                    log::info!("Arte de sites especializados aplicada a {}", game.name);
                    return Ok(AutoArtworkReport {
                        game_id: game.id.clone(),
                        source: "Imagens".to_string(),
                        match_name: game.name.clone(),
                        steam_app_id: game.steam_app_id,
                        sgdb_game_id: artwork.sgdb_game_id,
                        applied,
                        artwork,
                    });
                }
            }
            Ok(_) => {}
            Err(error) => errors.push(i18n::t_with(
                Msg::ArtworkRemoteRequestFailed,
                args!["context" => "Imagens", "error" => error],
            )),
        }
    }

    // Última alternativa: arte pública de um trailer no YouTube, útil para
    // jogos que saíram da loja da Steam.
    if let Some(video_id) = candidates
        .iter()
        .find_map(|candidate| candidate.video_id.as_deref())
    {
        match fill_from_youtube(app, game, video_id, &missing).await {
            Ok(applied) if !applied.is_empty() => {
                let artwork = config::load(app)?
                    .metadata
                    .custom_artwork
                    .get(&game.id)
                    .cloned()
                    .unwrap_or_default();
                if artwork.grid.is_some() || artwork.hero.is_some() {
                    log::info!("Arte do YouTube aplicada a {}", game.name);
                    return Ok(AutoArtworkReport {
                        game_id: game.id.clone(),
                        source: "YouTube".to_string(),
                        match_name: game.name.clone(),
                        steam_app_id: game.steam_app_id,
                        sgdb_game_id: artwork.sgdb_game_id,
                        applied,
                        artwork,
                    });
                }
            }
            Ok(_) => {}
            Err(error) => errors.push(i18n::t_with(
                Msg::ArtworkRemoteRequestFailed,
                args!["context" => "YouTube", "error" => error],
            )),
        }
    }

    let existing = config::load(app)?
        .metadata
        .custom_artwork
        .get(&game.id)
        .cloned()
        .unwrap_or_default();
    if existing.grid.is_some() || existing.hero.is_some() || existing.logo.is_some() {
        return Ok(AutoArtworkReport {
            game_id: game.id.clone(),
            source: existing
                .source
                .clone()
                .unwrap_or_else(|| "Arte existente".to_string()),
            match_name: game.name.clone(),
            steam_app_id: game.steam_app_id,
            sgdb_game_id: existing.sgdb_game_id,
            applied: Vec::new(),
            artwork: existing,
        });
    }

    let detail = errors
        .into_iter()
        .next()
        .unwrap_or_else(|| "nenhum jogo correspondente foi encontrado".to_string());
    Err(i18n::t_with(
        Msg::ArtworkAutoNotFound,
        args!["game" => game.name, "detail" => detail],
    ))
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
        return Err(i18n::t(Msg::ArtworkGameIdInvalid, &[]));
    }
    let dir = crate::paths::data_dir(app)?.join("artwork").join(component);
    fs::create_dir_all(&dir)
        .map_err(|error| i18n::t_error(Msg::ArtworkDirCreateFailed, &error))?;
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
                Err(i18n::t(Msg::ArtworkImageFormatUnsupported, &[]))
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


/// URLs que o próprio app encontrou no Bing. Ficam registradas para que o
// download só aceite imagens que realmente passaram pela busca.
fn web_image_registry() -> &'static std::sync::Mutex<std::collections::BTreeSet<String>> {
    static REGISTRY: std::sync::OnceLock<std::sync::Mutex<std::collections::BTreeSet<String>>> =
        std::sync::OnceLock::new();
    REGISTRY.get_or_init(|| std::sync::Mutex::new(std::collections::BTreeSet::new()))
}

fn remember_web_images(urls: impl Iterator<Item = String>) {
    if let Ok(mut registry) = web_image_registry().lock() {
        for url in urls {
            // Evita crescer sem limite durante uma sessão longa.
            if registry.len() > 4000 {
                registry.clear();
            }
            registry.insert(url);
        }
    }
}

fn is_registered_web_image(url: &str) -> bool {
    web_image_registry()
        .lock()
        .map(|registry| registry.contains(url))
        .unwrap_or(false)
}

fn is_trusted_image_url(url: &str) -> bool {
    let Ok(parsed) = Url::parse(url) else {
        return false;
    };
    let trusted_host = parsed.host_str().is_some_and(|host| {
        host.ends_with("steamgriddb.com")
            || host.ends_with("steamstatic.com")
            || host.ends_with("steamcontent.com")
            || host == "steamcdn-a.akamaihd.net"
            || host.ends_with("gog-statics.com")
            || host.ends_with("wikimedia.org")
            || host == "ytimg.com"
            || host.ends_with(".ytimg.com")
    });
    // Sites de capas: só passa o que a nossa busca de imagens devolveu.
    parsed.scheme() == "https" && (trusted_host || is_registered_web_image(url))
}

async fn download_image(url: &str) -> Result<(Vec<u8>, &'static str), String> {
    if Url::parse(url).is_err() {
        return Err(i18n::t(Msg::ArtworkUrlInvalid, &[]));
    }
    if !is_trusted_image_url(url) {
        // Imagens da web chegam aqui como caminho local depois do cache; o
        // endereço de origem não passa mais pelo registro, mas já foi
        // baixado uma vez por nós, então o arquivo é confiável.
        let cached = std::path::Path::new(url).components().any(|part| {
            part.as_os_str()
                .to_str()
                .is_some_and(|name| name.eq_ignore_ascii_case("web"))
        });
        if !cached || !std::path::Path::new(url).is_file() {
            return Err(i18n::t(Msg::ArtworkUrlUntrusted, &[]));
        }
        let bytes = fs::read(url).map_err(|error| i18n::t_error(Msg::ArtworkImageReadFailed, &error))?;
        let extension = if url.to_lowercase().ends_with(".png") {
            "png"
        } else if url.to_lowercase().ends_with(".webp") {
            "webp"
        } else {
            "jpg"
        };
        return Ok((bytes, extension));
    }
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .user_agent(USER_AGENT)
        .build()
        .map_err(|error| i18n::t_error(Msg::ArtworkDownloadPrepareFailed, &error))?;
    let response = client
        .get(url)
        .send()
        .await
        .map_err(|error| i18n::t_error(Msg::ArtworkDownloadFailed, &error))?;
    if !response.status().is_success() {
        return Err(i18n::t_with(
            Msg::ArtworkImageHttpError,
            args!["status" => response.status().as_u16()],
        ));
    }
    if response.content_length().unwrap_or(0) > MAX_IMAGE_BYTES {
        return Err(i18n::t(Msg::ArtworkImageTooLarge, &[]));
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
        return Err(i18n::t(Msg::ArtworkImageTooLarge, &[]));
    }
    if !valid_image_magic(&bytes, extension) {
        return Err(i18n::t(Msg::ArtworkImageInvalidDownload, &[]));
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
        _ => return Err(i18n::t(Msg::ArtworkKindInvalid, &[])),
    };
    let (bytes, extension) = download_image(url).await?;
    let dir = artwork_dir(app, game_id)?;
    let path = dir.join(format!("{kind}-{image_id}.{extension}"));
    let temporary = path.with_extension(format!("{extension}.tmp"));
    fs::write(&temporary, &bytes)
        .map_err(|error| i18n::t_error(Msg::ArtworkImageSaveFailed, &error))?;
    fs::rename(&temporary, &path)
        .map_err(|error| i18n::t_error(Msg::ArtworkImageFinishFailed, &error))?;
    Ok(path.display().to_string())
}

pub async fn apply_external_source(
    app: &AppHandle,
    game_id: &str,
    source: &str,
    selections: Vec<SelectedArtwork>,
) -> Result<AppliedArtwork, String> {
    if game_id.trim().is_empty() || selections.is_empty() {
        return Err(i18n::t(Msg::ArtworkSelectNone, &[]));
    }
    if !matches!(
        source,
        "Steam" | "GOG" | "Wikipedia" | "YouTube" | "Imagens"
    ) {
        return Err(i18n::t(Msg::ArtworkSourceInvalid, &[]));
    }
    let mut config = config::load(app)?;
    let mut artwork = config
        .metadata
        .custom_artwork
        .get(game_id)
        .cloned()
        .unwrap_or_default();
    artwork.sgdb_game_id = None;
    artwork.source = Some(source.to_string());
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
    log::info!("Artes de {source} aplicadas ao jogo {game_id}.");
    Ok(AppliedArtwork {
        sgdb_game_id: 0,
        artwork,
    })
}

pub async fn apply_selected(
    app: &AppHandle,
    game_id: &str,
    sgdb_game_id: u64,
    selections: Vec<SelectedArtwork>,
) -> Result<AppliedArtwork, String> {
    if game_id.trim().is_empty() || selections.is_empty() {
        return Err(i18n::t(Msg::ArtworkSelectNone, &[]));
    }
    let mut config = config::load(app)?;
    let mut artwork = config
        .metadata
        .custom_artwork
        .get(game_id)
        .cloned()
        .unwrap_or_default();
    artwork.sgdb_game_id = Some(sgdb_game_id);
    artwork.source = Some("SteamGridDB".to_string());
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
        return Err(i18n::t(Msg::ArtworkSgdbNoArtApply, &[]));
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
    let Ok(dir) = crate::paths::cache_dir(app).map(|dir| dir.join("steamgriddb")) else {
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
    if let Ok(dir) = crate::paths::cache_dir(app) {
        let path = dir.join("steamgriddb");
        if path.exists() {
            fs::remove_dir_all(&path)
                .map_err(|error| i18n::t_error(Msg::ArtworkCacheClearFailed, &error))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extrai_urls_do_bing() {
        let html = r#"{"murl&quot;:&quot;https://cdn.site.com/fall-guys.jpg&quot;}
            {"murl&quot;:&quot;https://img.bing.com/th?id=xyz&quot;}
            {"murl&quot;:&quot;https://static.site.com/forza.webp&quot;}"#;
        let urls = bing_image_urls(html);
        assert_eq!(
            urls,
            vec![
                "https://cdn.site.com/fall-guys.jpg".to_string(),
                "https://static.site.com/forza.webp".to_string()
            ]
        );
    }

    #[test]
    fn nao_aceita_imagem_horizontal_como_capa() {
        // 1920x1080 é banner: não pode virar capa vertical.
        assert!(!web_image_allowed("grid", 1920, 1080));
        assert!(web_image_allowed("hero", 1920, 1080));
        // 600x900 é o formato clássico de capa.
        assert!(web_image_allowed("grid", 600, 900));
        // Pequena demais para a grade.
        assert!(!web_image_allowed("grid", 300, 450));
    }

    #[test]
    fn le_dimensoes_de_png_e_jpeg() {
        let mut png = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
        png.extend_from_slice(&[0, 0, 0, 13, b'I', b'H', b'D', b'R']);
        png.extend_from_slice(&1200u32.to_be_bytes());
        png.extend_from_slice(&1800u32.to_be_bytes());
        png.extend_from_slice(&[0; 4]); // CRC do cabeçalho
        assert_eq!(image_size_from_bytes(&png), Some((1200, 1800)));

        // Segmento APP0 com 12 bytes (tamanho inclui os 2 bytes do campo).
        let mut jpeg = vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x0C];
        jpeg.extend_from_slice(&[0; 10]);
        jpeg.extend_from_slice(&[0xFF, 0xC0, 0x00, 0x11, 0x08]);
        jpeg.extend_from_slice(&900u16.to_be_bytes()); // altura
        jpeg.extend_from_slice(&600u16.to_be_bytes()); // largura
        assert_eq!(image_size_from_bytes(&jpeg), Some((600, 900)));
    }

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
            source_url: None,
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
    fn soundtrack_and_demo_filters_do_not_drop_real_titles() {
        assert!(looks_like_extra("Celeste Soundtrack"));
        assert!(looks_like_extra("Hades II (Soundtrack)"));
        assert!(looks_like_extra("Portal 2 - Demo"));
        assert!(!looks_like_extra("Demon's Souls"));
        assert!(!looks_like_extra("Demolition Inc."));
        assert!(!looks_like_extra("DLC Quest"));
    }

    #[test]
    fn gog_rejects_unrelated_single_word_products() {
        assert!(gog_title_matches("Celeste", "Celeste"));
        assert!(gog_title_matches("Celeste", "Celeste: Deluxe Edition"));
        assert!(!gog_title_matches("Celeste", "Celeste Blue Wizard Luna"));
        assert!(gog_title_matches(
            "Cyberpunk 2077",
            "Cyberpunk 2077: Ultimate Edition"
        ));
        assert!(!gog_title_matches("Hades", "Hades II"));
    }

    #[test]
    fn gog_queries_fall_back_to_the_distinctive_word() {
        assert_eq!(
            gog_queries("Cyberpunk 2077"),
            vec!["Cyberpunk 2077", "Cyberpunk"]
        );
        assert_eq!(
            gog_queries("The Witcher 3"),
            vec!["The Witcher 3", "Witcher"]
        );
        assert_eq!(gog_queries("Celeste"), vec!["Celeste"]);
    }

    #[test]
    fn intelligent_queries_recover_names_from_executables() {
        assert_eq!(executable_title("GTA5.exe"), "GTA 5");
        assert_eq!(executable_title("eFootball.exe"), "e Football");
        assert_eq!(executable_title("RDR2.exe"), "RDR 2");
        assert_eq!(known_alias("gta5"), Some("Grand Theft Auto V"));
        assert_eq!(known_alias("rdr2"), Some("Red Dead Redemption 2"));
        assert!(score_title("GTA 5", "Grand Theft Auto V", false, false) >= 470);
        assert!(score_title("Portal 2", "Portal 2", true, false) > 900);
        assert!(score_title("Portal 2", "Portal 2 Soundtrack", false, false) > 400);
        assert!(score_title("Hades", "Hades II", false, false) < 900);
    }

    #[test]
    fn rejects_paths_and_untrusted_image_hosts() {
        assert!(sanitize_component("../abc")
            .chars()
            .all(|item| item.is_ascii_alphanumeric()));
        assert!(!is_trusted_image_url("https://evil.example/cover.png"));
        assert!(!is_trusted_image_url(
            "http://images.gog-statics.com/cover.png"
        ));
        assert!(is_trusted_image_url(
            "https://images.gog-statics.com/cover.jpg"
        ));
        assert!(is_trusted_image_url(
            "https://upload.wikimedia.org/wikipedia/en/cover.jpg"
        ));
        assert!(is_trusted_image_url(
            "https://cdn.cloudflare.steamstatic.com/steam/apps/1/header.jpg"
        ));
    }
}
