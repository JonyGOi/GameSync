import { useEffect, useMemo, useState, type CSSProperties } from "react";
import {
  AlertTriangle,
  ArrowRight,
  CheckCircle2,
  Clock3,
  Folder,
  FolderPlus,
  Gamepad2,
  Layers3,
  LoaderCircle,
  RefreshCw,
  Search,
  SlidersHorizontal,
  Sparkles,
  X
} from "lucide-react";
import { Sidebar, type Page } from "./components/Sidebar";
import { GameCard } from "./components/GameCard";
import { GameDetails } from "./components/GameDetails";
import { WarningsDialog } from "./components/WarningsDialog";
import { EmptyState } from "./components/EmptyState";
import { SettingsPage } from "./components/SettingsPage";
import { addManualFolders, getConfig, isTauri, pickFolders, removeManualFolder, scanGames } from "./lib/api";
import { formatRelativeDate, pluralize } from "./lib/format";
import { LAUNCHERS, launcherInfo, type AppConfig, type Game, type LauncherId, type ScanReport } from "./types";

type SortMode = "name" | "launcher" | "recent";
type ToastKind = "success" | "error" | "info";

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
  const [sort, setSort] = useState<SortMode>("name");
  const [selectedGame, setSelectedGame] = useState<Game | null>(null);
  const [warningsOpen, setWarningsOpen] = useState(false);
  const [toast, setToast] = useState<ToastMessage | null>(null);

  useEffect(() => {
    void loadLibrary(true);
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
        setConfig(await getConfig());
      } catch {
        setConfig({ schemaVersion: 1, manualFolders: nextReport.manualFolders });
      }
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
  }, [games, launcherFilter, search, sort]);

  const hasActiveFilters = search.trim().length > 0 || launcherFilter !== "all";
  const manualFolders = config?.manualFolders ?? report?.manualFolders ?? [];
  const settingsConfig: AppConfig | null = config ?? (report ? { schemaVersion: 1, manualFolders: report.manualFolders } : null);

  function clearFilters() {
    setSearch("");
    setLauncherFilter("all");
  }

  return (
    <div className="app-shell">
      <Sidebar page={page} onNavigate={setPage} gameCount={games.length} />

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
                  {hasActiveFilters && (
                    <button type="button" className="filter-clear" onClick={clearFilters}>
                      Limpar
                    </button>
                  )}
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
                  onClearFilters={clearFilters}
                />
              ) : filteredGames.length === 0 ? (
                <EmptyState
                  filtered
                  busy={busy}
                  onScan={() => void loadLibrary(false)}
                  onAddFolder={handleAddFolder}
                  onClearFilters={clearFilters}
                />
              ) : (
                <div className="game-grid">
                  {filteredGames.map((game, index) => (
                    <GameCard key={game.id} game={game} index={index} onOpen={setSelectedGame} />
                  ))}
                </div>
              )}

              <footer className="library-footer">
                <span><Sparkles size={14} /> GameSync · Etapa 1</span>
                <span>Leitura somente · nada é alterado sem confirmação</span>
              </footer>
            </section>
          </div>
        ) : (
          <SettingsPage
            config={settingsConfig}
            busy={busy}
            onAddFolder={handleAddFolder}
            onRemoveFolder={(path) => void handleRemoveFolder(path)}
          />
        )}
      </main>

      <GameDetails game={selectedGame} onClose={() => setSelectedGame(null)} />
      <WarningsDialog open={warningsOpen} warnings={warnings} onClose={() => setWarningsOpen(false)} />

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
