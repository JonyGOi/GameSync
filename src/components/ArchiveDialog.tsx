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
import { formatAbsoluteDate, formatBytes } from "../lib/format";
import { lockPageScroll } from "../lib/scrollLock";
import { useI18n } from "../lib/i18n";

type Notify = (kind: "success" | "error" | "info", title: string, description?: string) => void;

interface ExportProps {
  games: Game[];
  onClose: () => void;
  onNotify: Notify;
}

export function ArchiveExportDialog({ games, onClose, onNotify }: ExportProps) {
  const { t } = useI18n();
  const [password, setPassword] = useState("");
  const [confirm, setConfirm] = useState("");
  const [busy, setBusy] = useState(false);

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

  async function runExport() {
    if (password !== confirm) {
      onNotify("error", t("archive.export.mismatchTitle"), t("archive.export.mismatchBody"));
      return;
    }
    if (password && password.length < 4) {
      onNotify("error", t("archive.export.tooShortTitle"), t("archive.export.tooShortBody"));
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
        t("archive.export.doneTitle"),
        t("archive.export.summary", {
          games: t(report.games === 1 ? "archive.export.games_one" : "archive.export.games_other", { count: report.games }),
          files: t(report.files === 1 ? "archive.export.files_one" : "archive.export.files_other", { count: report.files }),
          size: formatBytes(report.bytes)
        })
      );
      onClose();
    } catch (reason) {
      onNotify("error", t("archive.export.errorTitle"), typeof reason === "string" ? reason : undefined);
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
            <span className="eyebrow">{t("archive.export.eyebrow")}</span>
            <h2 id="archive-export-title">{t("archive.export.title")}</h2>
            <p>{t("archive.export.description")}</p>
          </div>
          <button type="button" className="dialog-close" onClick={onClose} disabled={busy} aria-label={t("archive.export.close")}><X size={19} /></button>
        </header>

        <div className="archive-dialog__body">
          <div className="archive-summary">
            <span><Archive size={17} /></span>
            <div>
              <strong>{t(games.length === 1 ? "archive.export.selected_one" : "archive.export.selected_other", { count: games.length })}</strong>
              <small>{games.map((game) => game.name).slice(0, 4).join(", ")}{games.length > 4 ? t(games.length - 4 === 1 ? "archive.export.more_one" : "archive.export.more_other", { count: games.length - 4 }) : ""}</small>
            </div>
          </div>

          <div className="archive-features">
            <span><ShieldCheck size={13} /> {t("archive.export.sha256")}</span>
            <span><Lock size={13} /> {t("archive.export.aes256")}</span>
            <span><PackageOpen size={13} /> manifest.json</span>
          </div>

          <div className="archive-password">
            <div className="archive-password__heading">
              <span className="archive-password__icon"><KeyRound size={16} /></span>
              <div>
                <strong>{t("archive.export.passwordTitle")}</strong>
                <span>{t("archive.export.passwordDescription")}</span>
              </div>
            </div>
            <div className="archive-password__fields">
              <label>
                <span>{t("archive.export.passwordLabel")}</span>
                <input type="password" value={password} onChange={(event) => setPassword(event.target.value)} placeholder={t("archive.export.passwordPlaceholder")} autoComplete="new-password" />
              </label>
              <label>
                <span>{t("archive.export.confirmLabel")}</span>
                <input type="password" value={confirm} onChange={(event) => setConfirm(event.target.value)} placeholder={t("archive.export.confirmPlaceholder")} autoComplete="new-password" />
              </label>
            </div>
          </div>

          <p className="archive-hint">
            {t("archive.export.hint")}
          </p>
        </div>

        <footer className="archive-dialog__footer">
          <button type="button" className="button button--ghost" onClick={onClose} disabled={busy}>{t("archive.export.cancel")}</button>
          <button type="button" className="button button--primary" onClick={() => void runExport()} disabled={busy}>
            {busy ? <LoaderCircle size={16} className="spin" /> : <Download size={16} />}
            {busy ? t("archive.export.running") : t("archive.export.submit")}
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
  const { t } = useI18n();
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
    const unlock = lockPageScroll();
    return () => {
      document.removeEventListener("keydown", onKeyDown);
      unlock();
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
      const message = typeof reason === "string" ? reason : t("archive.import.openError");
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
    if (!window.confirm(t("archive.import.restoreLocationsConfirm", { locations: t(selected.size === 1 ? "archive.import.locations_one" : "archive.import.locations_other", { count: selected.size }) }))) return;
    setBusy(true);
    try {
      const report = await importSaveArchive(path, password || null, [...selected]);
      onNotify(
        "success",
        t("archive.import.restoredTitle"),
        t("archive.import.restoredBody", {
          files: t(report.files === 1 ? "archive.import.files_one" : "archive.import.files_other", { count: report.files }),
          locations: t(report.locations === 1 ? "archive.import.locations_one" : "archive.import.locations_other", { count: report.locations }),
          backups: t(report.backups.length === 1 ? "archive.import.backups_one" : "archive.import.backups_other", { count: report.backups.length })
        })
      );
      await onImported();
      onClose();
    } catch (reason) {
      onNotify("error", t("archive.import.restoreErrorTitle"), typeof reason === "string" ? reason : undefined);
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
            <span className="eyebrow">{t("archive.import.eyebrow")}</span>
            <h2 id="archive-import-title">{t("archive.import.title")}</h2>
            <p className="archive-path" title={path}>{path}</p>
          </div>
          <button type="button" className="dialog-close" onClick={onClose} disabled={busy} aria-label={t("archive.import.close")}><X size={19} /></button>
        </header>

        <div className="archive-dialog__body">
          {loading ? (
            <div className="archive-loading"><LoaderCircle size={24} className="spin" /><p>{t("archive.import.loading")}</p></div>
          ) : needsPassword && !preview ? (
            <div className="archive-password archive-password--gate">
              <span className="archive-password__icon"><Lock size={18} /></span>
              <div>
                <strong>{t("archive.import.gateTitle")}</strong>
                <span>{t("archive.import.gateDescription")}</span>
              </div>
              <input
                type="password"
                value={password}
                autoFocus
                placeholder={t("archive.import.gatePlaceholder")}
                onChange={(event) => setPassword(event.target.value)}
                onKeyDown={(event) => {
                  if (event.key === "Enter" && password) void openArchive(password);
                }}
              />
              <button type="button" className="button button--primary button--small" disabled={!password} onClick={() => void openArchive(password)}>{t("archive.import.open")}</button>
              {error && <p className="archive-error">{error}</p>}
            </div>
          ) : error ? (
            <div className="archive-loading archive-loading--error">
              <AlertTriangle size={24} />
              <p>{error}</p>
              <button type="button" className="button button--secondary button--small" onClick={() => void openArchive(password || null)}>{t("common.retry")}</button>
            </div>
          ) : preview ? (
            <>
              <div className="archive-summary archive-summary--file">
                <span><FileArchive size={17} /></span>
                <div>
                  <strong>{t(preview.games.length === 1 ? "archive.import.gamesInBackup_one" : "archive.import.gamesInBackup_other", { count: preview.games.length })}</strong>
                  <small>
                    {t("archive.import.createdAt", { when: formatAbsoluteDate(preview.createdAt) })}
                    {preview.encrypted ? t("archive.import.encrypted") : t("archive.import.notEncrypted")}
                  </small>
                </div>
                <button type="button" className="archive-select-all" onClick={() => setSelected(selected.size === selectableKeys.length ? new Set() : new Set(selectableKeys))}>
                  {selected.size === selectableKeys.length ? t("archive.import.deselectAll") : t("archive.import.selectAll")}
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
                          <span>{game.launcher} · {t(game.locations.length === 1 ? "archive.import.locations_one" : "archive.import.locations_other", { count: game.locations.length })}</span>
                        </div>
                        {!game.installed && <span className="archive-badge archive-badge--warn"><AlertTriangle size={11} /> {t("archive.import.notInstalled")}</span>}
                        <ChevronDown size={15} className="archive-game__chevron" />
                      </button>
                      <div className="archive-location-list">
                        {game.locations.map((location) => (
                          <div className={`archive-location ${location.targetPath ? "" : "is-disabled"}`} key={location.key}>
                            <button type="button" className={`save-check ${selected.has(location.key) ? "is-on" : ""}`} onClick={() => toggleKey(location.key)} disabled={!location.targetPath} aria-label={t("archive.import.selectLocationAriaLabel", { label: location.label })}>
                              <span className="save-location__mark">{selected.has(location.key) && <Check size={12} />}</span>
                            </button>
                            <div className="archive-location__main">
                              <strong>{location.label}</strong>
                              <code title={location.targetPath ?? location.originalPath}>{location.targetPath ?? t("archive.import.targetMissing")}</code>
                              <span>{t(location.fileCount === 1 ? "archive.import.files_one" : "archive.import.files_other", { count: location.fileCount })} · {formatBytes(location.bytes)}</span>
                            </div>
                          </div>
                        ))}
                      </div>
                    </div>
                  );
                })}
              </div>

              <div className="archive-total">
                <strong>{t(selected.size === 1 ? "archive.import.selectedLocations_one" : "archive.import.selectedLocations_other", { count: selected.size })}</strong>
                <span>{t(totals.files === 1 ? "archive.import.files_one" : "archive.import.files_other", { count: totals.files })} · {formatBytes(totals.bytes)}</span>
              </div>
            </>
          ) : null}
        </div>

        <footer className="archive-dialog__footer">
          <button type="button" className="button button--ghost" onClick={onClose} disabled={busy}>{t("archive.import.cancel")}</button>
          <button type="button" className="button button--primary" onClick={() => void runImport()} disabled={busy || !preview || selected.size === 0}>
            {busy ? <LoaderCircle size={16} className="spin" /> : <Upload size={16} />}
            {busy ? t("archive.import.restoring") : t("archive.import.restore")}
          </button>
        </footer>
      </section>
    </div>
  );
}
