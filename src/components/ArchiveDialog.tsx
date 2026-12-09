import { useEffect, useMemo, useState } from "react";
import {
  AlertTriangle,
  Archive,
  Check,
  ChevronDown,
  Download,
  FileArchive,
  KeyRound,
  LoaderCircle,
  Lock,
  PackageOpen,
  ShieldCheck,
  Upload,
  X
} from "lucide-react";
import type { ArchivePreview, Game } from "../types";
import {
  exportSaveArchive,
  importSaveArchive,
  inspectSaveArchive,
  pickArchiveDestination
} from "../lib/api";
import { formatAbsoluteDate, formatBytes, pluralize } from "../lib/format";

type Notify = (kind: "success" | "error" | "info", title: string, description?: string) => void;

interface ExportProps {
  games: Game[];
  onClose: () => void;
  onNotify: Notify;
}

export function ArchiveExportDialog({ games, onClose, onNotify }: ExportProps) {
  const [password, setPassword] = useState("");
  const [confirm, setConfirm] = useState("");
  const [busy, setBusy] = useState(false);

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

  async function runExport() {
    if (password !== confirm) {
      onNotify("error", "As senhas não coincidem", "Confirme a senha antes de exportar.");
      return;
    }
    if (password && password.length < 4) {
      onNotify("error", "Senha muito curta", "Use pelo menos 4 caracteres ou deixe em branco.");
      return;
    }
    const stamp = new Date().toISOString().slice(0, 10);
    const destination = await pickArchiveDestination(`GameSync-${stamp}.zip`);
    if (!destination) return;
    setBusy(true);
    try {
      const report = await exportSaveArchive(games.map((game) => game.id), destination, password || null);
      onNotify(
        "success",
        "Backup criado",
        `${pluralize(report.games, "jogo", "jogos")} · ${pluralize(report.files, "arquivo", "arquivos")} · ${formatBytes(report.bytes)}`
      );
      onClose();
    } catch (reason) {
      onNotify("error", "Não foi possível exportar", typeof reason === "string" ? reason : undefined);
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="modal-backdrop" role="presentation" onMouseDown={busy ? undefined : onClose}>
      <section className="archive-dialog" role="dialog" aria-modal="true" aria-labelledby="archive-export-title" onMouseDown={(event) => event.stopPropagation()}>
        <header className="archive-dialog__header">
          <span className="archive-dialog__icon"><FileArchive size={20} /></span>
          <div>
            <span className="eyebrow">Backup offline</span>
            <h2 id="archive-export-title">Exportar ZIP</h2>
            <p>Leve seus saves para outro computador, com hash e senha opcional.</p>
          </div>
          <button type="button" className="dialog-close" onClick={onClose} disabled={busy} aria-label="Fechar"><X size={19} /></button>
        </header>

        <div className="archive-dialog__body">
          <div className="archive-summary">
            <span><Archive size={17} /></span>
            <div>
              <strong>{pluralize(games.length, "jogo selecionado", "jogos selecionados")}</strong>
              <small>{games.map((game) => game.name).slice(0, 4).join(", ")}{games.length > 4 ? ` e mais ${games.length - 4}` : ""}</small>
            </div>
          </div>

          <div className="archive-features">
            <span><ShieldCheck size={13} /> SHA-256 por arquivo</span>
            <span><Lock size={13} /> AES-256 opcional</span>
            <span><PackageOpen size={13} /> manifest.json</span>
          </div>

          <div className="archive-password">
            <div className="archive-password__heading">
              <span className="archive-password__icon"><KeyRound size={16} /></span>
              <div>
                <strong>Proteção por senha</strong>
                <span>Opcional. Sem a senha, o ZIP não pode ser aberto.</span>
              </div>
            </div>
            <div className="archive-password__fields">
              <label>
                <span>Senha</span>
                <input type="password" value={password} onChange={(event) => setPassword(event.target.value)} placeholder="Deixe em branco para não proteger" autoComplete="new-password" />
              </label>
              <label>
                <span>Confirmar senha</span>
                <input type="password" value={confirm} onChange={(event) => setConfirm(event.target.value)} placeholder="Repita a senha" autoComplete="new-password" />
              </label>
            </div>
          </div>

          <p className="archive-hint">
            A restauração sempre cria um snapshot dos saves atuais antes de sobrescrever qualquer arquivo.
          </p>
        </div>

        <footer className="archive-dialog__footer">
          <button type="button" className="button button--ghost" onClick={onClose} disabled={busy}>Cancelar</button>
          <button type="button" className="button button--primary" onClick={() => void runExport()} disabled={busy}>
            {busy ? <LoaderCircle size={16} className="spin" /> : <Download size={16} />}
            {busy ? "Gerando backup…" : "Escolher destino e exportar"}
          </button>
        </footer>
      </section>
    </div>
  );
}

interface ImportProps {
  path: string;
  onClose: () => void;
  onNotify: Notify;
  onImported: () => Promise<void>;
}

export function ArchiveImportDialog({ path, onClose, onNotify, onImported }: ImportProps) {
  const [preview, setPreview] = useState<ArchivePreview | null>(null);
  const [password, setPassword] = useState("");
  const [needsPassword, setNeedsPassword] = useState(false);
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [selected, setSelected] = useState<Set<string>>(new Set());

  useEffect(() => {
    void openArchive(null);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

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

  async function openArchive(secret: string | null) {
    setLoading(true);
    setError(null);
    try {
      const result = await inspectSaveArchive(path, secret);
      setPreview(result);
      setNeedsPassword(false);
      setSelected(new Set(result.games.flatMap((game) => game.locations.filter((location) => location.targetPath).map((location) => location.key))));
    } catch (reason) {
      const message = typeof reason === "string" ? reason : "Não foi possível abrir o backup.";
      setError(message);
      if (message.toLowerCase().includes("senha")) {
        setNeedsPassword(true);
      }
    } finally {
      setLoading(false);
    }
  }

  const selectableKeys = useMemo(
    () => preview?.games.flatMap((game) => game.locations.filter((location) => location.targetPath).map((location) => location.key)) ?? [],
    [preview]
  );
  const totals = useMemo(() => {
    let files = 0;
    let bytes = 0;
    for (const game of preview?.games ?? []) {
      for (const location of game.locations) {
        if (!selected.has(location.key)) continue;
        files += location.fileCount;
        bytes += location.bytes;
      }
    }
    return { files, bytes };
  }, [preview, selected]);

  function toggleKey(key: string) {
    setSelected((current) => {
      const next = new Set(current);
      if (next.has(key)) next.delete(key);
      else next.add(key);
      return next;
    });
  }

  function toggleGame(gameId: string) {
    const game = preview?.games.find((item) => item.id === gameId);
    if (!game) return;
    const keys = game.locations.filter((location) => location.targetPath).map((location) => location.key);
    const allSelected = keys.every((key) => selected.has(key));
    setSelected((current) => {
      const next = new Set(current);
      for (const key of keys) {
        if (allSelected) next.delete(key);
        else next.add(key);
      }
      return next;
    });
  }

  async function runImport() {
    if (selected.size === 0) return;
    if (!window.confirm(`Restaurar ${pluralize(selected.size, "local", "locais")}? Os saves atuais serão copiados para um snapshot antes.`)) return;
    setBusy(true);
    try {
      const report = await importSaveArchive(path, password || null, [...selected]);
      onNotify(
        "success",
        "Backup restaurado",
        `${pluralize(report.files, "arquivo", "arquivos")} em ${pluralize(report.locations, "local", "locais")} · ${pluralize(report.backups.length, "backup de segurança", "backups de segurança")}`
      );
      await onImported();
      onClose();
    } catch (reason) {
      onNotify("error", "Não foi possível restaurar", typeof reason === "string" ? reason : undefined);
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="modal-backdrop" role="presentation" onMouseDown={busy ? undefined : onClose}>
      <section className="archive-dialog archive-dialog--import" role="dialog" aria-modal="true" aria-labelledby="archive-import-title" onMouseDown={(event) => event.stopPropagation()}>
        <header className="archive-dialog__header">
          <span className="archive-dialog__icon"><Upload size={20} /></span>
          <div>
            <span className="eyebrow">Restauração offline</span>
            <h2 id="archive-import-title">Importar ZIP</h2>
            <p className="archive-path" title={path}>{path}</p>
          </div>
          <button type="button" className="dialog-close" onClick={onClose} disabled={busy} aria-label="Fechar"><X size={19} /></button>
        </header>

        <div className="archive-dialog__body">
          {loading ? (
            <div className="archive-loading"><LoaderCircle size={24} className="spin" /><p>Lendo o backup…</p></div>
          ) : needsPassword && !preview ? (
            <div className="archive-password archive-password--gate">
              <span className="archive-password__icon"><Lock size={18} /></span>
              <div>
                <strong>Backup protegido por senha</strong>
                <span>Digite a senha usada ao exportar.</span>
              </div>
              <input
                type="password"
                value={password}
                autoFocus
                placeholder="Senha do backup"
                onChange={(event) => setPassword(event.target.value)}
                onKeyDown={(event) => {
                  if (event.key === "Enter" && password) void openArchive(password);
                }}
              />
              <button type="button" className="button button--primary button--small" disabled={!password} onClick={() => void openArchive(password)}>Abrir</button>
              {error && <p className="archive-error">{error}</p>}
            </div>
          ) : error ? (
            <div className="archive-loading archive-loading--error">
              <AlertTriangle size={24} />
              <p>{error}</p>
              <button type="button" className="button button--secondary button--small" onClick={() => void openArchive(password || null)}>Tentar de novo</button>
            </div>
          ) : preview ? (
            <>
              <div className="archive-summary archive-summary--file">
                <span><FileArchive size={17} /></span>
                <div>
                  <strong>{pluralize(preview.games.length, "jogo no backup", "jogos no backup")}</strong>
                  <small>
                    Criado {formatAbsoluteDate(preview.createdAt)}
                    {preview.encrypted ? " · protegido com AES-256" : " · sem senha"}
                  </small>
                </div>
                <button type="button" className="archive-select-all" onClick={() => setSelected(selected.size === selectableKeys.length ? new Set() : new Set(selectableKeys))}>
                  {selected.size === selectableKeys.length ? "Desmarcar tudo" : "Selecionar tudo"}
                </button>
              </div>

              <div className="archive-game-list">
                {preview.games.map((game) => {
                  const keys = game.locations.filter((location) => location.targetPath).map((location) => location.key);
                  const allSelected = keys.length > 0 && keys.every((key) => selected.has(key));
                  return (
                    <div className={`archive-game ${game.installed ? "" : "is-missing"}`} key={game.id}>
                      <button type="button" className="archive-game__head" onClick={() => toggleGame(game.id)} disabled={keys.length === 0}>
                        <span className={`save-check ${allSelected ? "is-on" : ""}`}>
                          <span className="save-location__mark">{allSelected && <Check size={12} />}</span>
                        </span>
                        <div>
                          <strong>{game.name}</strong>
                          <span>{game.launcher} · {pluralize(game.locations.length, "local", "locais")}</span>
                        </div>
                        {!game.installed && <span className="archive-badge archive-badge--warn"><AlertTriangle size={11} /> Não instalado</span>}
                        <ChevronDown size={15} className="archive-game__chevron" />
                      </button>
                      <div className="archive-location-list">
                        {game.locations.map((location) => (
                          <div className={`archive-location ${location.targetPath ? "" : "is-disabled"}`} key={location.key}>
                            <button type="button" className={`save-check ${selected.has(location.key) ? "is-on" : ""}`} onClick={() => toggleKey(location.key)} disabled={!location.targetPath} aria-label={`Selecionar ${location.label}`}>
                              <span className="save-location__mark">{selected.has(location.key) && <Check size={12} />}</span>
                            </button>
                            <div className="archive-location__main">
                              <strong>{location.label}</strong>
                              <code title={location.targetPath ?? location.originalPath}>{location.targetPath ?? "Destino não encontrado neste PC"}</code>
                              <span>{pluralize(location.fileCount, "arquivo", "arquivos")} · {formatBytes(location.bytes)}</span>
                            </div>
                          </div>
                        ))}
                      </div>
                    </div>
                  );
                })}
              </div>

              <div className="archive-total">
                <strong>{pluralize(selected.size, "local selecionado", "locais selecionados")}</strong>
                <span>{pluralize(totals.files, "arquivo", "arquivos")} · {formatBytes(totals.bytes)}</span>
              </div>
            </>
          ) : null}
        </div>

        <footer className="archive-dialog__footer">
          <button type="button" className="button button--ghost" onClick={onClose} disabled={busy}>Cancelar</button>
          <button type="button" className="button button--primary" onClick={() => void runImport()} disabled={busy || !preview || selected.size === 0}>
            {busy ? <LoaderCircle size={16} className="spin" /> : <Upload size={16} />}
            {busy ? "Restaurando…" : "Restaurar selecionados"}
          </button>
        </footer>
      </section>
    </div>
  );
}
