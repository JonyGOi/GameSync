import { useEffect, useMemo, useState } from "react";
import {
  AlertTriangle,
  Check,
  Folder,
  FolderPlus,
  Gamepad2,
  LoaderCircle,
  RefreshCw,
  Search,
  Sparkles,
  X
} from "lucide-react";
import type { FolderScanCandidate, FolderScanReport, Game, ScanReport } from "../types";
import { addManualFolders, scanGameFolder, pickFolder } from "../lib/api";
import { lockPageScroll } from "../lib/scrollLock";
import { useI18n } from "../lib/i18n";

type Notify = (kind: "success" | "error" | "info", title: string, description?: string) => void;

interface FolderScanDialogProps {
  games: Game[];
  onClose: () => void;
  onAdded: (report: ScanReport, count: number) => void;
  onNotify: Notify;
}

function normalizePath(value: string): string {
  let cleaned = value;
  if (cleaned.startsWith("\\\\?\\UNC\\")) cleaned = "\\\\" + cleaned.slice(8);
  else if (cleaned.startsWith("\\\\?\\")) cleaned = cleaned.slice(4);
  return cleaned.replace(/\\/g, "/").replace(/\/+$/, "").toLowerCase();
}

function executableName(path: string): string {
  return path.split(/[\\/]/).pop() ?? path;
}

function errorMessage(error: unknown, fallback: string): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  return fallback;
}

export function FolderScanDialog({ games, onClose, onAdded, onNotify }: FolderScanDialogProps) {
  const { t } = useI18n();
  const [path, setPath] = useState<string | null>(null);
  const [report, setReport] = useState<FolderScanReport | null>(null);
  const [scanning, setScanning] = useState(false);
  const [adding, setAdding] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  const [selected, setSelected] = useState<Set<string>>(new Set());

  const existingPaths = useMemo(
    () => new Set(games.map((game) => normalizePath(game.installPath))),
    [games]
  );

  const candidates = report?.games ?? [];
  const existingCount = candidates.filter((game) => existingPaths.has(normalizePath(game.path))).length;
  const selectableCount = candidates.length - existingCount;
  const filtered = useMemo(() => {
    const needle = query.trim().toLocaleLowerCase("pt-BR");
    if (!needle) return candidates;
    return candidates.filter((game) =>
      `${game.name} ${game.path} ${game.executable} ${game.kind}`
        .toLocaleLowerCase("pt-BR")
        .includes(needle)
    );
  }, [candidates, query]);
  const selectableFiltered = filtered.filter((game) => !existingPaths.has(normalizePath(game.path)));
  const allVisibleSelected = selectableFiltered.length > 0 && selectableFiltered.every((game) => selected.has(game.path));
  const busy = scanning || adding;

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape" && !busy) onClose();
    };
    document.addEventListener("keydown", onKeyDown);
    const unlock = lockPageScroll();
    return () => {
      document.removeEventListener("keydown", onKeyDown);
      unlock();
    };
  }, [busy, onClose]);

  async function runScan(folder: string) {
    setPath(folder);
    setReport(null);
    setError(null);
    setQuery("");
    setSelected(new Set());
    setScanning(true);
    try {
      const result = await scanGameFolder(folder);
      setReport(result);
      setSelected(
        new Set(
          result.games
            .filter((game) => !existingPaths.has(normalizePath(game.path)))
            .map((game) => game.path)
        )
      );
    } catch (reason) {
      setError(errorMessage(reason, t("folderScan.scanError")));
    } finally {
      setScanning(false);
    }
  }

  async function chooseFolder() {
    if (busy) return;
    try {
      const folder = await pickFolder();
      if (!folder) return;
      await runScan(folder);
    } catch (reason) {
      setError(errorMessage(reason, t("folderScan.scanError")));
    }
  }

  function toggle(candidate: FolderScanCandidate) {
    if (existingPaths.has(normalizePath(candidate.path))) return;
    setSelected((current) => {
      const next = new Set(current);
      if (next.has(candidate.path)) next.delete(candidate.path);
      else next.add(candidate.path);
      return next;
    });
  }

  function toggleVisible() {
    setSelected((current) => {
      const next = new Set(current);
      for (const game of selectableFiltered) {
        if (allVisibleSelected) next.delete(game.path);
        else next.add(game.path);
      }
      return next;
    });
  }

  async function addSelected() {
    if (!report || selected.size === 0 || busy) return;
    const chosen = report.games.filter((game) => selected.has(game.path));
    setAdding(true);
    setError(null);
    try {
      const nextReport = await addManualFolders(chosen.map((game) => game.path));
      onAdded(nextReport, chosen.length);
    } catch (reason) {
      const message = errorMessage(reason, t("folderScan.scanError"));
      setError(message);
      onNotify("error", t("folderScan.addErrorTitle"), message);
    } finally {
      setAdding(false);
    }
  }

  return (
    <div className="modal-backdrop" role="presentation" onMouseDown={busy ? undefined : onClose}>
      <section
        className="folder-scan-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="folder-scan-title"
        onMouseDown={(event) => event.stopPropagation()}
      >
        <header className="folder-scan-dialog__header">
          <span className="folder-scan-dialog__icon"><Folder size={21} /></span>
          <div>
            <span className="eyebrow">{t("folderScan.eyebrow")}</span>
            <h2 id="folder-scan-title">{t("folderScan.title")}</h2>
            <p>{t("folderScan.description")}</p>
          </div>
          <button type="button" className="dialog-close" onClick={onClose} disabled={busy} aria-label={t("folderScan.close")}>
            <X size={19} />
          </button>
        </header>

        <div className="folder-scan-dialog__body">
          {!path ? (
            <div className="folder-scan-intro">
              <span className="folder-scan-intro__art"><FolderPlus size={32} /><Search size={17} /></span>
              <h3>{t("folderScan.intro.title")}</h3>
              <p>
                {t("folderScan.intro.bodyBefore")} <code>D:\Games</code>, <code>D:\SteamLibrary\steamapps\common</code> {t("folderScan.intro.bodyMiddle")}
              </p>
              <div className="folder-scan-intro__tips">
                <span><Check size={13} /> {t("folderScan.intro.tipSources")}</span>
                <span><Check size={13} /> {t("folderScan.intro.tipReview")}</span>
                <span><Check size={13} /> {t("folderScan.intro.tipReadOnly")}</span>
              </div>
              {error && (
                <div className="folder-scan-error" role="alert">
                  <AlertTriangle size={16} />
                  <span>{error}</span>
                </div>
              )}
            </div>
          ) : (
            <>
              <div className="folder-scan-path">
                <span className="folder-scan-path__icon"><Folder size={16} /></span>
                <div>
                  <strong>{path.split(/[\\/]/).filter(Boolean).pop() ?? path}</strong>
                  <code title={path}>{path}</code>
                </div>
                <button type="button" className="button button--ghost button--small" onClick={() => void chooseFolder()} disabled={busy}>
                  <RefreshCw size={14} />
                  {t("folderScan.change")}
                </button>
              </div>

              {scanning ? (
                <div className="folder-scan-progress" role="status">
                  <span className="folder-scan-progress__spinner"><LoaderCircle size={27} className="spin" /></span>
                  <strong>{t("folderScan.progress.title")}</strong>
                  <p>{t("folderScan.progress.description")}</p>
                  <div className="folder-scan-progress__bar"><span /></div>
                </div>
              ) : error ? (
                <div className="folder-scan-failure" role="alert">
                  <span><AlertTriangle size={24} /></span>
                  <strong>{t("folderScan.failure.title")}</strong>
                  <p>{error}</p>
                  <button type="button" className="button button--secondary" onClick={() => void chooseFolder()}>
                    {t("folderScan.failure.chooseOther")}
                  </button>
                </div>
              ) : report ? (
                <>
                  <div className="folder-scan-summary">
                    <span className="folder-scan-summary__icon"><Gamepad2 size={18} /></span>
                    <div>
                      <strong>{t(report.games.length === 1 ? "folderScan.summary.gamesFound_one" : "folderScan.summary.gamesFound_other", { count: report.games.length })}</strong>
                      <span>
                        {t(report.scannedDirectories === 1 ? "folderScan.summary.foldersVisited_one" : "folderScan.summary.foldersVisited_other", { count: report.scannedDirectories })}
                        {existingCount > 0 ? t("folderScan.summary.alreadyInLibrary", { count: existingCount }) : ""}
                      </span>
                    </div>
                    {report.games.length > 0 && <span className="folder-scan-summary__badge">{t("folderScan.summary.review")}</span>}
                  </div>

                  {report.truncated && (
                    <div className="folder-scan-notice">
                      <AlertTriangle size={15} />
                      <span>{t("folderScan.truncated")}</span>
                    </div>
                  )}

                  {report.games.length === 0 ? (
                    <div className="folder-scan-empty">
                      <span><Search size={26} /></span>
                      <h3>{t("folderScan.empty.title")}</h3>
                      <p>
                        {t("folderScan.empty.description")}
                      </p>
                      <button type="button" className="button button--secondary" onClick={() => void chooseFolder()}>
                        {t("folderScan.empty.chooseOther")}
                      </button>
                    </div>
                  ) : (
                    <>
                      <div className="folder-scan-toolbar">
                        <label className="folder-scan-search">
                          <Search size={15} />
                          <input
                            type="search"
                            value={query}
                            onChange={(event) => setQuery(event.target.value)}
                            placeholder={t("folderScan.searchPlaceholder")}
                            aria-label={t("folderScan.searchAriaLabel")}
                          />
                          {query && (
                            <button type="button" onClick={() => setQuery("")} aria-label={t("folderScan.clearFilter")}>
                              <X size={13} />
                            </button>
                          )}
                        </label>
                        <button type="button" className="folder-scan-select-all" onClick={toggleVisible} disabled={selectableFiltered.length === 0}>
                          {allVisibleSelected ? t("folderScan.deselectAll") : t("folderScan.selectAll")}
                        </button>
                      </div>

                      <div className="folder-scan-list" aria-label={t("folderScan.listAriaLabel")}>
                        {filtered.map((candidate) => {
                          const exists = existingPaths.has(normalizePath(candidate.path));
                          const checked = selected.has(candidate.path);
                          return (
                            <button
                              type="button"
                              key={candidate.path}
                              className={`folder-scan-result ${checked ? "is-selected" : ""} ${exists ? "is-existing" : ""}`}
                              onClick={() => toggle(candidate)}
                              disabled={exists}
                              aria-pressed={checked}
                            >
                              <span className={`folder-scan-checkbox ${checked ? "is-checked" : ""}`} aria-hidden="true">
                                {checked && <Check size={13} />}
                              </span>
                              <span className="folder-scan-result__icon"><Gamepad2 size={17} /></span>
                              <span className="folder-scan-result__main">
                                <span className="folder-scan-result__title">
                                  <strong>{candidate.name}</strong>
                                  <span className="folder-scan-kind">{candidate.kind}</span>
                                  {exists && <span className="folder-scan-existing">{t("folderScan.alreadyInLibrary")}</span>}
                                </span>
                                <code title={candidate.path}>{candidate.path}</code>
                                <small>{executableName(candidate.executable)}</small>
                              </span>
                            </button>
                          );
                        })}
                        {filtered.length === 0 && (
                          <div className="folder-scan-no-filter">
                            {t("folderScan.noFilterMatch", { query })}
                          </div>
                        )}
                      </div>
                    </>
                  )}
                </>
              ) : null}
            </>
          )}
        </div>

        <footer className="folder-scan-dialog__footer">
          <span className="folder-scan-dialog__hint">
            {selectableCount > 0 ? (
              <><Sparkles size={14} /> {t(selectableCount === 1 ? "folderScan.newGames_one" : "folderScan.newGames_other", { count: selectableCount })}</>
            ) : (
              t("folderScan.hint")
            )}
          </span>
          <div className="folder-scan-dialog__actions">
            <button type="button" className="button button--ghost" onClick={onClose} disabled={busy}>
              {t("folderScan.cancel")}
            </button>
            {!path ? (
              <button type="button" className="button button--primary" onClick={() => void chooseFolder()} disabled={busy}>
                <FolderPlus size={16} />
                {t("folderScan.chooseFolder")}
              </button>
            ) : (
              <button
                type="button"
                className="button button--primary"
                onClick={() => void addSelected()}
                disabled={selected.size === 0 || busy || scanning || !report}
              >
                {adding ? <LoaderCircle size={16} className="spin" /> : <FolderPlus size={16} />}
                {adding
                  ? t("folderScan.adding")
                  : selected.size > 0
                    ? t(selected.size === 1 ? "folderScan.addCount_one" : "folderScan.addCount_other", { count: selected.size })
                    : t("folderScan.addGames")}
              </button>
            )}
          </div>
        </footer>
      </section>
    </div>
  );
}
