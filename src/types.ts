export type LauncherId =
  | "steam"
  | "epic"
  | "gog"
  | "ea"
  | "ubisoft"
  | "xbox"
  | "battlenet"
  | "heroic"
  | "legendary"
  | "itch"
  | "manual";

export interface Game {
  id: string;
  name: string;
  launcher: LauncherId;
  launcherLabel: string;
  installPath: string;
  coverUrl: string | null;
  executable: string | null;
  externalId: string | null;
  steamAppId: number | null;
  manual: boolean;
}

export interface ScanWarning {
  launcher: LauncherId | null;
  message: string;
}

export interface ScanReport {
  games: Game[];
  warnings: ScanWarning[];
  scannedAt: string;
  manualFolders: string[];
}

export interface AppConfig {
  schemaVersion: number;
  manualFolders: string[];
}

export interface LauncherInfo {
  id: LauncherId;
  label: string;
  short: string;
  color: string;
}

export const LAUNCHERS: LauncherInfo[] = [
  { id: "steam", label: "Steam", short: "ST", color: "#7fb9ff" },
  { id: "epic", label: "Epic Games", short: "EP", color: "#d6d9e4" },
  { id: "gog", label: "GOG", short: "GOG", color: "#c39bff" },
  { id: "ea", label: "EA App", short: "EA", color: "#ff8a72" },
  { id: "ubisoft", label: "Ubisoft Connect", short: "UB", color: "#78b7ff" },
  { id: "xbox", label: "Xbox / Game Pass", short: "XB", color: "#8ee66f" },
  { id: "battlenet", label: "Battle.net", short: "BN", color: "#6ec9ff" },
  { id: "heroic", label: "Heroic", short: "HR", color: "#ffce70" },
  { id: "legendary", label: "Legendary", short: "LG", color: "#f0aa7a" },
  { id: "itch", label: "itch.io", short: "IT", color: "#ff7f9f" },
  { id: "manual", label: "Pasta manual", short: "+", color: "#b8f35a" }
];

export function launcherInfo(id: LauncherId): LauncherInfo {
  return (
    LAUNCHERS.find((launcher) => launcher.id === id) ?? {
      id: "manual",
      label: id,
      short: "?",
      color: "#b8f35a"
    }
  );
}
