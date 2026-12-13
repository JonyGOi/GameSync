import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import type {
  AppConfig,
  AppliedArtwork,
  ArchiveExportReport,
  ArchiveImportReport,
  ArchivePreview,
  SavesOverviewEntry,
  ArtworkAsset,
  ArtworkGallery,
  ArtworkKind,
  ArtworkSelection,
  ArtworkSourceMatch,
  AutoArtworkReport,
  BackupAllReport,
  BulkArtworkReport,
  CloudConfig,
  CloudCredentialsStatus,
  CloudStatus,
  ConfigPullResult,
  ConfigSyncReport,
  FolderScanReport,
  Game,
  GameSaves,
  LauncherId,
  ManifestStatus,
  MetadataConfig,
  OwnedShortcut,
  LauncherManifest,
  RestoreReport,
  SaveLocation,
  SaveVersion,
  ScanReport,
  SteamConfig,
  SteamGridDbGame,
  SteamGridDbStatus,
  SteamRemoveResult,
  SteamStatus,
  SteamWriteResult
} from "../types";
import { defaultConfig } from "../types";

export const isTauri =
  typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export async function openExternal(url: string): Promise<void> {
  if (!/^https?:\/\//i.test(url)) throw new Error("Link inválido.");
  if (!isTauri) {
    window.open(url, "_blank", "noopener,noreferrer");
    return;
  }
  const { openUrl } = await import("@tauri-apps/plugin-opener");
  await openUrl(url);
}

function demoGame(
  seed: string,
  name: string,
  launcher: LauncherId,
  launcherLabel: string,
  installPath: string,
  coverUrl: string | null,
  executable: string | null = null,
  externalId: string | null = null,
  steamAppId: number | null = null
): Game {
  return {
    id: seed, name, launcher, launcherLabel, installPath, coverUrl, executable, externalId, steamAppId,
    manual: launcher === "manual", sgdbGameId: null, localCover: null, localHero: null, localLogo: null, localIcon: null
  };
}

const DEMO_GAMES: Game[] = [
  demoGame("demo-portal-2", "Portal 2", "steam", "Steam", "C:\\Program Files (x86)\\Steam\\steamapps\\common\\Portal 2", "https://cdn.cloudflare.steamstatic.com/steam/apps/620/library_600x900.jpg", null, "620", 620),
  demoGame("demo-cyberpunk", "Cyberpunk 2077", "gog", "GOG", "D:\\Games\\Cyberpunk 2077", "https://cdn.cloudflare.steamstatic.com/steam/apps/1091500/library_600x900.jpg", "bin\\x64\\Cyberpunk2077.exe", "1423049311"),
  demoGame("demo-hades", "Hades", "epic", "Epic Games", "C:\\Program Files\\Epic Games\\Hades", "https://cdn.cloudflare.steamstatic.com/steam/apps/1145360/library_600x900.jpg", "Hades.exe", "Pursuit"),
  demoGame("demo-hollow-knight", "Hollow Knight", "steam", "Steam", "C:\\Program Files (x86)\\Steam\\steamapps\\common\\Hollow Knight", "https://cdn.cloudflare.steamstatic.com/steam/apps/367520/library_600x900.jpg", null, "367520", 367520),
  demoGame("demo-witcher", "The Witcher 3: Wild Hunt", "steam", "Steam", "D:\\Steam\\steamapps\\common\\The Witcher 3", "https://cdn.cloudflare.steamstatic.com/steam/apps/292030/library_600x900.jpg", "bin\\x64\\witcher3.exe", "292030", 292030),
  demoGame("demo-stardew", "Stardew Valley", "steam", "Steam", "C:\\Games\\Stardew Valley", "https://cdn.cloudflare.steamstatic.com/steam/apps/413150/library_600x900.jpg", "Stardew Valley.exe", "413150", 413150),
  demoGame("demo-forza", "Forza Horizon 5", "xbox", "Xbox / Game Pass", "D:\\XboxGames\\Forza Horizon 5\\Content", null, "ForzaHorizon5.exe", "ForzaHorizon5"),
  demoGame("demo-diablo", "Diablo IV", "battlenet", "Battle.net", "C:\\Program Files (x86)\\Diablo IV", null, "Diablo IV.exe", "Fenris"),
  demoGame("demo-celeste", "Celeste", "itch", "itch.io", "C:\\Games\\Celeste", null, "Celeste.exe", "celeste"),
  demoGame("demo-baldurs", "Baldur's Gate 3", "steam", "Steam", "D:\\SteamLibrary\\steamapps\\common\\Baldurs Gate 3", "https://cdn.cloudflare.steamstatic.com/steam/apps/1086940/library_600x900.jpg", "bin\\bg3.exe", "1086940", 1086940),
  demoGame("demo-emulador", "Emulador (pasta manual)", "manual", "Pasta manual", "E:\\Jogos\\Emulador", null, "emulador.exe")
];

let demoManualFolders = ["D:\\Indies\\Animal Well"];

function demoReport(): ScanReport {
  return {
    games: DEMO_GAMES,
    warnings: [
      {
        launcher: "battlenet",
        message: "O jogo World of Warcraft foi ignorado porque a pasta de instalação não está disponível."
      }
    ],
    scannedAt: new Date().toISOString(),
    manualFolders: [...demoManualFolders]
  };
}

const delay = (milliseconds: number) =>
  new Promise((resolve) => window.setTimeout(resolve, milliseconds));

export async function scanGames(): Promise<ScanReport> {
  if (!isTauri) {
    await delay(420);
    return demoReport();
  }
  return invoke<ScanReport>("scan_games");
}

export async function setGameHidden(gameId: string, hidden: boolean): Promise<AppConfig> {
  if (!isTauri) {
    throw new Error("Disponível apenas no aplicativo.");
  }
  return invoke<AppConfig>("set_game_hidden", { gameId, hidden });
}

export async function clearHiddenGames(): Promise<AppConfig> {
  if (!isTauri) {
    throw new Error("Disponível apenas no aplicativo.");
  }
  return invoke<AppConfig>("clear_hidden_games");
}

export async function scanGameFolder(path: string): Promise<FolderScanReport> {
  if (!isTauri) {
    await delay(520);
    return {
      root: path,
      games: DEMO_GAMES.filter((game) => game.executable).slice(0, 7).map((game) => ({
        path: game.installPath,
        name: game.name,
        executable: game.executable!,
        kind: game.launcher === "steam" ? "Steam" : "Executável"
      })),
      scannedDirectories: 428,
      truncated: false
    };
  }
  return invoke<FolderScanReport>("scan_game_folder", { path });
}

export async function addManualFolders(paths: string[]): Promise<ScanReport> {
  if (!isTauri) {
    throw new Error(
      "A seleção de pastas está disponível apenas no aplicativo desktop."
    );
  }
  return invoke<ScanReport>("add_manual_folders", { paths });
}

export async function removeManualFolder(path: string): Promise<ScanReport> {
  if (!isTauri) {
    demoManualFolders = demoManualFolders.filter((folder) => folder !== path);
    await delay(180);
    return {
      ...demoReport(),
      games: DEMO_GAMES.filter((game) => !game.manual),
    };
  }
  return invoke<ScanReport>("remove_manual_folder", { path });
}

export async function getConfig(): Promise<AppConfig> {
  if (!isTauri) {
    return { ...demoConfig, manualFolders: [...demoManualFolders] };
  }
  return invoke<AppConfig>("get_config");
}

export async function pickFolder(): Promise<string | null> {
  if (!isTauri) {
    await delay(180);
    return "D:\\Games";
  }
  const { open } = await import("@tauri-apps/plugin-dialog");
  const selection = await open({
    directory: true,
    multiple: false,
    title: "Escolha a pasta que contém seus jogos"
  });
  return typeof selection === "string" ? selection : null;
}

export async function pickFolders(): Promise<string[]> {
  if (!isTauri) {
    return [];
  }
  const { open } = await import("@tauri-apps/plugin-dialog");
  const selection = await open({
    directory: true,
    multiple: true,
    title: "Escolha as pastas dos jogos"
  });
  if (!selection) {
    return [];
  }
  return Array.isArray(selection) ? selection : [selection];
}
export function artworkUrl(path: string | null | undefined): string | null {
  if (!path) return null;
  if (!isTauri || /^(https?:|data:|blob:)/.test(path)) return path;
  return convertFileSrc(path);
}

let demoConfig = defaultConfig();
demoConfig.manualFolders = [...demoManualFolders];

let demoOwnedShortcuts: OwnedShortcut[] = [
  { appid: -1534213312, appName: "Cyberpunk 2077", gameId: "demo-cyberpunk", exe: "D:\\Games\\Cyberpunk 2077\\bin\\x64\\Cyberpunk2077.exe", proton: false },
  { appid: -902211245, appName: "Hades", gameId: "demo-hades", exe: "C:\\Program Files\\Epic Games\\Hades\\Hades.exe", proton: true }
];

let demoStatus: SteamGridDbStatus = { configured: true, hint: "demonstração" };

const DEMO_SEARCH: SteamGridDbGame[] = [
  { id: 4488, name: "Portal 2", releaseDate: 1302652800, verified: true, types: ["steam"], steamAppId: 620 },
  { id: 8568, name: "Cyberpunk 2077", releaseDate: 1607904000, verified: true, types: ["steam"], steamAppId: 1091500 },
  { id: 3287, name: "Hades", releaseDate: 1606262400, verified: true, types: ["steam"], steamAppId: 1145360 },
  { id: 1692, name: "Hollow Knight", releaseDate: 1486684800, verified: true, types: ["steam"], steamAppId: 367520 },
  { id: 5411, name: "The Witcher 3: Wild Hunt", releaseDate: 1431993600, verified: true, types: ["steam"], steamAppId: 292030 },
  { id: 34870, name: "Baldur's Gate 3", releaseDate: 1675123200, verified: true, types: ["steam"], steamAppId: 1086940 }
];

export async function steamGridDbStatus(): Promise<SteamGridDbStatus> {
  if (!isTauri) return demoStatus;
  return invoke<SteamGridDbStatus>("steamgriddb_status");
}

export async function setSteamGridDbKey(key: string): Promise<SteamGridDbStatus> {
  if (!isTauri) {
    await delay(500);
    demoStatus = { configured: true, hint: "demonstração" };
    return demoStatus;
  }
  return invoke<SteamGridDbStatus>("set_steamgriddb_key", { key });
}

export async function removeSteamGridDbKey(): Promise<SteamGridDbStatus> {
  if (!isTauri) {
    demoStatus = { configured: false, hint: null };
    return demoStatus;
  }
  return invoke<SteamGridDbStatus>("remove_steamgriddb_key");
}

export async function searchSteamGridDb(query: string): Promise<SteamGridDbGame[]> {
  if (!isTauri) {
    await delay(280);
    const normalized = query.toLocaleLowerCase("pt-BR");
    return DEMO_SEARCH.filter((game) => game.name.toLocaleLowerCase("pt-BR").includes(normalized));
  }
  return invoke<SteamGridDbGame[]>("search_steamgriddb", { query });
}

const DEMO_IMAGES = [
  "https://cdn.cloudflare.steamstatic.com/steam/apps/620/library_600x900.jpg",
  "https://cdn.cloudflare.steamstatic.com/steam/apps/1091500/library_600x900.jpg",
  "https://cdn.cloudflare.steamstatic.com/steam/apps/1145360/library_600x900.jpg",
  "https://cdn.cloudflare.steamstatic.com/steam/apps/367520/library_600x900.jpg",
  "https://cdn.cloudflare.steamstatic.com/steam/apps/292030/library_600x900.jpg"
];

function demoAsset(id: number, kind: ArtworkKind, index: number): ArtworkAsset {
  const dimensions = kind === "grid" ? [600, 900] : kind === "icon" ? [512, 512] : [1920, 620];
  return {
    id,
    url: DEMO_IMAGES[index % DEMO_IMAGES.length],
    thumb: DEMO_IMAGES[index % DEMO_IMAGES.length],
    width: dimensions[0],
    height: dimensions[1],
    style: kind === "grid" ? (index % 2 === 0 ? "alternate" : "material") : "official",
    mime: "image/jpeg",
    author: index % 2 === 0 ? "GameSync Community" : "Rico" ,
    score: 120 - index * 11,
    upvotes: 90 - index * 7,
    downvotes: 2,
    nsfw: false,
    humor: index === 3,
    epilepsy: false,
    language: "pt"
  };
}

export async function steamGridDbGallery(sgdbGameId: number): Promise<ArtworkGallery> {
  if (!isTauri) {
    await delay(360);
    const found = DEMO_SEARCH.find((game) => game.id === sgdbGameId) ?? DEMO_SEARCH[0];
    return {
      sgdbGameId: found.id,
      gameName: found.name,
      steamAppId: found.steamAppId,
      grid: Array.from({ length: 6 }, (_, index) => demoAsset(1000 + index, "grid", index)),
      hero: Array.from({ length: 4 }, (_, index) => demoAsset(2000 + index, "hero", index)),
      logo: Array.from({ length: 4 }, (_, index) => demoAsset(3000 + index, "logo", index)),
      icon: Array.from({ length: 4 }, (_, index) => demoAsset(4000 + index, "icon", index))
    };
  }
  return invoke<ArtworkGallery>("steamgriddb_gallery", { sgdbGameId });
}

export async function steamGridDbAssets(
  sgdbGameId: number,
  assetType: ArtworkKind,
  filters: { dimensions?: string[]; styles?: string[]; nsfw?: boolean; humor?: boolean; epilepsy?: boolean }
): Promise<ArtworkAsset[]> {
  if (!isTauri) {
    await delay(220);
    return Array.from({ length: 5 }, (_, index) => demoAsset(5000 + index, assetType, index));
  }
  return invoke<ArtworkAsset[]>("steamgriddb_assets", {
    sgdbGameId,
    query: {
      assetType,
      dimensions: filters.dimensions ?? [],
      styles: filters.styles ?? [],
      mimes: [],
      nsfw: filters.nsfw ?? false,
      humor: filters.humor ?? false,
      epilepsy: filters.epilepsy ?? false
    }
  });
}

export async function applySteamGridDbArtwork(
  gameId: string,
  sgdbGameId: number,
  selections: ArtworkSelection[]
): Promise<AppliedArtwork> {
  if (!isTauri) {
    await delay(450);
    const game = DEMO_GAMES.find((item) => item.id === gameId);
    if (game) {
      const grid = selections.find((item) => item.assetType === "grid");
      if (grid) game.coverUrl = grid.url;
      game.sgdbGameId = sgdbGameId;
    }
    return {
      sgdbGameId,
      artwork: {
        sgdbGameId,
        grid: selections.find((item) => item.assetType === "grid")?.url ?? game?.localCover ?? null,
        hero: selections.find((item) => item.assetType === "hero")?.url ?? game?.localHero ?? null,
        logo: selections.find((item) => item.assetType === "logo")?.url ?? game?.localLogo ?? null,
        icon: selections.find((item) => item.assetType === "icon")?.url ?? game?.localIcon ?? null,
        selected: Object.fromEntries(selections.map((item) => [item.assetType, String(item.imageId)])),
        source: "SteamGridDB",
        updatedAt: new Date().toISOString()
      }
    };
  }
  return invoke<AppliedArtwork>("apply_steamgriddb_artwork", { gameId, sgdbGameId, selections });
}

export async function applyBestSteamGridDbArtwork(gameId: string, sgdbGameId: number): Promise<AppliedArtwork> {
  if (!isTauri) {
    await delay(900);
    return applySteamGridDbArtwork(gameId, sgdbGameId, [
      { assetType: "grid", imageId: 1000, url: DEMO_IMAGES[0] },
      { assetType: "hero", imageId: 2000, url: DEMO_IMAGES[0] }
    ]);
  }
  return invoke<AppliedArtwork>("apply_best_steamgriddb_artwork", { gameId, sgdbGameId });
}

export async function autoApplyArtwork(gameId: string): Promise<AutoArtworkReport> {
  if (!isTauri) {
    await delay(900);
    const game = DEMO_GAMES.find((item) => item.id === gameId);
    if (!game) throw new Error("Jogo não encontrado.");
    const previous = demoConfig.metadata.customArtwork[gameId];
    const images: Record<ArtworkKind, string> = {
      grid: DEMO_IMAGES[0],
      hero: DEMO_IMAGES[1] ?? DEMO_IMAGES[0],
      logo: DEMO_IMAGES[0],
      icon: DEMO_IMAGES[0]
    };
    const missing: ArtworkKind[] = (["grid", "hero", "logo", "icon"] as ArtworkKind[]).filter(
      (kind) => !previous?.[kind]
    );
    const artwork = {
      sgdbGameId: previous?.sgdbGameId ?? null,
      grid: previous?.grid ?? images.grid,
      hero: previous?.hero ?? images.hero,
      logo: previous?.logo ?? images.logo,
      icon: previous?.icon ?? images.icon,
      selected: previous?.selected ?? {},
      source: "Steam",
      updatedAt: new Date().toISOString()
    };
    game.localCover = artwork.grid;
    game.localHero = artwork.hero;
    game.localLogo = artwork.logo;
    game.localIcon = artwork.icon;
    demoConfig.metadata.customArtwork[gameId] = artwork;
    return {
      gameId,
      source: "Steam",
      matchName: game.name,
      steamAppId: game.steamAppId,
      sgdbGameId: artwork.sgdbGameId,
      applied: missing,
      artwork
    };
  }
  return invoke<AutoArtworkReport>("auto_apply_artwork", { gameId });
}


export async function searchArtworkSources(query: string): Promise<ArtworkSourceMatch[]> {
  if (!isTauri) {
    await delay(320);
    const normalized = query.toLocaleLowerCase("pt-BR");
    const games = DEMO_SEARCH.filter((game) => game.name.toLocaleLowerCase("pt-BR").includes(normalized));
    const matches: ArtworkSourceMatch[] = games.map((game) => ({
      source: "Steam",
      externalId: String(game.steamAppId ?? game.id),
      name: game.name,
      subtitle: `Steam · App ${game.steamAppId ?? game.id}`,
      thumb: `https://cdn.cloudflare.steamstatic.com/steam/apps/${game.steamAppId ?? game.id}/header.jpg`,
      verified: true
    }));
    if (games.some((game) => game.name.toLocaleLowerCase("pt-BR").includes("celeste"))) {
      matches.push({
        source: "GOG",
        externalId: "1495134324|celeste",
        name: "Celeste",
        subtitle: "GOG",
        thumb: DEMO_IMAGES[0],
        verified: false
      });
    }
    return matches;
  }
  return invoke<ArtworkSourceMatch[]>("search_artwork_sources", { query });
}

export async function artworkSourceGallery(source: string, externalId: string): Promise<ArtworkGallery> {
  if (!isTauri) {
    await delay(360);
    return {
      sgdbGameId: 0,
      gameName: source,
      steamAppId: null,
      grid: Array.from({ length: 4 }, (_, index) => demoAsset(7000 + index, "grid", index)),
      hero: Array.from({ length: 2 }, (_, index) => demoAsset(8000 + index, "hero", index)),
      logo: Array.from({ length: 2 }, (_, index) => demoAsset(9000 + index, "logo", index)),
      icon: []
    };
  }
  return invoke<ArtworkGallery>("artwork_source_gallery", { source, externalId });
}

export async function applyExternalArtwork(
  gameId: string,
  source: string,
  selections: ArtworkSelection[]
): Promise<AppliedArtwork> {
  if (!isTauri) {
    await delay(450);
    const game = DEMO_GAMES.find((item) => item.id === gameId);
    const grid = selections.find((item) => item.assetType === "grid");
    if (game && grid) game.coverUrl = grid.url;
    return {
      sgdbGameId: 0,
      artwork: {
        sgdbGameId: null,
        grid: grid?.url ?? game?.localCover ?? null,
        hero: selections.find((item) => item.assetType === "hero")?.url ?? game?.localHero ?? null,
        logo: selections.find((item) => item.assetType === "logo")?.url ?? game?.localLogo ?? null,
        icon: selections.find((item) => item.assetType === "icon")?.url ?? game?.localIcon ?? null,
        selected: Object.fromEntries(selections.map((item) => [item.assetType, String(item.imageId)])),
        source,
        updatedAt: new Date().toISOString()
      }
    };
  }
  return invoke<AppliedArtwork>("apply_external_artwork", { gameId, source, selections });
}

export async function autoApplyAllCovers(): Promise<BulkArtworkReport> {
  if (!isTauri) {
    await delay(1200);
    const missing = DEMO_GAMES.filter((game) => !game.localCover);
    missing.forEach((game, index) => {
      game.localCover = DEMO_IMAGES[index % DEMO_IMAGES.length];
      if (!game.localHero) game.localHero = game.localCover;
    });
    return {
      total: missing.length,
      downloaded: missing.length,
      skipped: DEMO_GAMES.length - missing.length,
      failed: 0,
      errors: [],
      report: demoReport()
    };
  }
  return invoke<BulkArtworkReport>("auto_apply_all_artwork");
}

export async function completeOnboarding(): Promise<AppConfig> {
  if (!isTauri) {
    demoConfig.onboardingCompleted = true;
    return demoConfig;
  }
  return invoke<AppConfig>("complete_onboarding");
}

/// Guarda o idioma escolhido em Configurações (`null` = seguir o sistema).
export async function saveLanguage(language: string | null): Promise<AppConfig> {
  if (!isTauri) {
    demoConfig.language = language;
    await delay(120);
    return demoConfig;
  }
  return invoke<AppConfig>("save_language", { language });
}

export async function clearGameArtwork(gameId: string): Promise<ScanReport> {
  if (!isTauri) {
    await delay(220);
    return demoReport();
  }
  return invoke<ScanReport>("clear_game_artwork", { gameId });
}

export async function saveMetadataSettings(metadata: MetadataConfig): Promise<ScanReport> {
  if (!isTauri) {
    demoConfig.metadata = metadata;
    await delay(180);
    return demoReport();
  }
  return invoke<ScanReport>("save_metadata_settings", { metadata });
}

export async function saveSteamSettings(steam: SteamConfig): Promise<AppConfig> {
  if (!isTauri) {
    demoConfig.steam = steam;
    await delay(180);
    return demoConfig;
  }
  return invoke<AppConfig>("save_steam_settings", { steam });
}

export async function steamShortcutStatus(): Promise<SteamStatus> {
  if (!isTauri) {
    return {
      steamFound: true,
      steamPath: "C:\\Program Files (x86)\\Steam",
      userId: "76561198000000000",
      shortcutsPath: "C:\\Program Files (x86)\\Steam\\userdata\\76561198000000000\\config\\shortcuts.vdf",
      shortcutCount: 14,
      ownedCount: demoOwnedShortcuts.length,
      steamRunning: false,
      steamUptimeSeconds: null
    };
  }
  return invoke<SteamStatus>("steam_shortcut_status");
}

export async function listSteamShortcuts(): Promise<OwnedShortcut[]> {
  if (!isTauri) return [...demoOwnedShortcuts];
  return invoke<OwnedShortcut[]>("list_steam_shortcuts");
}

export async function addGamesToSteam(
  gameIds: string[],
  downloadArtwork = false
): Promise<SteamWriteResult> {
  if (!isTauri) {
    await delay(600);
    let added = 0;
    for (const id of gameIds) {
      if (demoOwnedShortcuts.some((item) => item.gameId === id)) continue;
      const game = DEMO_GAMES.find((item) => item.id === id);
      if (!game) continue;
      demoOwnedShortcuts.push({
        appid: -Math.floor(Math.random() * 2000000000),
        appName: game.name,
        gameId: game.id,
        exe: game.executable ?? "",
        proton: game.launcher !== "steam" && game.launcher !== "manual"
      });
      added += 1;
    }
    return {
      added,
      updated: 0,
      skipped: gameIds.length - added,
      noExecutable: [],
      alreadySteam: [],
      shortcutsPath: "shortcuts.vdf (demonstração)",
      backupPath: null,
      artworkCopied: [],
      artworkDownloaded: 0,
      artworkMatches: [],
      compatibilityBackup: null
    };
  }
  return invoke<SteamWriteResult>("add_games_to_steam", { gameIds, downloadArtwork });
}

export async function removeGamesFromSteam(gameIds: string[]): Promise<SteamRemoveResult> {
  if (!isTauri) {
    const before = demoOwnedShortcuts.length;
    demoOwnedShortcuts = demoOwnedShortcuts.filter((item) => !gameIds.includes(item.gameId));
    await delay(320);
    return { removed: before - demoOwnedShortcuts.length, shortcutsPath: "shortcuts.vdf (demonstração)", backupPath: null };
  }
  return invoke<SteamRemoveResult>("remove_games_from_steam", { gameIds });
}

export async function removeOwnedSteamShortcuts(): Promise<SteamRemoveResult> {
  if (!isTauri) {
    const removed = demoOwnedShortcuts.length;
    demoOwnedShortcuts = [];
    return { removed, shortcutsPath: "shortcuts.vdf (demonstração)", backupPath: null };
  }
  return invoke<SteamRemoveResult>("remove_owned_steam_shortcuts");
}

export interface SteamRestartResult {
  wasRunning: boolean;
  opened: boolean;
}

/// Fecha e reabre a Steam para ela reler o `shortcuts.vdf`. Só roda quando o
/// usuário pede: fechar sozinho a cada atalho atrapalharia quem está
/// adicionando vários jogos seguidos.
export async function restartSteam(): Promise<SteamRestartResult> {
  if (!isTauri) {
    await delay(1200);
    return { wasRunning: true, opened: true };
  }
  return invoke<SteamRestartResult>("restart_steam");
}

const demoVersionCache = new Map<string, SaveVersion[]>();
const demoCustomLocations = new Map<string, SaveLocation[]>();

function demoSaveSeed(gameId: string): SaveLocation[] {
  const game = DEMO_GAMES.find((item) => item.id === gameId) ?? DEMO_GAMES[0];
  if (game.id === "demo-baldurs") {
    return [
      {
        id: "loc-bg3-appdata",
        label: "Larian Studios/Baldur's Gate 3",
        path: "C:\\Users\\Jony\\AppData\\Local\\Larian Studios\\Baldur's Gate 3",
        kind: "dir",
        source: "ludusavi",
        exists: true,
        selected: true,
        fileCount: 214,
        bytes: 48_234_112
      },
      {
        id: "loc-bg3-documents",
        label: "Documents/Larian Studios",
        path: "C:\\Users\\Jony\\Documents\\Larian Studios",
        kind: "dir",
        source: "ludusavi",
        exists: true,
        selected: true,
        fileCount: 18,
        bytes: 2_314_240
      }
    ];
  }
  if (game.steamAppId) {
    return [
      {
        id: `loc-${game.id}-appdata`,
        label: `${game.name}/saves`,
        path: `C:\\Users\\Jony\\AppData\\Roaming\\${game.name}\\saves`,
        kind: "dir",
        source: "ludusavi",
        exists: true,
        selected: true,
        fileCount: 34,
        bytes: 8_912_896
      }
    ];
  }
  return [
    {
      id: `loc-${game.id}-custom`,
      label: `${game.name} (pasta manual)`,
      path: `${game.installPath}\\save`,
      kind: "dir",
      source: "custom",
      exists: true,
      selected: true,
      fileCount: 7,
      bytes: 524_288
    }
  ];
}

function demoVersionsFor(gameId: string): SaveVersion[] {
  const cached = demoVersionCache.get(gameId);
  if (cached) return cached;
  const game = DEMO_GAMES.find((item) => item.id === gameId) ?? DEMO_GAMES[0];
  const now = Date.now();
  const versions: SaveVersion[] = [
    {
      id: "20260108-214512-a1b2c3",
      gameId: game.id,
      gameName: game.name,
      createdAt: new Date(now - 86_400_000).toISOString(),
      label: "Antes de enfrentar o boss",
      source: "manual",
      fileCount: 34,
      bytes: 8_912_896,
      locations: [`${game.name}/saves`]
    },
    {
      id: "20260106-101030-d4e5f6",
      gameId: game.id,
      gameName: game.name,
      createdAt: new Date(now - 3 * 86_400_000).toISOString(),
      label: "Sincronização automática",
      source: "cloud",
      fileCount: 32,
      bytes: 8_404_992,
      locations: [`${game.name}/saves`]
    }
  ];
  demoVersionCache.set(gameId, versions);
  return versions;
}

function demoSaves(gameId: string): GameSaves {
  const game = DEMO_GAMES.find((item) => item.id === gameId) ?? DEMO_GAMES[0];
  const locations = [...demoSaveSeed(game.id), ...(demoCustomLocations.get(game.id) ?? [])];
  return {
    gameId: game.id,
    gameName: game.name,
    locations,
    versions: demoVersionsFor(game.id),
    manifestStatus: "Manifesto Ludusavi: 45.312 jogos",
    manifestGame: game.name,
    manifestHint: null,
    protonPrefix: game.steamAppId ? `~/.steam/steam/steamapps/compatdata/${game.steamAppId}/pfx` : null
  };
}

export async function saveLocations(gameId: string): Promise<GameSaves> {
  if (!isTauri) {
    await delay(420);
    return demoSaves(gameId);
  }
  return invoke<GameSaves>("save_locations", { gameId });
}

export async function createSaveSnapshot(
  gameId: string,
  locationIds: string[],
  label: string
): Promise<SaveVersion> {
  if (!isTauri) {
    await delay(700);
    const report = demoSaves(gameId);
    const chosen = report.locations.filter((location) => locationIds.includes(location.id));
    const version: SaveVersion = {
      id: `${new Date().toISOString().replace(/[-:T.]/g, "").slice(0, 14)}-demo01`,
      gameId,
      gameName: report.gameName,
      createdAt: new Date().toISOString(),
      label: label.trim() || "Snapshot manual",
      source: "manual",
      fileCount: chosen.reduce((total, location) => total + location.fileCount, 0),
      bytes: chosen.reduce((total, location) => total + location.bytes, 0),
      locations: chosen.map((location) => location.label)
    };
    demoVersionsFor(gameId).unshift(version);
    return version;
  }
  return invoke<SaveVersion>("create_save_snapshot", { gameId, locationIds, label });
}

export async function saveVersionLauncher(gameId: string, versionId: string): Promise<LauncherManifest | null> {
  if (!isTauri) return null;
  return invoke<LauncherManifest | null>("save_version_launcher", { gameId, versionId });
}

export async function restoreSaveSnapshot(
  gameId: string,
  versionId: string,
  locationIds: string[]
): Promise<RestoreReport> {
  if (!isTauri) {
    await delay(800);
    const report = demoSaves(gameId);
    const version = report.versions.find((item) => item.id === versionId);
    if (!version) throw new Error("Versão não encontrada.");
    return {
      files: version.fileCount,
      bytes: version.bytes,
      versionId,
      backupVersion: null,
      launcher: null
    };
  }
  return invoke<RestoreReport>("restore_save_snapshot", { gameId, versionId, locationIds });
}

export async function deleteSaveVersion(versionId: string): Promise<void> {
  if (!isTauri) {
    await delay(280);
    for (const [gameId, versions] of demoVersionCache) {
      demoVersionCache.set(gameId, versions.filter((version) => version.id !== versionId));
    }
    return;
  }
  await invoke<void>("delete_save_version", { versionId });
}

export async function addCustomSaveLocation(
  gameId: string,
  label: string,
  path: string
): Promise<AppConfig> {
  if (!isTauri) {
    await delay(260);
    const list = demoCustomLocations.get(gameId) ?? [];
    list.push({
      id: `loc-custom-${list.length + 1}`,
      label: label.trim() || path.split(/[\\/]/).pop() || "Save personalizado",
      path,
      kind: "dir",
      source: "custom",
      exists: true,
      selected: true,
      fileCount: 5,
      bytes: 196_608
    });
    demoCustomLocations.set(gameId, list);
    return demoConfig;
  }
  return invoke<AppConfig>("add_custom_save_location", { gameId, label, path });
}

export async function removeCustomSaveLocation(gameId: string, path: string): Promise<AppConfig> {
  if (!isTauri) {
    await delay(200);
    const list = (demoCustomLocations.get(gameId) ?? []).filter((item) => item.path !== path);
    demoCustomLocations.set(gameId, list);
    return demoConfig;
  }
  return invoke<AppConfig>("remove_custom_save_location", { gameId, path });
}

export async function setSaveLocationEnabled(locationId: string, enabled: boolean): Promise<AppConfig> {
  if (!isTauri) {
    await delay(120);
    demoConfig.saves.disabledLocations = demoConfig.saves.disabledLocations.filter((id) => id !== locationId);
    if (!enabled) demoConfig.saves.disabledLocations.push(locationId);
    return demoConfig;
  }
  return invoke<AppConfig>("set_save_location_enabled", { locationId, enabled });
}

export async function ludusaviStatus(): Promise<ManifestStatus> {
  if (!isTauri) {
    return {
      available: true,
      path: "C:\\Users\\Jony\\AppData\\Local\\io.gamesync.desktop\\ludusavi\\manifest.yaml",
      gameCount: 45_312,
      updatedAt: new Date(Date.now() - 3 * 86_400_000).toISOString(),
      size: 8_734_208
    };
  }
  return invoke<ManifestStatus>("ludusavi_status");
}

export async function refreshLudusaviManifest(): Promise<ManifestStatus> {
  if (!isTauri) {
    await delay(1600);
    return ludusaviStatus();
  }
  return invoke<ManifestStatus>("refresh_ludusavi_manifest");
}

export async function saveCloudSettings(cloud: CloudConfig): Promise<AppConfig> {
  if (!isTauri) {
    await delay(260);
    demoConfig.cloud = cloud;
    return demoConfig;
  }
  return invoke<AppConfig>("save_cloud_settings", { cloud });
}

export async function connectGoogleDrive(): Promise<AppConfig> {
  if (!isTauri) {
    await delay(1600);
    demoConfig.cloud = {
      ...demoConfig.cloud,
      enabled: true,
      provider: "google-drive",
      remote: "gamesync-drive:"
    };
    return demoConfig;
  }
  return invoke<AppConfig>("connect_google_drive");
}

export async function disconnectGoogleDrive(): Promise<AppConfig> {
  if (!isTauri) {
    await delay(320);
    demoConfig.cloud = {
      ...demoConfig.cloud,
      enabled: false,
      provider: "rclone",
      remote: null,
      autoSync: false
    };
    return demoConfig;
  }
  return invoke<AppConfig>("disconnect_google_drive");
}

function demoCloudStatus(gameId?: string | null): CloudStatus {
  const versions = gameId
    ? demoVersionsFor(gameId).map((version) => ({ id: version.id, size: version.bytes }))
    : [];
  return {
    available: true,
    binary: "C:\\Program Files\\rclone\\rclone.exe",
    version: "rclone v1.70.3",
    remote: demoConfig.cloud.remote ?? "gdrive:",
    configured: true,
    message: "Pronto para sincronizar.",
    versions,
    latestLocal: versions[0]?.id ?? null,
    conflict: false
  };
}

export async function cloudStatus(gameId?: string | null): Promise<CloudStatus> {
  if (!isTauri) {
    await delay(480);
    return demoCloudStatus(gameId);
  }
  return invoke<CloudStatus>("cloud_status", { gameId: gameId ?? null });
}

export async function cloudSyncGame(gameId: string, versionId: string, force = false): Promise<CloudStatus> {
  if (!isTauri) {
    await delay(1100);
    const status = demoCloudStatus(gameId);
    if (!status.versions.some((version) => version.id === versionId)) {
      status.versions.unshift({ id: versionId, size: 8_912_896 });
    }
    return status;
  }
  return invoke<CloudStatus>("cloud_sync_game", { gameId, versionId, force });
}

export async function cloudDownloadVersion(gameId: string, versionId: string): Promise<string> {
  if (!isTauri) {
    await delay(900);
    return versionId;
  }
  return invoke<string>("cloud_download_version", { gameId, versionId });
}

export async function cloudCredentialsStatus(): Promise<CloudCredentialsStatus> {
  if (!isTauri) {
    return { configured: true, source: "Cofre do sistema", hint: "demonstração" };
  }
  return invoke<CloudCredentialsStatus>("cloud_credentials_status");
}

export async function setCloudCredentials(credentials: string): Promise<CloudCredentialsStatus> {
  if (!isTauri) {
    await delay(320);
    return { configured: true, source: "Cofre do sistema", hint: "demonstração" };
  }
  return invoke<CloudCredentialsStatus>("set_cloud_credentials", { credentials });
}

export async function removeCloudCredentials(): Promise<CloudCredentialsStatus> {
  if (!isTauri) {
    await delay(220);
    return { configured: false, source: null, hint: "demonstração" };
  }
  return invoke<CloudCredentialsStatus>("remove_cloud_credentials");
}

export async function cloudConfigPush(): Promise<ConfigSyncReport> {
  if (!isTauri) {
    await delay(420);
    return {
      uploaded: true,
      applied: false,
      remoteUpdatedAt: new Date().toISOString(),
      localUpdatedAt: new Date().toISOString(),
      message: "Configuração enviada para o Drive (demonstração)."
    };
  }
  return invoke<ConfigSyncReport>("cloud_config_push");
}

export async function cloudConfigPull(): Promise<ConfigPullResult> {
  if (!isTauri) {
    await delay(420);
    return {
      applied: false,
      message: "A configuração local já é a mais nova (demonstração).",
      config: demoConfig
    };
  }
  return invoke<ConfigPullResult>("cloud_config_pull");
}

export async function cloudBackupAll(): Promise<BackupAllReport> {
  if (!isTauri) {
    await delay(2400);
    return {
      games: 6,
      snapshots: 4,
      uploaded: 4,
      files: 812,
      bytes: 46_137_344,
      skipped: ["Portal 2", "Hades"],
      failures: [],
      cloudReady: true
    };
  }
  return invoke<BackupAllReport>("cloud_backup_all");
}


export async function pickSaveFolder(): Promise<string | null> {
  if (!isTauri) return null;
  const { open } = await import("@tauri-apps/plugin-dialog");
  const selection = await open({
    directory: true,
    multiple: false,
    title: "Escolha a pasta de saves"
  });
  if (!selection) return null;
  return Array.isArray(selection) ? selection[0] ?? null : selection;
}


export async function pickArchiveDestination(defaultName: string): Promise<string | null> {
  if (!isTauri) return `GameSync-demo/${defaultName}`;
  const { save } = await import("@tauri-apps/plugin-dialog");
  return save({
    defaultPath: defaultName,
    filters: [{ name: "Backup GameSync", extensions: ["zip"] }]
  });
}

export async function pickArchiveFile(): Promise<string | null> {
  if (!isTauri) return "GameSync-2026-01-09.zip";
  const { open } = await import("@tauri-apps/plugin-dialog");
  const selection = await open({
    multiple: false,
    directory: false,
    title: "Escolha um backup do GameSync",
    filters: [{ name: "Backup GameSync", extensions: ["zip"] }]
  });
  if (!selection) return null;
  return Array.isArray(selection) ? selection[0] ?? null : selection;
}

export async function exportSaveArchive(
  gameIds: string[],
  destination: string,
  password: string | null
): Promise<ArchiveExportReport> {
  if (!isTauri) {
    await delay(1200);
    return {
      path: destination,
      games: gameIds.length,
      locations: gameIds.length * 2,
      files: gameIds.length * 24,
      bytes: gameIds.length * 6_291_456,
      encrypted: Boolean(password)
    };
  }
  return invoke<ArchiveExportReport>("export_save_archive", { gameIds, destination, password });
}

export async function inspectSaveArchive(path: string, password: string | null): Promise<ArchivePreview> {
  if (!isTauri) {
    await delay(750);
    if (password && password !== "gamesync") {
      throw new Error("Senha incorreta ou ausente para este backup.");
    }
    return {
      path,
      createdAt: new Date(Date.now() - 4 * 86_400_000).toISOString(),
      encrypted: true,
      games: [
        {
          id: "demo-baldurs",
          name: "Baldur's Gate 3",
          launcher: "Steam",
          installed: true,
          locations: [
            {
              key: "demo-baldurs::loc-bg3-appdata",
              id: "loc-bg3-appdata",
              label: "Larian Studios/Baldur's Gate 3",
              originalPath: "C:\\Users\\Jony\\AppData\\Local\\Larian Studios\\Baldur's Gate 3",
              targetPath: "C:\\Users\\Jony\\AppData\\Local\\Larian Studios\\Baldur's Gate 3",
              fileCount: 214,
              bytes: 48_234_112
            }
          ]
        },
        {
          id: "demo-hades",
          name: "Hades",
          launcher: "Epic Games",
          installed: true,
          locations: [
            {
              key: "demo-hades::loc-hades",
              id: "loc-hades",
              label: "Hades/saves",
              originalPath: "C:\\Users\\Jony\\Documents\\Hades",
              targetPath: "C:\\Users\\Jony\\Documents\\Hades",
              fileCount: 34,
              bytes: 8_912_896
            }
          ]
        }
      ]
    };
  }
  return invoke<ArchivePreview>("inspect_save_archive", { path, password });
}

export async function importSaveArchive(
  path: string,
  password: string | null,
  entryKeys: string[]
): Promise<ArchiveImportReport> {
  if (!isTauri) {
    await delay(1200);
    return {
      games: 1,
      locations: entryKeys.length,
      files: entryKeys.length * 34,
      bytes: entryKeys.length * 8_912_896,
      backups: ["20260109-120000-demo"]
    };
  }
  return invoke<ArchiveImportReport>("import_save_archive", { path, password, entryKeys });
}


export async function savesOverview(): Promise<SavesOverviewEntry[]> {
  if (!isTauri) {
    await delay(450);
    return [
      { gameId: "demo-baldurs", locations: 2, files: 248, versions: 3, latestVersion: "20260109-120000-demo" },
      { gameId: "demo-hades", locations: 1, files: 34, versions: 1, latestVersion: "20260108-150000-demo" },
      { gameId: "demo-stardew", locations: 1, files: 4, versions: 0, latestVersion: null }
    ];
  }
  return invoke<SavesOverviewEntry[]>("saves_overview");
}

