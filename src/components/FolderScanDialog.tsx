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
import { pluralize } from "../lib/format";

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

function errorMessage(error: unknown): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  return "Não foi possível concluir a varredura.";
}

export function FolderScanDialog({ games, onClose, onAdded, onNotify }: FolderScanDialogProps) {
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
    const previous = document.body.style.overflow;
    document.body.style.overflow = "hidden";
    return () => {
      document.removeEventListener("keydown", onKeyDown);
      document.body.style.overflow = previous;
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
      setError(errorMessage(reason));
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
      setError(errorMessage(reason));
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
      const message = errorMessage(reason);
      setError(message);
      onNotify("error", "Não foi possível adicionar os jogos", message);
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
            <span className="eyebrow">Descoberta de jogos</span>
            <h2 id="folder-scan-title">Varrer uma pasta</h2>
            <p>Escolha onde ficam seus jogos. O GameSync encontra cada pasta de jogo e deixa você escolher o que adicionar.</p>
          </div>
          <button type="button" className="dialog-close" onClick={onClose} disabled={busy} aria-label="Fechar">
            <X size={19} />
          </button>
        </header>

        <div className="folder-scan-dialog__body">
          {!path ? (
            <div className="folder-scan-intro">
              <span className="folder-scan-intro__art"><FolderPlus size={32} /><Search size={17} /></span>
              <h3>Onde estão seus jogos?</h3>
              <p>
                Selecione uma pasta como <code>D:\Games</code>, <code>D:\SteamLibrary\steamapps\common</code> ou uma pasta de jogos portáteis.
                A varredura desce até 6 níveis e reconhece executáveis de jogos.
              </p>
              <div className="folder-scan-intro__tips">
                <span><Check size={13} /> Steam, Epic, GOG e jogos portáteis</span>
                <span><Check size={13} /> Você revisa e escolhe antes de adicionar</span>
                <span><Check size={13} /> Nada é alterado durante a varredura</span>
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
                  Trocar
                </button>
              </div>

              {scanning ? (
                <div className="folder-scan-progress" role="status">
                  <span className="folder-scan-progress__spinner"><LoaderCircle size={27} className="spin" /></span>
                  <strong>Procurando jogos…</strong>
                  <p>Visitando subpastas e identificando executáveis. Pastas muito grandes podem levar alguns segundos.</p>
                  <div className="folder-scan-progress__bar"><span /></div>
                </div>
              ) : error ? (
                <div className="folder-scan-failure" role="alert">
                  <span><AlertTriangle size={24} /></span>
                  <strong>A varredura não terminou</strong>
                  <p>{error}</p>
                  <button type="button" className="button button--secondary" onClick={() => void chooseFolder()}>
                    Escolher outra pasta
                  </button>
                </div>
              ) : report ? (
                <>
                  <div className="folder-scan-summary">
                    <span className="folder-scan-summary__icon"><Gamepad2 size={18} /></span>
                    <div>
                      <strong>{pluralize(report.games.length, "jogo encontrado", "jogos encontrados")}</strong>
                      <span>
                        {pluralize(report.scannedDirectories, "pasta visitada", "pastas visitadas")}
                        {existingCount > 0 ? ` · ${existingCount} já na biblioteca` : ""}
                      </span>
                    </div>
                    {report.games.length > 0 && <span className="folder-scan-summary__badge">Revise a lista</span>}
                  </div>

                  {report.truncated && (
                    <div className="folder-scan-notice">
                      <AlertTriangle size={15} />
                      <span>A varredura atingiu o limite de segurança. Escolha uma pasta mais específica para ver todos os jogos.</span>
                    </div>
                  )}

                  {report.games.length === 0 ? (
                    <div className="folder-scan-empty">
                      <span><Search size={26} /></span>
                      <h3>Nenhum jogo nesta pasta</h3>
                      <p>
                        Tente a pasta que contém as subpastas dos jogos, não a pasta interna de um jogo. Executáveis muito pequenos e instaladores são ignorados.
                      </p>
                      <button type="button" className="button button--secondary" onClick={() => void chooseFolder()}>
                        Escolher outra pasta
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
                            placeholder="Filtrar por nome, pasta ou executável…"
                            aria-label="Filtrar jogos encontrados"
                          />
                          {query && (
                            <button type="button" onClick={() => setQuery("")} aria-label="Limpar filtro">
                              <X size={13} />
                            </button>
                          )}
                        </label>
                        <button type="button" className="folder-scan-select-all" onClick={toggleVisible} disabled={selectableFiltered.length === 0}>
                          {allVisibleSelected ? "Desmarcar" : "Selecionar todos"}
                        </button>
                      </div>

                      <div className="folder-scan-list" aria-label="Jogos encontrados">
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
                                  {exists && <span className="folder-scan-existing">Já na biblioteca</span>}
                                </span>
                                <code title={candidate.path}>{candidate.path}</code>
                                <small>{executableName(candidate.executable)}</small>
                              </span>
                            </button>
                          );
                        })}
                        {filtered.length === 0 && (
                          <div className="folder-scan-no-filter">
                            Nenhum jogo corresponde a “{query}”.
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
              <><Sparkles size={14} /> {pluralize(selectableCount, "jogo novo disponível", "jogos novos disponíveis")}</>
            ) : (
              "Os jogos escolhidos entram como pastas manuais."
            )}
          </span>
          <div className="folder-scan-dialog__actions">
            <button type="button" className="button button--ghost" onClick={onClose} disabled={busy}>
              Cancelar
            </button>
            {!path ? (
              <button type="button" className="button button--primary" onClick={() => void chooseFolder()} disabled={busy}>
                <FolderPlus size={16} />
                Escolher pasta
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
                  ? "Adicionando…"
                  : selected.size > 0
                    ? `Adicionar ${pluralize(selected.size, "jogo", "jogos")}`
                    : "Adicionar jogos"}
              </button>
            )}
          </div>
        </footer>
      </section>
    </div>
  );
}
