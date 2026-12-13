import { useEffect, useMemo, useState } from "react";
import {
  AlertTriangle, Check, Cloud, CloudDownload, CloudUpload, Database, FolderPlus, HardDrive,
  History, LoaderCircle, RefreshCw, RotateCcw, ShieldCheck, Trash2, X
} from "lucide-react";
import type { AppConfig, CloudStatus, Game, GameSaves, SaveLocation, SaveVersion } from "../types";
import {
  addCustomSaveLocation, cloudDownloadVersion, cloudStatus, cloudSyncGame, createSaveSnapshot,
  deleteSaveVersion, pickSaveFolder, removeCustomSaveLocation, restoreSaveSnapshot, saveLocations,
  setSaveLocationEnabled
} from "../lib/api";
import { formatAbsoluteDate, formatBytes, formatRelativeDate } from "../lib/format";
import { lockPageScroll } from "../lib/scrollLock";
import { useI18n } from "../lib/i18n";

type SaveTab = "locations" | "versions" | "cloud";

interface SaveManagerProps {
  game: Game;
  config: AppConfig | null;
  onClose: () => void;
  onConfig: (config: AppConfig) => void;
  onNotify: (kind: "success" | "error" | "info", title: string, description?: string) => void;
  onOpenSettings: () => void;
}

export function SaveManager({ game, config, onClose, onConfig, onNotify, onOpenSettings }: SaveManagerProps) {
  const { t } = useI18n();
  const [tab, setTab] = useState<SaveTab>("locations");
  const [report, setReport] = useState<GameSaves | null>(null);
  const [cloud, setCloud] = useState<CloudStatus | null>(null);
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [label, setLabel] = useState("");

  const selectedIds = useMemo(
    () => report?.locations.filter((location) => location.selected).map((location) => location.id) ?? [],
    [report]
  );

  useEffect(() => {
    void load();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [game.id]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") onClose();
    };
    document.addEventListener("keydown", onKeyDown);
    const unlock = lockPageScroll();
    return () => {
      document.removeEventListener("keydown", onKeyDown);
      unlock();
    };
  }, [onClose]);

  async function load() {
    setLoading(true);
    setError(null);
    try {
      const [saves, cloudReport] = await Promise.all([
        saveLocations(game.id),
        cloudStatus(game.id).catch(() => null)
      ]);
      setReport(saves);
      setCloud(cloudReport);
    } catch (reason) {
      setError(typeof reason === "string" ? reason : t("saves.loadError"));
    } finally {
      setLoading(false);
    }
  }

  async function toggleLocation(location: SaveLocation) {
    setBusy(location.id);
    try {
      const updated = await setSaveLocationEnabled(location.id, !location.selected);
      onConfig(updated);
      setReport((current) => current ? { ...current, locations: current.locations.map((item) => item.id === location.id ? { ...item, selected: !location.selected } : item) } : current);
    } catch (reason) {
      onNotify("error", t("saves.toggleErrorTitle"), String(reason));
    } finally {
      setBusy(null);
    }
  }

  async function addLocation() {
    const path = await pickSaveFolder();
    if (!path) return;
    setBusy("add");
    try {
      const updated = await addCustomSaveLocation(game.id, "", path);
      onConfig(updated);
      await load();
      onNotify("success", t("saves.addedTitle"), path);
    } catch (reason) {
      onNotify("error", t("saves.addErrorTitle"), String(reason));
    } finally {
      setBusy(null);
    }
  }

  async function removeLocation(location: SaveLocation) {
    if (!window.confirm(t("saves.removeConfirm", { label: location.label }))) return;
    setBusy(location.id);
    try {
      const updated = await removeCustomSaveLocation(game.id, location.path);
      onConfig(updated);
      setReport((current) => current ? { ...current, locations: current.locations.filter((item) => item.id !== location.id) } : current);
    } catch (reason) {
      onNotify("error", t("saves.removeErrorTitle"), String(reason));
    } finally {
      setBusy(null);
    }
  }

  async function createSnapshot() {
    if (selectedIds.length === 0) {
      onNotify("error", t("saves.selectLocationTitle"), t("saves.selectLocationBody"));
      return;
    }
    setBusy("snapshot");
    try {
      const version = await createSaveSnapshot(game.id, selectedIds, label);
      setReport((current) => current ? { ...current, versions: [version, ...current.versions] } : current);
      setLabel("");
      setTab("versions");
      onNotify("success", t("saves.snapshotCreatedTitle"), `${t(version.fileCount === 1 ? "saves.files_one" : "saves.files_other", { count: version.fileCount })} · ${formatBytes(version.bytes)}`);
    } catch (reason) {
      onNotify("error", t("saves.snapshotCreateErrorTitle"), String(reason));
    } finally {
      setBusy(null);
    }
  }

  async function restore(version: SaveVersion) {
    if (selectedIds.length === 0) {
      onNotify("error", t("saves.selectLocationTitle"), t("saves.selectLocationBody"));
      return;
    }
    if (!window.confirm(t("saves.restoreConfirm", { label: version.label }))) return;
    setBusy(`restore-${version.id}`);
    try {
      const result = await restoreSaveSnapshot(game.id, version.id, selectedIds);
      await load();
      const backup = result.backupVersion ? t("saves.restoreBackup") : "";
      const launcher = result.launcher;
      let detalhe = "";
      if (launcher) {
        if (launcher.shortcutRestored) {
          detalhe = t("saves.restoreSteamShortcut");
        }
        const avisos = launcher.notes.filter((nota) => !nota.includes("já estava igual"));
        if (avisos.length > 0) {
          detalhe += t("saves.restoreLauncherNotes", { notes: avisos.join("; ") });
        }
      }
      onNotify("success", t("saves.restoredTitle"), `${t(result.files === 1 ? "saves.filesRestored_one" : "saves.filesRestored_other", { count: result.files })}${backup}${detalhe}`);
    } catch (reason) {
      onNotify("error", t("saves.restoreErrorTitle"), String(reason));
    } finally {
      setBusy(null);
    }
  }

  async function removeVersion(version: SaveVersion) {
    if (!window.confirm(t("saves.deleteConfirm", { label: version.label }))) return;
    setBusy(`delete-${version.id}`);
    try {
      await deleteSaveVersion(version.id);
      setReport((current) => current ? { ...current, versions: current.versions.filter((item) => item.id !== version.id) } : current);
      onNotify("success", t("saves.deletedTitle"));
    } catch (reason) {
      onNotify("error", t("saves.deleteErrorTitle"), String(reason));
    } finally {
      setBusy(null);
    }
  }

  async function upload(version?: SaveVersion) {
    const latestVersion = version ?? report?.versions[0];
    if (!latestVersion) {
      onNotify("error", t("saves.noLocalVersionTitle"), t("saves.noLocalVersionBody"));
      return;
    }
    setBusy(`cloud-${latestVersion.id}`);
    try {
      const status = await cloudSyncGame(game.id, latestVersion.id, false);
      setCloud(status);
      onNotify("success", t("saves.uploadedTitle"), t("saves.uploadedBody", { label: latestVersion.label }));
    } catch (reason) {
      const message = typeof reason === "string" ? reason : t("saves.uploadError");
      if (message.toLowerCase().includes("conflito") && window.confirm(t("saves.conflictConfirm", { message }))) {
        try {
          const status = await cloudSyncGame(game.id, latestVersion.id, true);
          setCloud(status);
          onNotify("success", t("saves.uploadedTitle"), t("saves.forcedUploadBody"));
        } catch (retryReason) {
          onNotify("error", t("saves.cloudErrorTitle"), String(retryReason));
        }
      } else {
        onNotify("error", t("saves.cloudErrorTitle"), message);
      }
    } finally {
      setBusy(null);
    }
  }

  async function download(versionId: string) {
    setBusy(`download-${versionId}`);
    try {
      await cloudDownloadVersion(game.id, versionId);
      await load();
      onNotify("success", t("saves.downloadedTitle"), t("saves.downloadedBody"));
      setTab("versions");
    } catch (reason) {
      onNotify("error", t("saves.downloadErrorTitle"), String(reason));
    } finally {
      setBusy(null);
    }
  }

  const localIds = new Set(report?.versions.map((version) => version.id) ?? []);
  const latest = report?.versions[0];

  return (
    <div className="modal-backdrop" role="presentation" onMouseDown={onClose}>
      <section className="save-dialog" role="dialog" aria-modal="true" aria-labelledby="save-dialog-title" onMouseDown={(event) => event.stopPropagation()}>
        <header className="save-dialog__header">
          <span className="save-dialog__icon"><HardDrive size={20} /></span>
          <div>
            <span className="eyebrow">{t("saves.eyebrow")}</span>
            <h2 id="save-dialog-title">{game.name}</h2>
            <p>{t("saves.description")}</p>
          </div>
          <button type="button" className="dialog-close" onClick={onClose} aria-label={t("saves.close")}><X size={19} /></button>
        </header>

        <nav className="save-tabs" aria-label={t("saves.tabsAriaLabel")}>
          <button type="button" className={tab === "locations" ? "active" : ""} onClick={() => setTab("locations")}>
            <Database size={14} /> {t("saves.tabs.locations")} <span>{report?.locations.length ?? 0}</span>
          </button>
          <button type="button" className={tab === "versions" ? "active" : ""} onClick={() => setTab("versions")}>
            <History size={14} /> {t("saves.tabs.versions")} <span>{report?.versions.length ?? 0}</span>
          </button>
          <button type="button" className={tab === "cloud" ? "active" : ""} onClick={() => setTab("cloud")}>
            <Cloud size={14} /> {t("saves.tabs.cloud")} {cloud?.conflict && <i className="save-dot" />}
          </button>
        </nav>

        <div className="save-dialog__body">
          {loading ? (
            <div className="save-empty">
              <LoaderCircle size={22} className="spin" />
              <p>{t("saves.loading", { name: game.name })}</p>
            </div>
          ) : error ? (
            <div className="save-empty save-empty--error">
              <AlertTriangle size={22} />
              <p>{error}</p>
              <button type="button" className="button button--secondary button--small" onClick={() => void load()}>
                <RefreshCw size={14} /> {t("saves.retry")}
              </button>
            </div>
          ) : tab === "locations" ? (
            <>
              <div className="save-status-row">
                <span className="save-chip"><ShieldCheck size={13} /> {report?.manifestStatus}</span>
                {report?.protonPrefix && <span className="save-chip save-chip--teal" title={report.protonPrefix}>{t("saves.protonDetected")}</span>}
                <button type="button" className="save-link" onClick={onOpenSettings}>{t("saves.configureDetection")}</button>
              </div>
              {report?.manifestHint && <p className="save-hint">{report.manifestHint}</p>}

              <div className="save-location-list">
                {report?.locations.length ? report.locations.map((location) => (
                  <div className={`save-location ${location.selected ? "is-on" : ""}`} key={location.id}>
                    <label className="save-check">
                      <input type="checkbox" checked={location.selected} disabled={busy === location.id} onChange={() => void toggleLocation(location)} />
                      <span className="save-location__mark">{location.selected && <Check size={12} />}</span>
                    </label>
                    <div className="save-location__main">
                      <strong>{location.label}</strong>
                      <code title={location.path}>{location.path}</code>
                      <span className="save-location__meta">
                        {location.source === "custom" ? t("saves.sourceManual") : "Ludusavi"} · {t(location.fileCount === 1 ? "saves.files_one" : "saves.files_other", { count: location.fileCount })} · {formatBytes(location.bytes)}
                      </span>
                    </div>
                    {location.source === "custom" && (
                      <button type="button" className="icon-button" aria-label={t("saves.locations.removeAriaLabel", { label: location.label })} disabled={busy === location.id} onClick={() => void removeLocation(location)}>
                        <Trash2 size={15} />
                      </button>
                    )}
                  </div>
                )) : (
                  <div className="save-empty">
                    <Database size={22} />
                    <p>{t("saves.locations.empty")}</p>
                    <span>{t("saves.locations.emptyHint")}</span>
                  </div>
                )}
              </div>

              <div className="save-create">
                <div className="save-create__text">
                  <strong>{t("saves.create.title")}</strong>
                  <span>{t(selectedIds.length === 1 ? "saves.create.selected_one" : "saves.create.selected_other", { count: selectedIds.length })}</span>
                </div>
                <input value={label} maxLength={80} placeholder={t("saves.create.labelPlaceholder")} onChange={(event) => setLabel(event.target.value)} />
                <button type="button" className="button button--secondary button--small" onClick={() => void addLocation()} disabled={busy === "add"}>
                  <FolderPlus size={14} /> {t("saves.create.folder")}
                </button>
                <button type="button" className="button button--primary button--small" onClick={() => void createSnapshot()} disabled={busy === "snapshot" || selectedIds.length === 0}>
                  {busy === "snapshot" ? <LoaderCircle size={14} className="spin" /> : <HardDrive size={14} />} {t("saves.create.submit")}
                </button>
              </div>
            </>
          ) : tab === "versions" ? (
            <>
              {report?.versions.length ? (
                <div className="save-version-list">
                  {report.versions.map((version, index) => (
                    <article className="save-version" key={version.id}>
                      <span className={`save-version__icon ${version.source === "pre-restore" ? "is-warn" : ""}`}>
                        {version.source === "pre-restore" ? <RotateCcw size={16} /> : <History size={16} />}
                      </span>
                      <div className="save-version__main">
                        <div className="save-version__title">
                          <strong>{version.label}</strong>
                          {index === 0 && <span className="save-badge">{t("saves.versions.latest")}</span>}
                          {version.source === "pre-restore" && <span className="save-badge save-badge--warn">{t("saves.versions.backup")}</span>}
                        </div>
                        <span>{formatRelativeDate(version.createdAt)} · {formatAbsoluteDate(version.createdAt)}</span>
                        <span>{t(version.fileCount === 1 ? "saves.files_one" : "saves.files_other", { count: version.fileCount })} · {formatBytes(version.bytes)} · {version.locations.join(", ")}</span>
                      </div>
                      <div className="save-version__actions">
                        <button type="button" className="button button--secondary button--small" onClick={() => void restore(version)} disabled={busy === `restore-${version.id}`}>
                          {busy === `restore-${version.id}` ? <LoaderCircle size={14} className="spin" /> : <RotateCcw size={14} />} {t("saves.versions.restore")}
                        </button>
                        <button type="button" className="icon-button" title={t("saves.versions.uploadTitle")} aria-label={t("saves.versions.upload")} onClick={() => void upload(version)} disabled={busy === `cloud-${version.id}`}>
                          <CloudUpload size={15} />
                        </button>
                        <button type="button" className="icon-button icon-button--danger" title={t("saves.versions.deleteTitle")} aria-label={t("saves.versions.delete")} onClick={() => void removeVersion(version)} disabled={busy === `delete-${version.id}`}>
                          <Trash2 size={15} />
                        </button>
                      </div>
                    </article>
                  ))}
                </div>
              ) : (
                <div className="save-empty">
                  <History size={22} />
                  <p>{t("saves.versions.empty")}</p>
                  <span>{t("saves.versions.emptyHint")}</span>
                  <button type="button" className="button button--secondary button--small" onClick={() => setTab("locations")}>{t("saves.versions.chooseLocations")}</button>
                </div>
              )}
            </>
          ) : (
            <>
              <div className={`save-cloud-card ${cloud?.available ? "is-on" : ""}`}>
                <span className="save-cloud-card__icon"><Cloud size={19} /></span>
                <div>
                  <strong>{cloud?.available ? t("saves.cloud.ready") : t("saves.cloud.missing")}</strong>
                  <span>{cloud?.version ?? cloud?.message}</span>
                  <code>{cloud?.remote ?? config?.cloud.remote ?? t("saves.cloud.remoteMissing")}</code>
                </div>
                <button type="button" className="icon-button" onClick={() => void load()} aria-label={t("saves.cloud.refreshAriaLabel")}><RefreshCw size={15} /></button>
              </div>

              {cloud?.conflict && (
                <div className="save-alert">
                  <AlertTriangle size={16} />
                  <div><strong>{t("saves.cloud.conflictTitle")}</strong><span>{t("saves.cloud.conflictBody")}</span></div>
                </div>
              )}

              <div className="save-cloud-actions">
                <button type="button" className="button button--primary button--small" disabled={!latest || Boolean(busy?.startsWith("cloud"))} onClick={() => void upload()}>
                  {busy?.startsWith("cloud") ? <LoaderCircle size={14} className="spin" /> : <CloudUpload size={14} />} {t("saves.cloud.uploadLatest")}
                </button>
                <button type="button" className="button button--ghost button--small" onClick={onOpenSettings}>{t("saves.cloud.configure")}</button>
                <span className="save-cloud-keep"><ShieldCheck size={13} /> {t("saves.cloud.keepVersions", { count: config?.cloud.keepVersions ?? 5 })}</span>
              </div>

              <h3 className="save-section-title">{t("saves.cloud.versionsTitle")}</h3>
              {cloud?.versions.length ? (
                <div className="save-version-list">
                  {cloud.versions.map((version, index) => (
                    <article className="save-version" key={version.id}>
                      <span className="save-version__icon is-cloud"><Cloud size={16} /></span>
                      <div className="save-version__main">
                        <div className="save-version__title">
                          <strong>{version.id}</strong>
                          {index === 0 && <span className="save-badge">{t("saves.versions.latest")}</span>}
                        </div>
                        <span>{version.size ? formatBytes(version.size) : t("saves.cloud.sizeOnUpload")}</span>
                      </div>
                      <div className="save-version__actions">
                        {localIds.has(version.id) ? (
                          <span className="save-local-tag"><Check size={13} /> {t("saves.cloud.local")}</span>
                        ) : (
                          <button type="button" className="button button--secondary button--small" disabled={busy === `download-${version.id}`} onClick={() => void download(version.id)}>
                            {busy === `download-${version.id}` ? <LoaderCircle size={14} className="spin" /> : <CloudDownload size={14} />} {t("saves.cloud.download")}
                          </button>
                        )}
                      </div>
                    </article>
                  ))}
                </div>
              ) : (
                <div className="save-empty">
                  <Cloud size={22} />
                  <p>{t("saves.cloud.empty")}</p>
                  <span>{t("saves.cloud.emptyHint")}</span>
                </div>
              )}
            </>
          )}
        </div>
      </section>
    </div>
  );
}
