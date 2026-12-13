import { useEffect, useMemo, useState, type CSSProperties } from "react";
import packageInfo from "../package.json";
import { listen } from "@tauri-apps/api/event";
import {
  AlertTriangle,
  ArrowRight,
  CheckCircle2,
  Clock3,
  Download,
  FileArchive,
  Folder,
  FolderPlus,
  Gamepad2,
  Images,
  Layers3,
  LoaderCircle,
  RefreshCw,
  Search,
  SlidersHorizontal,
  Sparkles,
  Upload,
  X
} from "lucide-react";
import { Sidebar, type Page } from "./components/Sidebar";
import { GameCard } from "./components/GameCard";
import { GameDetails } from "./components/GameDetails";
import { WarningsDialog } from "./components/WarningsDialog";
import { EmptyState } from "./components/EmptyState";
import { SettingsPage } from "./components/SettingsPage";
import { ArtworkPicker } from "./components/ArtworkPicker";
import { SteamPage } from "./components/SteamPage";
import { SteamRestartBanner } from "./components/SteamRestartBanner";
import { t, useI18n } from "./lib/i18n";
import { SaveManager } from "./components/SaveManager";
import { ArchiveExportDialog, ArchiveImportDialog } from "./components/ArchiveDialog";
import { FolderScanDialog } from "./components/FolderScanDialog";
import { Onboarding } from "./components/Onboarding";
import {
  addGamesToSteam,
  autoApplyAllCovers,
  autoApplyArtwork,
  addManualFolders,
  clearGameArtwork,
  clearHiddenGames,
  getConfig,
  isTauri,
  listSteamShortcuts,
  pickArchiveFile,
  pickFolders,
  removeGamesFromSteam,
  removeManualFolder,
  removeOwnedSteamShortcuts,
  savesOverview,
  scanGames,
  setGameHidden,
  steamGridDbStatus,
  steamShortcutStatus
} from "./lib/api";
import { formatRelativeDate } from "./lib/format";
import {
  LAUNCHERS,
  launcherInfo,
  type AppConfig,
  type Game,
  type LauncherId,
  type OwnedShortcut,
  type ScanReport,
  type SteamGridDbStatus,
  type SteamStatus
} from "./types";

type SortMode = "name" | "launcher" | "recent";
type ToastKind = "success" | "error" | "info";

interface ArtworkProgress {
  current: number;
  total: number;
  game: string;
}

interface ToastMessage {
  id: number;
  kind: ToastKind;
  title: string;
  description?: string;
}

function normalizeSearch(value: string): string {
  return value
    .toLocaleLowerCase("pt-BR")
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "");
}

function errorMessage(error: unknown): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  return t("common.unknownError");
}

export default function App() {
  const { t } = useI18n();
  const [page, setPage] = useState<Page>("library");
  const [report, setReport] = useState<ScanReport | null>(null);
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [search, setSearch] = useState("");
  const [launcherFilter, setLauncherFilter] = useState<"all" | LauncherId>("all");
  const [steamOnly, setSteamOnly] = useState(false);
  const [saveOnly, setSaveOnly] = useState(false);
  const [saveOverviewIds, setSaveOverviewIds] = useState<Set<string> | null>(null);
  const [overviewLoading, setOverviewLoading] = useState(false);
  const [sort, setSort] = useState<SortMode>("name");
  const [selectedGame, setSelectedGame] = useState<Game | null>(null);
  const [warningsOpen, setWarningsOpen] = useState(false);
  const [toast, setToast] = useState<ToastMessage | null>(null);
  const [artworkGame, setArtworkGame] = useState<Game | null>(null);
  const [savesGame, setSavesGame] = useState<Game | null>(null);
  const [gridStatus, setGridStatus] = useState<SteamGridDbStatus | null>(null);
  const [steamStatus, setSteamStatus] = useState<SteamStatus | null>(null);
  const [shortcuts, setShortcuts] = useState<OwnedShortcut[]>([]);
  const [integrationBusy, setIntegrationBusy] = useState(false);
  // Qual ação de atalho está rodando, para mostrar o giro no botão.
  const [steamBusy, setSteamBusy] = useState<"add" | "remove" | null>(null);
  // Quando um atalho foi gravado e a Steam ainda não foi reiniciada. Guarda o
  // horário para o aviso do canto aparecer só quando há algo a carregar.
  const [steamPendingSince, setSteamPendingSince] = useState<number | null>(null);
  const [selectedIds, setSelectedIds] = useState<Set<string>>(new Set());
  const [archiveExportOpen, setArchiveExportOpen] = useState(false);
  const [archiveImportPath, setArchiveImportPath] = useState<string | null>(null);
  const [folderScanOpen, setFolderScanOpen] = useState(false);
  const [onboardingOpen, setOnboardingOpen] = useState(false);
  const [settingsFocus, setSettingsFocus] = useState(0);
  const [bulkArtworkBusy, setBulkArtworkBusy] = useState(false);
  const [artworkProgress, setArtworkProgress] = useState<ArtworkProgress | null>(null);
  useEffect(() => {
    void loadLibrary(true);
  }, []);

  useEffect(() => {
    if (!isTauri) return;
    let active = true;
    let unlisten: (() => void) | undefined;
    void listen<ArtworkProgress>("artwork-bulk-progress", (event) => {
      setArtworkProgress(event.payload);
    }).then((stop) => {
      if (active) unlisten = stop;
      else stop();
    });
    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

  // O backend busca a configuração no Drive ao abrir; quando ela chega, a tela
  // recarrega os ajustes e a biblioteca.
  useEffect(() => {
    if (!isTauri) return;
    let active = true;
    let unlisten: (() => void) | undefined;
    void listen<string>("config-synced", () => {
      void (async () => {
        try {
          const nextConfig = await getConfig();
          if (!active) return;
          setConfig(nextConfig);
          await loadLibrary();
          pushToast(
            "info",
            t("app.configSynced.title"),
            t("app.configSynced.body")
          );
        } catch {
          /* sem configuração nova: segue com a local */
        }
      })();
    }).then((stop) => {
      if (active) unlisten = stop;
      else stop();
    });
    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

  useEffect(() => {
    if (!toast) return;
    const timeout = window.setTimeout(() => setToast(null), 4200);
    return () => window.clearTimeout(timeout);
  }, [toast]);

  async function loadLibrary(initial = false) {
    if (initial) setLoading(true);
    else setBusy(true);
    setError(null);
    try {
      const nextReport = await scanGames();
      setReport(nextReport);
      try {
        const nextConfig = await getConfig();
        setConfig(nextConfig);
        if (!nextConfig.onboardingCompleted) setOnboardingOpen(true);
      } catch {
        setConfig(null);
      }
      await loadIntegrations();
      if (!initial) {
        pushToast(
          "success",
          t("app.libraryUpdated.title"),
          t(
            nextReport.games.length === 1 ? "app.libraryUpdated.body_one" : "app.libraryUpdated.body_other",
            { count: nextReport.games.length }
          )
        );
      }
    } catch (reason) {
      const message = errorMessage(reason);
      setError(message);
      if (!initial) pushToast("error", t("app.scanError.title"), message);
    } finally {
      setLoading(false);
      setBusy(false);
    }
  }

  function pushToast(kind: ToastKind, title: string, description?: string) {
    setToast({ id: Date.now(), kind, title, description });
  }

  async function loadIntegrations() {
    try {
      setGridStatus(await steamGridDbStatus());
    } catch {
      setGridStatus({ configured: false, hint: null });
    }
    try {
      const status = await steamShortcutStatus();
      setSteamStatus(status);
      setShortcuts(status.steamFound ? await listSteamShortcuts() : []);
    } catch {
      setSteamStatus(null);
      setShortcuts([]);
    }
  }

  function toggleSelection(game: Game) {
    setSelectedIds((current) => {
      const next = new Set(current);
      if (next.has(game.id)) next.delete(game.id);
      else next.add(game.id);
      return next;
    });
  }

  async function toggleSaveFilter() {
    setSaveOnly((current) => !current);
    if (saveOverviewIds || overviewLoading) return;
    setOverviewLoading(true);
    try {
      const entries = await savesOverview();
      setSaveOverviewIds(new Set(entries.map((entry) => entry.gameId)));
    } catch (reason) {
      pushToast("error", t("app.savesCheckError.title"), errorMessage(reason));
    } finally {
      setOverviewLoading(false);
    }
  }

  async function openArchiveImport() {
    const path = await pickArchiveFile();
    if (path) setArchiveImportPath(path);
  }

  async function refreshLibrary() {
    try {
      const nextReport = await scanGames();
      setReport(nextReport);
      setConfig(await getConfig());
    } catch (reason) {
      pushToast("error", t("app.updateError.title"), errorMessage(reason));
    }
  }

  async function addToSteam(game: Game) {
    setIntegrationBusy(true);
    setSteamBusy("add");
    try {
      // Só o atalho aqui: é rápido. As artes vão em seguida, sem travar o botão.
      const result = await addGamesToSteam([game.id], false);
      setShortcuts(await listSteamShortcuts());
      const steamInfo = await steamShortcutStatus();
      setSteamStatus(steamInfo);
      await refreshLibrary();
      if (result.added + result.updated === 0) {
        // Nada foi gravado: explicar o motivo em vez de dizer que deu certo.
        pushToast(
          "info",
          t("app.steamNone.title"),
          result.noExecutable.length > 0
            ? t("app.steamNone.noExecutable", { list: result.noExecutable.join(", ") })
            : result.alreadySteam.length > 0
              ? t("app.steamNone.already")
              : t("app.steamNone.body")
        );
        return;
      }
      const gravado = result.backupPath
        ? t("app.shortcutSaved.bodyWithBackup", { name: game.name })
        : t("app.shortcutSaved.body", { name: game.name });
      // Com a Steam aberta o arquivo é gravado, mas ela só relê ao iniciar.
      // O aviso vermelho do canto assume daqui, porque fica na tela: um toast
      // que some em 4 s não é visto por quem está adicionando vários jogos.
      if (steamInfo.steamRunning) {
        setSteamPendingSince(Date.now());
        pushToast("success", t("app.shortcutSaved.title"), gravado);
      } else {
        pushToast("success", t("app.shortcutCreated.title"), gravado);
      }
      // Artes agora que o atalho já está gravado: se a internet falhar, o
      // atalho continua funcionando e o usuário é avisado.
      void addGamesToSteam([game.id], true)
        .then((baixado) => {
          if (baixado.artworkDownloaded === 0) return;
          void refreshLibrary();
          pushToast(
            "success",
            t("app.artworkSent.title"),
            t("app.artworkSent.body", { name: game.name })
          );
        })
        .catch(() => undefined);
    } catch (reason) {
      pushToast("error", t("app.shortcutError.title"), errorMessage(reason));
    } finally {
      setSteamBusy(null);
      setIntegrationBusy(false);
    }
  }

  async function downloadArtwork(game: Game) {
    setIntegrationBusy(true);
    try {
      const report = await autoApplyArtwork(game.id);
      await refreshLibrary();
      pushToast(
        "success",
        report.applied.length > 0 ? t("app.artworkApplied.title") : t("app.artworkComplete.title"),
        report.applied.length > 0
          ? `${game.name}: ${report.applied.join(", ")} · fonte ${report.source} (${report.matchName}).`
          : `${game.name} já está com as artes disponíveis aplicadas na Steam.`
      );
    } catch (reason) {
      pushToast("error", t("app.artworkError.title"), errorMessage(reason));
    } finally {
      setIntegrationBusy(false);
    }
  }


  async function downloadAllCovers() {
    setBulkArtworkBusy(true);
    setArtworkProgress({ current: 0, total: 0, game: t("app.bulkPreparing") });
    try {
      const result = await autoApplyAllCovers();
      setReport(result.report);
      const description =
        result.total === 0
          ? t("app.bulkDone.allHad", { count: result.skipped })
          : t("app.bulkDone.downloaded", { count: result.downloaded, total: result.total }) +
            (result.failed > 0 ? ` ${t("app.bulkDone.failed", { count: result.failed })}` : "");
      pushToast(
        result.failed > 0 && result.downloaded === 0 ? "info" : "success",
        t("app.bulkDone.title"),
        result.errors.length > 0 ? `${description} ${result.errors[0]}` : description
      );
    } catch (reason) {
      pushToast("error", t("app.bulkError.title"), errorMessage(reason));
    } finally {
      setBulkArtworkBusy(false);
      setArtworkProgress(null);
    }
  }

  function openCloudSettings() {
    setSavesGame(null);
    setSelectedGame(null);
    setSettingsFocus((current) => current + 1);
    setPage("settings");
  }

  async function removeFromSteam(game: Game) {
    setIntegrationBusy(true);
    setSteamBusy("remove");
    try {
      await removeGamesFromSteam([game.id]);
      setShortcuts(await listSteamShortcuts());
      setSteamStatus(await steamShortcutStatus());
      pushToast("success", t("app.shortcutRemoved.title"), t("app.shortcutRemoved.body", { name: game.name }));
    } catch (reason) {
      pushToast("error", t("app.shortcutRemoveError.title"), errorMessage(reason));
    } finally {
      setSteamBusy(null);
      setIntegrationBusy(false);
    }
  }

  async function hideGame(game: Game) {
    if (!window.confirm(`Ocultar ${game.name} da biblioteca?\n\nO jogo continua no PC; você pode mostrar de novo em Configurações.`)) return;
    setIntegrationBusy(true);
    try {
      const nextConfig = await setGameHidden(game.id, true);
      setConfig(nextConfig);
      setSelectedGame(null);
      setReport(await scanGames());
      pushToast("success", t("app.gameHidden.title"), t("app.gameHidden.body", { name: game.name }));
    } catch (reason) {
      pushToast("error", t("app.hideError.title"), errorMessage(reason));
    } finally {
      setIntegrationBusy(false);
    }
  }

  async function unhideAll() {
    setIntegrationBusy(true);
    try {
      const nextConfig = await clearHiddenGames();
      setConfig(nextConfig);
      setReport(await scanGames());
      pushToast("success", t("app.libraryRestored.title"), t("app.libraryRestored.body"));
    } catch (reason) {
      pushToast("error", t("app.restoreError.title"), errorMessage(reason));
    } finally {
      setIntegrationBusy(false);
    }
  }

  async function clearArtwork(game: Game) {
    if (!window.confirm(`Restaurar a arte original de ${game.name}?`)) return;
    setIntegrationBusy(true);
    try {
      const nextReport = await clearGameArtwork(game.id);
      setReport(nextReport);
      pushToast("success", t("app.artworkRestored.title"), t("app.artworkRestored.body"));
    } catch (reason) {
      pushToast("error", t("app.restoreError.title"), errorMessage(reason));
    } finally {
      setIntegrationBusy(false);
    }
  }

  function navigate(page: Page) {
    setSavesGame(null);
    setSelectedGame(null);
    setPage(page);
    if (page === "steam") {
      setIntegrationBusy(true);
      void loadIntegrations().finally(() => setIntegrationBusy(false));
    }
  }

  async function handleAddFolder() {
    if (!isTauri) {
      pushToast(
        "info",
        t("app.desktopOnly.title"),
        t("app.desktopOnly.body")
      );
      return;
    }
    try {
      const paths = await pickFolders();
      if (paths.length === 0) return;
      setBusy(true);
      const nextReport = await addManualFolders(paths);
      setReport(nextReport);
      setConfig(await getConfig());
      pushToast(
        "success",
        t("app.folderAdded.title"),
        t(paths.length === 1 ? "app.folderAdded.body_one" : "app.folderAdded.body_other", { count: paths.length })
      );
    } catch (reason) {
      pushToast("error", t("app.folderAddError.title"), errorMessage(reason));
    } finally {
      setBusy(false);
    }
  }

  async function handleFolderScanAdded(nextReport: ScanReport, count: number) {
    setReport(nextReport);
    setFolderScanOpen(false);
    try {
      setConfig(await getConfig());
    } catch {
      // A biblioteca já foi atualizada; a configuração é apenas complementar.
    }
    pushToast(
      "success",
      t("app.gamesAdded.title"),
      t(count === 1 ? "app.gamesAdded.body_one" : "app.gamesAdded.body_other", { count })
    );
  }

  async function handleRemoveFolder(path: string) {
    if (!window.confirm(t("app.removeFolderConfirm", { path }))) return;
    setBusy(true);
    try {
      const nextReport = await removeManualFolder(path);
      setReport(nextReport);
      setConfig(await getConfig());
      pushToast("success", t("app.folderRemoved.title"), t("app.folderRemoved.body"));
    } catch (reason) {
      pushToast("error", t("app.folderRemoveError.title"), errorMessage(reason));
    } finally {
      setBusy(false);
    }
  }

  const games = report?.games ?? [];
  const warnings = report?.warnings ?? [];
  const steamOwnedIds = useMemo(() => new Set(shortcuts.map((item) => item.gameId)), [shortcuts]);

  useEffect(() => {
    if (!selectedGame) return;
    const updated = report?.games.find((game) => game.id === selectedGame.id);
    if (updated) setSelectedGame(updated);
  }, [report]);

  const launcherCounts = useMemo(() => {
    const counts = new Map<LauncherId, number>();
    for (const game of games) {
      counts.set(game.launcher, (counts.get(game.launcher) ?? 0) + 1);
    }
    return counts;
  }, [games]);

  const presentLaunchers = useMemo(
    () => LAUNCHERS.filter((launcher) => (launcherCounts.get(launcher.id) ?? 0) > 0),
    [launcherCounts]
  );

  const filteredGames = useMemo(() => {
    const normalizedSearch = normalizeSearch(search.trim());
    const filtered = games.filter((game) => {
      if (launcherFilter !== "all" && game.launcher !== launcherFilter) return false;
      if (steamOnly && !steamOwnedIds.has(game.id)) return false;
      if (saveOnly && !(saveOverviewIds?.has(game.id) ?? false)) return false;
      if (!normalizedSearch) return true;
      return [
        game.name,
        game.launcherLabel,
        game.installPath,
        game.externalId ?? ""
      ].some((value) => normalizeSearch(value).includes(normalizedSearch));
    });

    return filtered.sort((left, right) => {
      if (sort === "launcher") {
        return (
          left.launcherLabel.localeCompare(right.launcherLabel, "pt-BR") ||
          left.name.localeCompare(right.name, "pt-BR")
        );
      }
      if (sort === "recent") {
        return right.name.localeCompare(left.name, "pt-BR");
      }
      return left.name.localeCompare(right.name, "pt-BR", { sensitivity: "base" });
    });
  }, [games, launcherFilter, saveOnly, saveOverviewIds, search, sort, steamOnly, steamOwnedIds]);

  const selectedGames = useMemo(
    () => games.filter((game) => selectedIds.has(game.id)),
    [games, selectedIds]
  );
  const allFilteredSelected =
    filteredGames.length > 0 && filteredGames.every((game) => selectedIds.has(game.id));

  const hasActiveFilters =
    search.trim().length > 0 || launcherFilter !== "all" || steamOnly || saveOnly;
  const manualFolders = config?.manualFolders ?? report?.manualFolders ?? [];
  const settingsConfig: AppConfig | null = config;

  function clearFilters() {
    setSearch("");
    setLauncherFilter("all");
    setSteamOnly(false);
    setSaveOnly(false);
  }

  async function handleRemoveAllShortcuts() {
    if (!window.confirm(t("app.removeAllConfirm"))) return;
    setIntegrationBusy(true);
    try {
      const result = await removeOwnedSteamShortcuts();
      setShortcuts([]);
      setSteamStatus(await steamShortcutStatus());
      pushToast("success", t("app.shortcutsRemoved.title"), t(result.removed === 1 ? "app.shortcutsRemoved.body_one" : "app.shortcutsRemoved.body_other", { count: result.removed }));
    } catch (reason) {
      pushToast("error", t("app.removeError.title"), errorMessage(reason));
    } finally {
      setIntegrationBusy(false);
    }
  }

  return (
    <div className="app-shell">
      <Sidebar
        page={page}
        onNavigate={navigate}
        gameCount={games.length}
        onBackupZip={() => void openArchiveImport()}
        onCloud={openCloudSettings}
      />

      <main className="app-main">
        {page === "library" ? (
          <div className="library-page">
            <header className="library-header">
              <div className="header-topline">
                <span className="eyebrow">{t("library.eyebrow")}</span>
                <span className="header-status">
                  <span className={`status-dot ${busy ? "is-pulsing" : ""}`} />
                  {report ? t("library.updatedAt", { when: formatRelativeDate(report.scannedAt) }) : t("library.preparing")}
                </span>
              </div>

              <div className="header-main-row">
                <div className="header-copy">
                  <h1>
                    {t("library.heroLine1")}
                    <br />
                    <span>{t("library.heroLine2")}</span>
                  </h1>
                  <p className="page-subtitle">
                    {t("library.heroSubtitle")}
                  </p>
                </div>

                <div className="header-actions">
                  <button
                    type="button"
                    className="button button--secondary"
                    onClick={() => void openArchiveImport()}
                    disabled={busy}
                  >
                    <Upload size={17} />
                    {t("library.actions.import")}
                  </button>
                  <button
                    type="button"
                    className="button button--secondary"
                    onClick={() => setFolderScanOpen(true)}
                    disabled={busy}
                  >
                    <Folder size={17} />
                    {t("library.actions.scanFolder")}
                  </button>
                  <button
                    type="button"
                    className="button button--secondary"
                    onClick={handleAddFolder}
                    disabled={busy}
                  >
                    <FolderPlus size={17} />
                    {t("library.actions.addFolder")}
                  </button>
                  <button
                    type="button"
                    className="button button--primary"
                    onClick={() => void loadLibrary(false)}
                    disabled={busy}
                  >
                    {busy ? <LoaderCircle size={17} className="spin" /> : <RefreshCw size={17} />}
                    {busy ? t("library.actions.scanning") : t("library.actions.scan")}
                  </button>
                </div>
              </div>

              <div className="stats-row">
                <div className="stat-card stat-card--accent">
                  <span className="stat-icon"><Gamepad2 size={18} /></span>
                  <div>
                    <strong>{games.length}</strong>
                    <span>{t(games.length === 1 ? "library.stats.games_one" : "library.stats.games_other", { count: games.length })}</span>
                  </div>
                </div>
                <div className="stat-card">
                  <span className="stat-icon"><Layers3 size={18} /></span>
                  <div>
                    <strong>{presentLaunchers.length}</strong>
                    <span>{t(presentLaunchers.length === 1 ? "library.stats.launchers_one" : "library.stats.launchers_other", { count: presentLaunchers.length })}</span>
                  </div>
                </div>
                <div className="stat-card">
                  <span className="stat-icon"><Folder size={18} /></span>
                  <div>
                    <strong>{manualFolders.length}</strong>
                    <span>{t(manualFolders.length === 1 ? "library.stats.folders_one" : "library.stats.folders_other", { count: manualFolders.length })}</span>
                  </div>
                </div>
                <div className="stat-card">
                  <span className="stat-icon"><Clock3 size={18} /></span>
                  <div>
                    <strong className="stat-value--text">
                      {report ? formatRelativeDate(report.scannedAt) : "—"}
                    </strong>
                    <span>{t("library.stats.lastScan")}</span>
                  </div>
                </div>
              </div>

              {warnings.length > 0 && (
                <button type="button" className="warning-strip" onClick={() => setWarningsOpen(true)}>
                  <span className="warning-strip__icon"><AlertTriangle size={16} /></span>
                  <span>
                    <strong>{t(warnings.length === 1 ? "library.warnings_one" : "library.warnings_other", { count: warnings.length })}</strong>
                    <small>{t("library.warningsHint")}</small>
                  </span>
                  <span className="warning-strip__action">{t("library.warningsAction")} <ArrowRight size={14} /></span>
                </button>
              )}

              {error && (
                <div className="error-banner" role="alert">
                  <AlertTriangle size={17} />
                  <div>
                    <strong>{t("library.errorTitle")}</strong>
                    <p>{error}</p>
                  </div>
                  <button type="button" className="button button--secondary button--small" onClick={() => void loadLibrary(true)}>
                    {t("common.retry")}
                  </button>
                </div>
              )}
            </header>

            <section className="library-content">
              <div className="library-toolbar">
                <div className="search-box">
                  <Search size={17} aria-hidden="true" />
                  <input
                    type="search"
                    value={search}
                    onChange={(event) => setSearch(event.target.value)}
                    placeholder={t("library.search.placeholder")}
                    aria-label={t("library.search.ariaLabel")}
                  />
                  {search && (
                    <button type="button" onClick={() => setSearch("")} aria-label={t("library.search.clear")}>
                      <X size={15} />
                    </button>
                  )}
                </div>

                <div className="sort-control">
                  <SlidersHorizontal size={15} aria-hidden="true" />
                  <select
                    value={sort}
                    onChange={(event) => setSort(event.target.value as SortMode)}
                    aria-label={t("library.sort.ariaLabel")}
                  >
                    <option value="name">{t("library.sort.nameAsc")}</option>
                    <option value="launcher">{t("library.sort.launcher")}</option>
                    <option value="recent">{t("library.sort.nameDesc")}</option>
                  </select>
                </div>
                <button
                  type="button"
                  className="button button--secondary button--small library-bulk"
                  onClick={() => void downloadAllCovers()}
                  disabled={bulkArtworkBusy || loading}
                  title={t("library.artwork.title")}
                >
                  {bulkArtworkBusy ? <LoaderCircle size={15} className="spin" /> : <Images size={15} />}
                  {bulkArtworkBusy ? t("library.artwork.downloading") : t("library.artwork.downloadAll")}
                </button>
                {bulkArtworkBusy && artworkProgress && (
                  <span className="library-bulk-progress" role="status">
                    {artworkProgress.total > 0
                      ? `${artworkProgress.current}/${artworkProgress.total} · ${artworkProgress.game}`
                      : artworkProgress.game}
                  </span>
                )}
              </div>

              {presentLaunchers.length > 0 && (
                <div className="launcher-filters" aria-label={t("library.filters.ariaLabel")}>
                  <button
                    type="button"
                    className={`filter-pill ${launcherFilter === "all" ? "is-active" : ""}`}
                    onClick={() => setLauncherFilter("all")}
                  >
                    <span className="filter-pill__dot filter-pill__dot--all" />
                    {t("library.filters.all")}
                    <span className="filter-pill__count">{games.length}</span>
                  </button>
                  {presentLaunchers.map((launcher) => (
                    <button
                      type="button"
                      key={launcher.id}
                      className={`filter-pill ${launcherFilter === launcher.id ? "is-active" : ""}`}
                      style={{ "--launcher-color": launcher.color } as CSSProperties}
                      onClick={() => setLauncherFilter(launcher.id)}
                    >
                      <span className="filter-pill__dot" />
                      {launcher.label}
                      <span className="filter-pill__count">{launcherCounts.get(launcher.id)}</span>
                    </button>
                  ))}
                  <span className="filter-divider" aria-hidden="true" />
                  <button
                    type="button"
                    className={`filter-pill filter-pill--status ${steamOnly ? "is-active" : ""}`}
                    onClick={() => setSteamOnly((current) => !current)}
                    aria-pressed={steamOnly}
                  >
                    <span className="filter-pill__dot filter-pill__dot--steam" />
                    {t("library.filters.onSteam")}
                    <span className="filter-pill__count">{steamOwnedIds.size}</span>
                  </button>
                  <button
                    type="button"
                    className={`filter-pill filter-pill--status ${saveOnly ? "is-active" : ""}`}
                    onClick={() => void toggleSaveFilter()}
                    aria-pressed={saveOnly}
                  >
                    <span className="filter-pill__dot filter-pill__dot--save" />
                    {t("library.filters.withSaves")}
                    <span className="filter-pill__count">
                      {overviewLoading ? "…" : saveOverviewIds ? saveOverviewIds.size : "—"}
                    </span>
                  </button>
                  {hasActiveFilters && (
                    <button type="button" className="filter-clear" onClick={clearFilters}>
                      Limpar
                    </button>
                  )}
                </div>
              )}

              {selectedIds.size > 0 && (
                <div className="selection-bar" role="region" aria-label={t("library.selection.regionLabel")}>
                  <div className="selection-bar__count">
                    <span className="selection-bar__icon"><FileArchive size={16} /></span>
                    <div>
                      <strong>{t(selectedIds.size === 1 ? "library.selection.count_one" : "library.selection.count_other", { count: selectedIds.size })}</strong>
                      <span>Pronto para backup offline</span>
                    </div>
                  </div>
                  <div className="selection-bar__actions">
                    <button
                      type="button"
                      className="button button--ghost button--small"
                      onClick={() =>
                        setSelectedIds((current) => {
                          const next = new Set(current);
                          for (const game of filteredGames) {
                            if (allFilteredSelected) next.delete(game.id);
                            else next.add(game.id);
                          }
                          return next;
                        })
                      }
                    >
                      {allFilteredSelected ? t("library.selection.deselectAll") : t("library.selection.selectAll")}
                    </button>
                    <button
                      type="button"
                      className="button button--primary button--small"
                      onClick={() => setArchiveExportOpen(true)}
                    >
                      <Download size={15} />
                      Exportar ZIP
                    </button>
                    <button
                      type="button"
                      className="button button--ghost button--small"
                      onClick={() => setSelectedIds(new Set())}
                      aria-label={t("library.selection.clear")}
                    >
                      <X size={15} />
                    </button>
                  </div>
                </div>
              )}

              <div className="results-row">
                <p>
                  {hasActiveFilters
                    ? `${t(filteredGames.length === 1 ? "library.results.filtered_one" : "library.results.filtered_other", { count: filteredGames.length, total: games.length })}`
                    : `${t(filteredGames.length === 1 ? "library.results.total_one" : "library.results.total_other", { count: filteredGames.length })}`}
                </p>
                <span className="results-rule" />
              </div>

              {loading ? (
                <div className="game-grid" aria-label={t("library.loading")}>
                  {Array.from({ length: 12 }).map((_, index) => (
                    <div className="game-skeleton" key={index}>
                      <div className="skeleton-cover" />
                      <div className="skeleton-line skeleton-line--wide" />
                      <div className="skeleton-line" />
                    </div>
                  ))}
                </div>
              ) : games.length === 0 ? (
                <EmptyState
                  filtered={false}
                  busy={busy}
                  onScan={() => void loadLibrary(false)}
                  onAddFolder={handleAddFolder}
                  onScanFolder={() => setFolderScanOpen(true)}
                  onClearFilters={clearFilters}
                />
              ) : filteredGames.length === 0 ? (
                <EmptyState
                  filtered
                  busy={busy}
                  onScan={() => void loadLibrary(false)}
                  onAddFolder={handleAddFolder}
                  onScanFolder={() => setFolderScanOpen(true)}
                  onClearFilters={clearFilters}
                />
              ) : (
                <div className="game-grid">
                  {filteredGames.map((game, index) => (
                    <GameCard
                      key={game.id}
                      game={game}
                      index={index}
                      selected={selectedIds.has(game.id)}
                      selectionMode={selectedIds.size > 0}
                      onOpen={setSelectedGame}
                      onToggleSelect={toggleSelection}
                    />
                  ))}
                </div>
              )}

              <footer className="library-footer">
                <span><Sparkles size={14} /> GameSync · v{packageInfo.version}</span>
                <span>Escritas na Steam sempre com confirmação e backup</span>
              </footer>
            </section>
          </div>
        ) : page === "steam" ? (
          <SteamPage
            status={steamStatus}
            shortcuts={shortcuts}
            busy={integrationBusy}
            onRefresh={() => navigate("steam")}
            onRemoveAll={() => void handleRemoveAllShortcuts()}
            onOpenSettings={openCloudSettings}
            onRestarted={() => {
              setSteamPendingSince(null);
              navigate("steam");
            }}
            pushToast={pushToast}
            errorMessage={errorMessage}
          />
        ) : (
          <SettingsPage
            config={settingsConfig}
            busy={busy}
            gridStatus={gridStatus}
            steamStatus={steamStatus}
            onAddFolder={handleAddFolder}
            onRemoveFolder={(path) => void handleRemoveFolder(path)}
            onGridStatus={setGridStatus}
            onConfig={(next) => setConfig(next)}
            onLibraryRefresh={refreshLibrary}
            onShowOnboarding={() => setOnboardingOpen(true)}
            onUnhideAll={() => void unhideAll()}
            focusCloud={settingsFocus}
            onNotify={pushToast}
          />
        )}
      </main>

      <GameDetails
        game={selectedGame}
        onClose={() => setSelectedGame(null)}
        steamOwned={selectedGame ? steamOwnedIds.has(selectedGame.id) : false}
        steamBusy={steamBusy}
        onPickArtwork={(game) => setArtworkGame(game)}
        onDownloadArtwork={(game) => void downloadArtwork(game)}
        onAddToSteam={(game) => void addToSteam(game)}
        onRemoveFromSteam={(game) => void removeFromSteam(game)}
        onClearArtwork={(game) => void clearArtwork(game)}
        onHideGame={(game) => void hideGame(game)}
        onManageSaves={(game) => setSavesGame(game)}
      />

      {savesGame && (
        <SaveManager
          game={savesGame}
          config={config}
          onClose={() => setSavesGame(null)}
          onConfig={setConfig}
          onNotify={pushToast}
          onOpenSettings={() => navigate("settings")}
        />
      )}

      {artworkGame && (
        <ArtworkPicker
          game={artworkGame}
          onClose={() => setArtworkGame(null)}
          onApplied={(message) => {
            pushToast("success", t("app.artworkAppliedToast.title"), message);
            void refreshLibrary();
          }}
        />
      )}
      {archiveExportOpen && (
        <ArchiveExportDialog
          games={selectedGames}
          onClose={() => setArchiveExportOpen(false)}
          onNotify={pushToast}
        />
      )}

      {archiveImportPath && (
        <ArchiveImportDialog
          path={archiveImportPath}
          onClose={() => setArchiveImportPath(null)}
          onNotify={pushToast}
          onImported={refreshLibrary}
        />
      )}

      {folderScanOpen && (
        <FolderScanDialog
          games={games}
          onClose={() => setFolderScanOpen(false)}
          onAdded={(nextReport, count) => void handleFolderScanAdded(nextReport, count)}
          onNotify={pushToast}
        />
      )}

      <WarningsDialog open={warningsOpen} warnings={warnings} onClose={() => setWarningsOpen(false)} />

      {onboardingOpen && (
        <Onboarding
          onDone={(next) => {
            setConfig(next);
            setOnboardingOpen(false);
          }}
          onNotify={pushToast}
        />
      )}

      <SteamRestartBanner
        status={steamStatus}
        pendingSince={steamPendingSince}
        busy={integrationBusy}
        onRestarted={() => {
          setSteamPendingSince(null);
          void loadLibrary(false);
        }}
        onDismiss={() => setSteamPendingSince(null)}
        onNotify={pushToast}
        errorMessage={errorMessage}
      />

      {toast && (
        <div
          className={`toast toast--${toast.kind}${steamPendingSince && steamStatus?.steamRunning ? " toast--raised" : ""}`}
          role="status"
          key={toast.id}
        >
          <span className="toast-icon">
            {toast.kind === "success" ? <CheckCircle2 size={18} /> : toast.kind === "error" ? <AlertTriangle size={18} /> : <Sparkles size={18} />}
          </span>
          <div>
            <strong>{toast.title}</strong>
            {toast.description && <p>{toast.description}</p>}
          </div>
          <button type="button" onClick={() => setToast(null)} aria-label={t("common.closeNotice")}>
            <X size={15} />
          </button>
        </div>
      )}
    </div>
  );
}