export type LauncherId =
  | "steam"
  | "epic"
  | "gog"
  | "ea"
  | "ubisoft"
  | "rockstar"
  | "xbox"
  | "battlenet"
  | "heroic"
  | "legendary"
  | "itch"
  | "manual";

export type ArtworkKind = "grid" | "hero" | "logo" | "icon";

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
  sgdbGameId: number | null;
  localCover: string | null;
  localHero: string | null;
  localLogo: string | null;
  localIcon: string | null;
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

export interface FolderScanCandidate {
  path: string;
  name: string;
  executable: string;
  kind: string;
}

export interface FolderScanReport {
  root: string;
  games: FolderScanCandidate[];
  scannedDirectories: number;
  truncated: boolean;
}

export interface ArtworkFilters {
  dimensions: string[];
  styles: string[];
  mimes: string[];
  nsfw: boolean;
  humor: boolean;
  epilepsy: boolean;
}

export interface GameArtwork {
  sgdbGameId: number | null;
  grid: string | null;
  hero: string | null;
  logo: string | null;
  icon: string | null;
  selected: Record<string, string>;
  source: string | null;
  updatedAt: string | null;
}

export interface MetadataConfig {
  hiddenGames: string[];
  autoApplyBest: boolean;
  grid: ArtworkFilters;
  hero: ArtworkFilters;
  logo: ArtworkFilters;
  icon: ArtworkFilters;
  customArtwork: Record<string, GameArtwork>;
}

export interface SteamConfig {
  steamPath: string | null;
  userId: string | null;
  protonEnabled: boolean;
  protonTool: string;
  copyArtwork: boolean;
  backupBeforeWrite: boolean;
}

export interface CustomSaveLocation {
  id: string;
  label: string;
  path: string;
  kind: string;
}

export interface SavesConfig {
  ludusaviManifest: string | null;
  customLocations: Record<string, CustomSaveLocation[]>;
  disabledLocations: string[];
  backupBeforeRestore: boolean;
}

export interface CloudConfig {
  enabled: boolean;
  provider: string;
  remote: string | null;
  folder: string;
  rclonePath: string | null;
  remoteConfigPath: string | null;
  keepVersions: number;
  autoSync: boolean;
  /** Guarda o config.json no Drive e busca a versão de lá ao iniciar. */
  configSync: boolean;
}

export interface ArchiveConfig {
  backupDirectory: string | null;
}

export interface AppConfig {
  schemaVersion: number;
  manualFolders: string[];
  metadata: MetadataConfig;
  steam: SteamConfig;
  saves: SavesConfig;
  cloud: CloudConfig;
  archive: ArchiveConfig;
  onboardingCompleted: boolean;
  /** Idioma escolhido ("pt-BR", "en" ou "es"); `null` = o do sistema. */
  language?: string | null;
  updatedAt?: string | null;
}

export interface ConfigSyncReport {
  uploaded: boolean;
  applied: boolean;
  remoteUpdatedAt: string | null;
  localUpdatedAt: string | null;
  message: string;
}

export interface ConfigPullResult {
  applied: boolean;
  message: string;
  config: AppConfig;
}

export interface BackupAllReport {
  games: number;
  snapshots: number;
  uploaded: number;
  files: number;
  bytes: number;
  skipped: string[];
  failures: string[];
  cloudReady: boolean;
}

export interface SteamGridDbStatus {
  configured: boolean;
  hint: string | null;
}

export interface SteamGridDbGame {
  id: number;
  name: string;
  releaseDate: number | null;
  verified: boolean;
  types: string[];
  steamAppId: number | null;
}

export interface ArtworkAsset {
  id: number;
  url: string;
  thumb: string;
  /** Endereço original na web quando a imagem já foi baixada para o cache. */
  sourceUrl?: string;
  width: number;
  height: number;
  style: string;
  mime: string;
  author: string;
  score: number;
  upvotes: number;
  downvotes: number;
  nsfw: boolean;
  humor: boolean;
  epilepsy: boolean;
  language: string;
}

export interface ArtworkSourceMatch {
  source: "SteamGridDB" | "Steam" | "GOG" | "Wikipedia";
  externalId: string;
  name: string;
  subtitle: string | null;
  thumb: string | null;
  verified: boolean;
}

export interface ArtworkGallery {
  sgdbGameId: number;
  gameName: string;
  steamAppId: number | null;
  grid: ArtworkAsset[];
  hero: ArtworkAsset[];
  logo: ArtworkAsset[];
  icon: ArtworkAsset[];
}

export interface ArtworkSelection {
  assetType: ArtworkKind;
  imageId: number;
  url: string;
}

export interface AppliedArtwork {
  sgdbGameId: number;
  artwork: GameArtwork;
}

export interface BulkArtworkReport {
  total: number;
  downloaded: number;
  skipped: number;
  failed: number;
  errors: string[];
  report: ScanReport;
}

export interface AutoArtworkReport {
  gameId: string;
  source: string;
  matchName: string;
  steamAppId: number | null;
  sgdbGameId: number | null;
  applied: ArtworkKind[];
  artwork: GameArtwork;
}

export interface SteamStatus {
  steamFound: boolean;
  steamPath: string | null;
  userId: string | null;
  shortcutsPath: string | null;
  shortcutCount: number;
  ownedCount: number;
  /** A Steam está aberta: ela só lê os atalhos ao iniciar. */
  steamRunning: boolean;
  steamUptimeSeconds: number | null;
}

export interface OwnedShortcut {
  appid: number;
  appName: string;
  gameId: string;
  exe: string;
  proton: boolean;
}

export interface SteamWriteResult {
  added: number;
  updated: number;
  skipped: number;
  noExecutable: string[];
  alreadySteam: string[];
  shortcutsPath: string;
  backupPath: string | null;
  artworkCopied: string[];
  artworkDownloaded: number;
  artworkMatches: string[];
  compatibilityBackup: string | null;
}

export interface SteamRemoveResult {
  removed: number;
  shortcutsPath: string;
  backupPath: string | null;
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
  { id: "rockstar", label: "Rockstar Games", short: "RS", color: "#ffb45e" },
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

export function emptyArtworkFilters(): ArtworkFilters {
  return {
    dimensions: [],
    styles: [],
    mimes: ["image/png", "image/jpeg", "image/webp"],
    nsfw: false,
    humor: false,
    epilepsy: false
  };
}

export function defaultConfig(): AppConfig {
  return {
    schemaVersion: 3,
    manualFolders: [],
    metadata: {
      autoApplyBest: false,
      hiddenGames: [],
      grid: { ...emptyArtworkFilters(), dimensions: ["600x900"], styles: ["alternate", "no_logo", "material", "blur"] },
      hero: { ...emptyArtworkFilters(), dimensions: ["1920x620"], styles: ["alternate", "blur", "material"] },
      logo: { ...emptyArtworkFilters(), dimensions: ["1600x620"] },
      icon: { ...emptyArtworkFilters(), dimensions: ["512x512", "256x256"] },
      customArtwork: {}
    },
    steam: {
      steamPath: null,
      userId: null,
      protonEnabled: true,
      protonTool: "proton_experimental",
      copyArtwork: true,
      backupBeforeWrite: true
    },
    saves: { ludusaviManifest: null, customLocations: {}, disabledLocations: [], backupBeforeRestore: true },
    cloud: {
      enabled: false,
      provider: "webdav",
      remote: null,
      folder: "GameSync",
      rclonePath: null,
      remoteConfigPath: null,
      keepVersions: 5,
      autoSync: false,
      configSync: false
    },
    archive: { backupDirectory: null },
    onboardingCompleted: false,
    language: null
  };
}

export interface SaveLocation {
  id: string;
  label: string;
  path: string;
  kind: "file" | "dir";
  source: "ludusavi" | "custom";
  exists: boolean;
  selected: boolean;
  fileCount: number;
  bytes: number;
}

export interface SaveVersion {
  id: string;
  gameId: string;
  gameName: string;
  createdAt: string;
  label: string;
  source: string;
  fileCount: number;
  bytes: number;
  locations: string[];
}

export interface GameSaves {
  gameId: string;
  gameName: string;
  locations: SaveLocation[];
  versions: SaveVersion[];
  manifestStatus: string;
  manifestGame: string | null;
  manifestHint: string | null;
  protonPrefix: string | null;
}

export interface LauncherOutcome {
  launcher: string;
  shortcutRestored: boolean;
  notes: string[];
  fixed: string[];
}

export interface RestoreReport {
  files: number;
  bytes: number;
  versionId: string;
  backupVersion: SaveVersion | null;
  /** Dados do launcher reaplicados nesta máquina, quando houve mudança. */
  launcher: LauncherOutcome | null;
}

export interface SteamShortcutState {
  shortcutAppId: number | null;
  steamAppId: number | null;
  appName: string;
  executable: string | null;
  launchOptions: string;
  proton: boolean;
}

export interface LauncherManifest {
  schemaVersion: number;
  launcher: string;
  launcherLabel: string;
  externalId: string | null;
  steamAppId: number | null;
  installPath: string | null;
  executable: string | null;
  appName: string;
  steam: SteamShortcutState | null;
  extra: Record<string, string>;
}

export interface ManifestStatus {
  available: boolean;
  path: string;
  gameCount: number;
  updatedAt: string | null;
  size: number;
}

export interface CloudVersion {
  id: string;
  size: number | null;
}

export interface CloudStatus {
  available: boolean;
  binary: string | null;
  version: string | null;
  remote: string | null;
  configured: boolean;
  message: string;
  versions: CloudVersion[];
  latestLocal: string | null;
  conflict: boolean;
}

export interface CloudCredentialsStatus {
  configured: boolean;
  source: string | null;
  hint: string;
}


export interface SavesOverviewEntry {
  gameId: string;
  locations: number;
  files: number;
  versions: number;
  latestVersion: string | null;
}

export interface ArchiveFilePreview {
  relative: string;
  size: number;
}

export interface ArchiveLocationPreview {
  key: string;
  id: string;
  label: string;
  originalPath: string;
  targetPath: string | null;
  fileCount: number;
  bytes: number;
}

export interface ArchiveGamePreview {
  id: string;
  name: string;
  launcher: string;
  installed: boolean;
  locations: ArchiveLocationPreview[];
}

export interface ArchivePreview {
  path: string;
  createdAt: string;
  encrypted: boolean;
  games: ArchiveGamePreview[];
}

export interface ArchiveExportReport {
  path: string;
  games: number;
  locations: number;
  files: number;
  bytes: number;
  encrypted: boolean;
}

export interface ArchiveImportReport {
  games: number;
  locations: number;
  files: number;
  bytes: number;
  backups: string[];
}

