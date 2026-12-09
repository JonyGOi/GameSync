import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import type {
  AppConfig,
  AppliedArtwork,
  ArtworkAsset,
  ArtworkGallery,
  ArtworkKind,
  ArtworkSelection,
  Game,
  MetadataConfig,
  OwnedShortcut,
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
      ownedCount: demoOwnedShortcuts.length
    };
  }
  return invoke<SteamStatus>("steam_shortcut_status");
}

export async function listSteamShortcuts(): Promise<OwnedShortcut[]> {
  if (!isTauri) return [...demoOwnedShortcuts];
  return invoke<OwnedShortcut[]>("list_steam_shortcuts");
}

export async function addGamesToSteam(gameIds: string[]): Promise<SteamWriteResult> {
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
      shortcutsPath: "shortcuts.vdf (demonstração)",
      backupPath: null,
      artworkCopied: [],
      compatibilityBackup: null
    };
  }
  return invoke<SteamWriteResult>("add_games_to_steam", { gameIds });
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
