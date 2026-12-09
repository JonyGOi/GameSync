import { invoke } from "@tauri-apps/api/core";
import type { AppConfig, Game, ScanReport } from "../types";

export const isTauri =
  typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

const DEMO_GAMES: Game[] = [
  {
    id: "demo-portal-2",
    name: "Portal 2",
    launcher: "steam",
    launcherLabel: "Steam",
    installPath: "C:\\Program Files (x86)\\Steam\\steamapps\\common\\Portal 2",
    coverUrl: "https://cdn.cloudflare.steamstatic.com/steam/apps/620/library_600x900.jpg",
    executable: null,
    externalId: "620",
    steamAppId: 620,
    manual: false
  },
  {
    id: "demo-cyberpunk",
    name: "Cyberpunk 2077",
    launcher: "gog",
    launcherLabel: "GOG",
    installPath: "D:\\Games\\Cyberpunk 2077",
    coverUrl: "https://cdn.cloudflare.steamstatic.com/steam/apps/1091500/library_600x900.jpg",
    executable: "bin\\x64\\Cyberpunk2077.exe",
    externalId: "1423049311",
    steamAppId: null,
    manual: false
  },
  {
    id: "demo-hades",
    name: "Hades",
    launcher: "epic",
    launcherLabel: "Epic Games",
    installPath: "C:\\Program Files\\Epic Games\\Hades",
    coverUrl: "https://cdn.cloudflare.steamstatic.com/steam/apps/1145360/library_600x900.jpg",
    executable: "Hades.exe",
    externalId: "Pursuit",
    steamAppId: null,
    manual: false
  },
  {
    id: "demo-hollow-knight",
    name: "Hollow Knight",
    launcher: "steam",
    launcherLabel: "Steam",
    installPath: "C:\\Program Files (x86)\\Steam\\steamapps\\common\\Hollow Knight",
    coverUrl: "https://cdn.cloudflare.steamstatic.com/steam/apps/367520/library_600x900.jpg",
    executable: null,
    externalId: "367520",
    steamAppId: 367520,
    manual: false
  },
  {
    id: "demo-witcher",
    name: "The Witcher 3: Wild Hunt",
    launcher: "heroic",
    launcherLabel: "Heroic",
    installPath: "/home/jony/Games/Heroic/The Witcher 3",
    coverUrl: "https://cdn.cloudflare.steamstatic.com/steam/apps/292030/library_600x900.jpg",
    executable: "bin/x64/witcher3.exe",
    externalId: "1207658924",
    steamAppId: null,
    manual: false
  },
  {
    id: "demo-control",
    name: "Control Ultimate Edition",
    launcher: "legendary",
    launcherLabel: "Legendary",
    installPath: "/home/jony/Games/Control",
    coverUrl: "https://cdn.cloudflare.steamstatic.com/steam/apps/870780/library_600x900.jpg",
    executable: "Control.exe",
    externalId: "Control",
    steamAppId: null,
    manual: false
  },
  {
    id: "demo-alan-wake",
    name: "Alan Wake 2",
    launcher: "epic",
    launcherLabel: "Epic Games",
    installPath: "D:\\Epic\\AlanWake2",
    coverUrl: null,
    executable: "AlanWake2.exe",
    externalId: "Ginger",
    steamAppId: null,
    manual: false
  },
  {
    id: "demo-overwatch",
    name: "Overwatch 2",
    launcher: "battlenet",
    launcherLabel: "Battle.net",
    installPath: "C:\\Program Files (x86)\\Overwatch",
    coverUrl: null,
    executable: "Overwatch.exe",
    externalId: "Pro",
    steamAppId: null,
    manual: false
  },
  {
    id: "demo-stardew",
    name: "Stardew Valley",
    launcher: "steam",
    launcherLabel: "Steam",
    installPath: "C:\\Program Files (x86)\\Steam\\steamapps\\common\\Stardew Valley",
    coverUrl: "https://cdn.cloudflare.steamstatic.com/steam/apps/413150/library_600x900.jpg",
    executable: null,
    externalId: "413150",
    steamAppId: 413150,
    manual: false
  },
  {
    id: "demo-celeste",
    name: "Celeste",
    launcher: "itch",
    launcherLabel: "itch.io",
    installPath: "C:\\Users\\jony\\AppData\\Roaming\\itch\\apps\\celeste",
    coverUrl: null,
    executable: "Celeste.exe",
    externalId: "celeste",
    steamAppId: null,
    manual: false
  },
  {
    id: "demo-indie",
    name: "Animal Well",
    launcher: "manual",
    launcherLabel: "Pasta manual",
    installPath: "D:\\Indies\\Animal Well",
    coverUrl: null,
    executable: "AnimalWell.exe",
    externalId: null,
    steamAppId: null,
    manual: true
  }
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
    return { schemaVersion: 1, manualFolders: [...demoManualFolders] };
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
