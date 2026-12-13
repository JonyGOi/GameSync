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
import { formatRelativeDate, pluralize } from "./lib/format";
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
  return "Algo deu errado. Tente novamente.";
}

export default function App() {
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
            "Configuração sincronizada",
            "Os ajustes guardados no Drive foram aplicados neste computador."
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
          "Biblioteca atualizada",
          `${pluralize(nextReport.games.length, "jogo encontrado", "jogos encontrados")}.`
        );
      }
    } catch (reason) {
      const message = errorMessage(reason);
      setError(message);
      if (!initial) pushToast("error", "Não foi possível escanear", message);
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
      pushToast("error", "Não foi possível verificar os saves", errorMessage(reason));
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
      pushToast("error", "Não foi possível atualizar", errorMessage(reason));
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
          "Nenhum atalho foi criado",
          result.noExecutable.length > 0
            ? `Não foi possível localizar o executável de ${result.noExecutable.join(", ")}.`
            : result.alreadySteam.length > 0
              ? "O jogo já está na Steam."
              : "Nenhum jogo pôde ser adicionado."
        );
        return;
      }
      const gravado = `${game.name} já pode ser aberto pela Steam${result.backupPath ? " · backup criado" : ""}.`;
      // Com a Steam aberta o arquivo é gravado, mas ela só relê ao iniciar —
      // sem esse aviso o atalho "não aparece" e parece que nada foi feito.
      pushToast(
        "success",
        steamInfo.steamRunning ? "Atalho criado — reinicie a Steam" : "Atalho criado na Steam",
        steamInfo.steamRunning
          ? `${gravado} Feche e abra a Steam para o atalho aparecer na biblioteca.`
          : gravado
      );
      // Artes agora que o atalho já está gravado: se a internet falhar, o
      // atalho continua funcionando e o usuário é avisado.
      void addGamesToSteam([game.id], true)
        .then((baixado) => {
          if (baixado.artworkDownloaded === 0) return;
          void refreshLibrary();
          pushToast(
            "success",
            "Artes enviadas para a Steam",
            `${game.name} recebeu capa, hero, logo e ícone na grade da Steam.`
          );
        })
        .catch(() => undefined);
    } catch (reason) {
      pushToast("error", "Não foi possível criar o atalho", errorMessage(reason));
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
        report.applied.length > 0 ? "Artes baixadas" : "Arte já estava completa",
        report.applied.length > 0
          ? `${game.name}: ${report.applied.join(", ")} · fonte ${report.source} (${report.matchName}).`
          : `${game.name} já está com as artes disponíveis aplicadas na Steam.`
      );
    } catch (reason) {
      pushToast("error", "Não foi possível baixar as artes", errorMessage(reason));
    } finally {
      setIntegrationBusy(false);
    }
  }


  async function downloadAllCovers() {
    setBulkArtworkBusy(true);
    setArtworkProgress({ current: 0, total: 0, game: "Preparando a biblioteca" });
    try {
      const result = await autoApplyAllCovers();
      setReport(result.report);
      const description =
        result.total === 0
          ? `${pluralize(result.skipped, "jogo já estava", "jogos já estavam")} com capa.`
          : `${pluralize(result.downloaded, "capa baixada", "capas baixadas")} de ${pluralize(result.total, "jogo sem capa", "jogos sem capa")}.${result.failed > 0 ? ` ${result.failed} não foram encontradas.` : ""}`;
      pushToast(
        result.failed > 0 && result.downloaded === 0 ? "info" : "success",
        "Capas automáticas concluídas",
        result.errors.length > 0 ? `${description} ${result.errors[0]}` : description
      );
    } catch (reason) {
      pushToast("error", "Não foi possível baixar todas as capas", errorMessage(reason));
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
      pushToast("success", "Atalho removido", `${game.name} saiu da biblioteca da Steam.`);
    } catch (reason) {
      pushToast("error", "Não foi possível remover o atalho", errorMessage(reason));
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
      pushToast("success", "Jogo oculto", `${game.name} saiu da biblioteca. Você pode mostrar de novo em Configurações.`);
    } catch (reason) {
      pushToast("error", "Não foi possível ocultar", errorMessage(reason));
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
      pushToast("success", "Biblioteca restaurada", "Todos os jogos ocultos voltaram a aparecer.");
    } catch (reason) {
      pushToast("error", "Não foi possível restaurar", errorMessage(reason));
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
      pushToast("success", "Arte restaurada", "A capa automática voltou a ser usada.");
    } catch (reason) {
      pushToast("error", "Não foi possível restaurar", errorMessage(reason));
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
        "Disponível no app desktop",
        "A janela de seleção de pastas é aberta pelo Tauri, fora do navegador de preview."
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
        "Pasta adicionada",
        pluralize(paths.length, "nova pasta na biblioteca", "novas pastas na biblioteca") + "."
      );
    } catch (reason) {
      pushToast("error", "Não foi possível adicionar a pasta", errorMessage(reason));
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
      "Jogos adicionados",
      `${pluralize(count, "jogo entrou", "jogos entraram")} na biblioteca. Abra um jogo para localizar e proteger os saves.`
    );
  }

  async function handleRemoveFolder(path: string) {
    if (!window.confirm(`Remover a pasta manual "${path}" da biblioteca?`)) return;
    setBusy(true);
    try {
      const nextReport = await removeManualFolder(path);
      setReport(nextReport);
      setConfig(await getConfig());
      pushToast("success", "Pasta removida", "A biblioteca foi atualizada.");
    } catch (reason) {
      pushToast("error", "Não foi possível remover a pasta", errorMessage(reason));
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
    if (!window.confirm("Remover todos os atalhos criados pelo GameSync na Steam? Jogos nativos não serão tocados.")) return;
    setIntegrationBusy(true);
    try {
      const result = await removeOwnedSteamShortcuts();
      setShortcuts([]);
      setSteamStatus(await steamShortcutStatus());
      pushToast("success", "Atalhos removidos", `${pluralize(result.removed, "atalho removido", "atalhos removidos")} da Steam.`);
    } catch (reason) {
      pushToast("error", "Não foi possível remover", errorMessage(reason));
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
                <span className="eyebrow">Biblioteca local</span>
                <span className="header-status">
                  <span className={`status-dot ${busy ? "is-pulsing" : ""}`} />
                  {report ? `Atualizada ${formatRelativeDate(report.scannedAt)}` : "Preparando varredura"}
                </span>
              </div>

              <div className="header-main-row">
                <div className="header-copy">
                  <h1>
                    Todos os seus jogos,
                    <br />
                    <span>um só lugar.</span>
                  </h1>
                  <p className="page-subtitle">
                    O GameSync encontra suas instalações, identifica o launcher e
                    prepara tudo para as capas e atalhos da Steam.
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
                    Importar ZIP
                  </button>
                  <button
                    type="button"
                    className="button button--secondary"
                    onClick={() => setFolderScanOpen(true)}
                    disabled={busy}
                  >
                    <Folder size={17} />
                    Varrer pasta
                  </button>
                  <button
                    type="button"
                    className="button button--secondary"
                    onClick={handleAddFolder}
                    disabled={busy}
                  >
                    <FolderPlus size={17} />
                    Adicionar pasta
                  </button>
                  <button
                    type="button"
                    className="button button--primary"
                    onClick={() => void loadLibrary(false)}
                    disabled={busy}
                  >
                    {busy ? <LoaderCircle size={17} className="spin" /> : <RefreshCw size={17} />}
                    {busy ? "Escaneando" : "Escanear jogos"}
                  </button>
                </div>
              </div>

              <div className="stats-row">
                <div className="stat-card stat-card--accent">
                  <span className="stat-icon"><Gamepad2 size={18} /></span>
                  <div>
                    <strong>{games.length}</strong>
                    <span>{games.length === 1 ? "jogo encontrado" : "jogos encontrados"}</span>
                  </div>
                </div>
                <div className="stat-card">
                  <span className="stat-icon"><Layers3 size={18} /></span>
                  <div>
                    <strong>{presentLaunchers.length}</strong>
                    <span>{presentLaunchers.length === 1 ? "launcher detectado" : "launchers detectados"}</span>
                  </div>
                </div>
                <div className="stat-card">
                  <span className="stat-icon"><Folder size={18} /></span>
                  <div>
                    <strong>{manualFolders.length}</strong>
                    <span>{manualFolders.length === 1 ? "pasta manual" : "pastas manuais"}</span>
                  </div>
                </div>
                <div className="stat-card">
                  <span className="stat-icon"><Clock3 size={18} /></span>
                  <div>
                    <strong className="stat-value--text">
                      {report ? formatRelativeDate(report.scannedAt) : "—"}
                    </strong>
                    <span>última varredura</span>
                  </div>
                </div>
              </div>

              {warnings.length > 0 && (
                <button type="button" className="warning-strip" onClick={() => setWarningsOpen(true)}>
                  <span className="warning-strip__icon"><AlertTriangle size={16} /></span>
                  <span>
                    <strong>{pluralize(warnings.length, "aviso", "avisos")} na varredura</strong>
                    <small>Alguns jogos podem ter sido ignorados. Nada foi alterado.</small>
                  </span>
                  <span className="warning-strip__action">Ver detalhes <ArrowRight size={14} /></span>
                </button>
              )}

              {error && (
                <div className="error-banner" role="alert">
                  <AlertTriangle size={17} />
                  <div>
                    <strong>Não foi possível carregar a biblioteca</strong>
                    <p>{error}</p>
                  </div>
                  <button type="button" className="button button--secondary button--small" onClick={() => void loadLibrary(true)}>
                    Tentar novamente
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
                    placeholder="Buscar por nome, launcher ou caminho…"
                    aria-label="Buscar jogos"
                  />
                  {search && (
                    <button type="button" onClick={() => setSearch("")} aria-label="Limpar busca">
                      <X size={15} />
                    </button>
                  )}
                </div>

                <div className="sort-control">
                  <SlidersHorizontal size={15} aria-hidden="true" />
                  <select
                    value={sort}
                    onChange={(event) => setSort(event.target.value as SortMode)}
                    aria-label="Ordenar jogos"
                  >
                    <option value="name">Nome A–Z</option>
                    <option value="launcher">Launcher</option>
                    <option value="recent">Nome Z–A</option>
                  </select>
                </div>
                <button
                  type="button"
                  className="button button--secondary button--small library-bulk"
                  onClick={() => void downloadAllCovers()}
                  disabled={bulkArtworkBusy || loading}
                  title="Busca capas na SteamGridDB, Steam, GOG e Wikipedia"
                >
                  {bulkArtworkBusy ? <LoaderCircle size={15} className="spin" /> : <Images size={15} />}
                  {bulkArtworkBusy ? "Baixando capas…" : "Baixar todas as capas"}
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
                <div className="launcher-filters" aria-label="Filtrar por launcher">
                  <button
                    type="button"
                    className={`filter-pill ${launcherFilter === "all" ? "is-active" : ""}`}
                    onClick={() => setLauncherFilter("all")}
                  >
                    <span className="filter-pill__dot filter-pill__dot--all" />
                    Todos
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
                    Na Steam
                    <span className="filter-pill__count">{steamOwnedIds.size}</span>
                  </button>
                  <button
                    type="button"
                    className={`filter-pill filter-pill--status ${saveOnly ? "is-active" : ""}`}
                    onClick={() => void toggleSaveFilter()}
                    aria-pressed={saveOnly}
                  >
                    <span className="filter-pill__dot filter-pill__dot--save" />
                    Com saves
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
                <div className="selection-bar" role="region" aria-label="Seleção em massa">
                  <div className="selection-bar__count">
                    <span className="selection-bar__icon"><FileArchive size={16} /></span>
                    <div>
                      <strong>{pluralize(selectedIds.size, "jogo selecionado", "jogos selecionados")}</strong>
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
                      {allFilteredSelected ? "Desmarcar visíveis" : "Selecionar visíveis"}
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
                      aria-label="Limpar seleção"
                    >
                      <X size={15} />
                    </button>
                  </div>
                </div>
              )}

              <div className="results-row">
                <p>
                  {hasActiveFilters
                    ? `${pluralize(filteredGames.length, "resultado", "resultados")} de ${games.length}`
                    : `${pluralize(filteredGames.length, "jogo na estante", "jogos na estante")}`}
                </p>
                <span className="results-rule" />
              </div>

              {loading ? (
                <div className="game-grid" aria-label="Carregando biblioteca">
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
            onRestarted={() => navigate("steam")}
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
            pushToast("success", "Artes aplicadas", message);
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

      {toast && (
        <div className={`toast toast--${toast.kind}`} role="status" key={toast.id}>
          <span className="toast-icon">
            {toast.kind === "success" ? <CheckCircle2 size={18} /> : toast.kind === "error" ? <AlertTriangle size={18} /> : <Sparkles size={18} />}
          </span>
          <div>
            <strong>{toast.title}</strong>
            {toast.description && <p>{toast.description}</p>}
          </div>
          <button type="button" onClick={() => setToast(null)} aria-label="Fechar aviso">
            <X size={15} />
          </button>
        </div>
      )}
    </div>
  );
}