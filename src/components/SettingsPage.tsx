import { useEffect, useRef, useState } from "react";
import {
  CheckCircle2,
  ChevronDown,
  Cloud,
  CloudDownload,
  CloudUpload,
  Database,
  Download,
  Eye,
  FolderPlus,
  FolderX,
  HardDrive,
  Image,
  KeyRound,
  Languages,
  LogIn,
  LogOut,
  LoaderCircle,
  MonitorUp,
  PackageOpen,
  RefreshCw,
  Save,
  ShieldCheck,
  Trash2,
  TriangleAlert,
  Wand2,
  EyeOff
} from "lucide-react";
import type {
  AppConfig,
  CloudConfig,
  CloudCredentialsStatus,
  CloudStatus,
  ManifestStatus,
  MetadataConfig,
  SteamConfig,
  SteamGridDbStatus,
  SteamStatus
} from "../types";
import { folderName } from "../lib/format";
import { parseDimensions } from "../lib/format";
import {
  cloudBackupAll,
  cloudConfigPull,
  cloudConfigPush,
  cloudCredentialsStatus,
  cloudStatus,
  connectGoogleDrive,
  disconnectGoogleDrive,
  ludusaviStatus,
  refreshLudusaviManifest,
  removeCloudCredentials,
  removeSteamGridDbKey,
  saveCloudSettings,
  saveMetadataSettings,
  saveSteamSettings,
  setCloudCredentials,
  setSteamGridDbKey
} from "../lib/api";
import { formatAbsoluteDate, formatBytes } from "../lib/format";
import { LOCALES, LOCALE_LABELS, useI18n, type Locale } from "../lib/i18n";

const CLOUD_PROVIDERS: { id: string; label?: string; labelKey?: string }[] = [
  { id: "google-drive", label: "Google Drive" },
  { id: "dropbox", label: "Dropbox" },
  { id: "onedrive", label: "OneDrive" },
  { id: "s3", labelKey: "settings.cloud.providers.amazonS3" },
  { id: "webdav", label: "WebDAV / Nextcloud" }
];

function messageOf(reason: unknown): string | undefined {
  if (typeof reason === "string") return reason;
  if (reason instanceof Error) return reason.message;
  return undefined;
}

interface SettingsPageProps {
  config: AppConfig | null;
  busy: boolean;
  gridStatus: SteamGridDbStatus | null;
  steamStatus: SteamStatus | null;
  onAddFolder: () => void;
  onRemoveFolder: (path: string) => void;
  onGridStatus: (status: SteamGridDbStatus) => void;
  onConfig: (config: AppConfig) => void;
  onLibraryRefresh: () => Promise<void>;
  onShowOnboarding: () => void;
  onUnhideAll: () => void;
  focusCloud?: number;
  onNotify: (kind: "success" | "error" | "info", title: string, description?: string) => void;
}

export function SettingsPage({
  config,
  busy,
  gridStatus,
  steamStatus,
  onAddFolder,
  onRemoveFolder,
  onGridStatus,
  onConfig,
  onLibraryRefresh,
  onShowOnboarding,
  onUnhideAll,
  focusCloud = 0,
  onNotify
}: SettingsPageProps) {
  const { t, locale, setLocale } = useI18n();
  const [key, setKey] = useState("");
  const [savingKey, setSavingKey] = useState(false);
  const [steamForm, setSteamForm] = useState<SteamConfig | null>(config?.steam ?? null);
  const [savingSteam, setSavingSteam] = useState(false);
  const [metadataForm, setMetadataForm] = useState<MetadataConfig | null>(config?.metadata ?? null);
  const [savingMetadata, setSavingMetadata] = useState(false);
  const [cloudForm, setCloudForm] = useState<CloudConfig | null>(config?.cloud ?? null);
  const [savingCloud, setSavingCloud] = useState(false);
  const [connectingDrive, setConnectingDrive] = useState(false);
  const [disconnectingDrive, setDisconnectingDrive] = useState(false);
  const [cloudReport, setCloudReport] = useState<CloudStatus | null>(null);
  const [manifest, setManifest] = useState<ManifestStatus | null>(null);
  const [manifestBusy, setManifestBusy] = useState(false);
  const [credentials, setCredentials] = useState<CloudCredentialsStatus | null>(null);
  const [credentialsDraft, setCredentialsDraft] = useState("");
  const [savingCredentials, setSavingCredentials] = useState(false);
  const [advancedOpen, setAdvancedOpen] = useState(false);
  const [driveError, setDriveError] = useState<string | null>(null);
  const [configBusy, setConfigBusy] = useState<"push" | "pull" | null>(null);
  const [backupBusy, setBackupBusy] = useState(false);
  const [backupSummary, setBackupSummary] = useState<string | null>(null);
  const cloudSectionRef = useRef<HTMLElement | null>(null);

  useEffect(() => {
    if (config?.steam) setSteamForm(config.steam);
    if (config?.metadata) setMetadataForm(config.metadata);
    if (config?.cloud) setCloudForm(config.cloud);
  }, [config]);

  useEffect(() => {
    void refreshInfrastructure();
  }, []);

  useEffect(() => {
    if (!focusCloud) return;
    const timer = window.setTimeout(() => {
      cloudSectionRef.current?.scrollIntoView({ behavior: "smooth", block: "start" });
      setAdvancedOpen(false);
    }, 90);
    return () => window.clearTimeout(timer);
  }, [focusCloud]);

  async function refreshInfrastructure() {
    const [manifestState, cloudState, credentialState] = await Promise.all([
      ludusaviStatus().catch(() => null),
      cloudStatus().catch(() => null),
      cloudCredentialsStatus().catch(() => null)
    ]);
    if (manifestState) setManifest(manifestState);
    if (cloudState) setCloudReport(cloudState);
    if (credentialState) setCredentials(credentialState);
  }

  async function persistCloud() {
    if (!cloudForm) return;
    setSavingCloud(true);
    try {
      const updated = await saveCloudSettings({ ...cloudForm, keepVersions: Math.min(5, Math.max(1, cloudForm.keepVersions)) });
      onConfig(updated);
      setCloudForm(updated.cloud);
      setCloudReport(await cloudStatus().catch(() => null));
      onNotify("success", t("settings.cloud.savedTitle"), t("settings.cloud.savedBody"));
    } catch (reason) {
      onNotify("error", t("settings.cloud.saveErrorTitle"), typeof reason === "string" ? reason : undefined);
    } finally {
      setSavingCloud(false);
    }
  }

  async function pushConfig() {
    setConfigBusy("push");
    try {
      const report = await cloudConfigPush();
      onNotify("success", t("settings.cloud.pushDoneTitle"), report.message);
    } catch (reason) {
      onNotify("error", t("settings.cloud.pushErrorTitle"), messageOf(reason));
    } finally {
      setConfigBusy(null);
    }
  }

  async function pullConfig() {
    setConfigBusy("pull");
    try {
      const result = await cloudConfigPull();
      onConfig(result.config);
      setCloudForm(result.config.cloud);
      if (result.applied) {
        await onLibraryRefresh();
        onNotify("success", t("settings.cloud.pullDoneTitle"), result.message);
      } else {
        onNotify("info", t("settings.cloud.pullEmptyTitle"), result.message);
      }
    } catch (reason) {
      onNotify("error", t("settings.cloud.pullErrorTitle"), messageOf(reason));
    } finally {
      setConfigBusy(null);
    }
  }

  async function backupAllSaves() {
    setBackupBusy(true);
    setBackupSummary(null);
    try {
      const report = await cloudBackupAll();
      const parts = [
        t(report.snapshots === 1 ? "settings.cloud.backupSummaryOne" : "settings.cloud.backupSummaryMany", {
          count: report.snapshots,
          games: report.games
        }),
        t("settings.cloud.backupFiles", { files: report.files, size: formatBytes(report.bytes) })
      ];
      if (report.cloudReady) parts.push(t("settings.cloud.backupUploaded", { count: report.uploaded }));
      const summary = parts.join(" · ");
      setBackupSummary(
        report.failures.length
          ? t("settings.cloud.backupFailures", { summary, names: report.failures.join(" | ") })
          : summary
      );
      await onLibraryRefresh();
      onNotify(
        report.failures.length ? "error" : "success",
        t("settings.cloud.backupDoneTitle"),
        report.failures.length ? report.failures[0] : summary
      );
    } catch (reason) {
      onNotify("error", t("settings.cloud.backupErrorTitle"), messageOf(reason));
    } finally {
      setBackupBusy(false);
    }
  }

  async function connectDrive() {
    setConnectingDrive(true);
    setDriveError(null);
    try {
      const updated = await connectGoogleDrive();
      onConfig(updated);
      setCloudForm(updated.cloud);
      setCredentials(await cloudCredentialsStatus().catch(() => null));
      setCloudReport(await cloudStatus().catch(() => null));
      onNotify("success", t("settings.cloud.driveConnectedTitle"), t("settings.cloud.driveConnectedToast"));
    } catch (reason) {
      const message = messageOf(reason) ?? t("settings.cloud.driveAuthError");
      setDriveError(message);
      onNotify("error", t("settings.cloud.driveConnectErrorTitle"), message);
    } finally {
      setConnectingDrive(false);
    }
  }

  async function disconnectDrive() {
    setDisconnectingDrive(true);
    setDriveError(null);
    try {
      const updated = await disconnectGoogleDrive();
      onConfig(updated);
      setCloudForm(updated.cloud);
      setCredentials(await cloudCredentialsStatus().catch(() => null));
      setCloudReport(await cloudStatus().catch(() => null));
      onNotify("success", t("settings.cloud.driveDisconnectedTitle"), t("settings.cloud.driveDisconnectedBody"));
    } catch (reason) {
      const message = messageOf(reason) ?? t("settings.cloud.driveSignOutError");
      setDriveError(message);
      onNotify("error", t("settings.cloud.driveDisconnectErrorTitle"), message);
    } finally {
      setDisconnectingDrive(false);
    }
  }

  useEffect(() => {
    if (!manifest?.available || manifestBusy) return;
    const updated = manifest.updatedAt ? Date.parse(manifest.updatedAt) : 0;
    const stale = !updated || Date.now() - updated > 1000 * 60 * 60 * 24 * 7;
    if (!stale) return;
    void downloadManifest();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [manifest?.available, manifest?.updatedAt]);

  async function downloadManifest() {
    setManifestBusy(true);
    try {
      const status = await refreshLudusaviManifest();
      setManifest(status);
      onNotify(
        "success",
        t("settings.manifest.downloadedTitle"),
        `${t(status.gameCount === 1 ? "settings.manifest.gamesMapped_one" : "settings.manifest.gamesMapped_other", { count: status.gameCount })} · ${formatBytes(status.size)}`
      );
    } catch (reason) {
      onNotify("error", t("settings.manifest.downloadErrorTitle"), typeof reason === "string" ? reason : undefined);
    } finally {
      setManifestBusy(false);
    }
  }

  async function storeCredentials() {
    if (credentialsDraft.trim().length < 10) {
      onNotify("error", t("settings.cloud.credentialsEmptyTitle"), t("settings.cloud.credentialsEmptyBody"));
      return;
    }
    setSavingCredentials(true);
    try {
      setCredentials(await setCloudCredentials(credentialsDraft.trim()));
      setCredentialsDraft("");
      setCloudReport(await cloudStatus().catch(() => null));
      onNotify("success", t("settings.cloud.credentialsSavedTitle"), t("settings.cloud.credentialsSavedBody"));
    } catch (reason) {
      onNotify("error", t("settings.cloud.credentialsSaveErrorTitle"), typeof reason === "string" ? reason : undefined);
    } finally {
      setSavingCredentials(false);
    }
  }

  async function clearCredentials() {
    if (!window.confirm(t("settings.cloud.credentialsRemoveConfirm"))) return;
    setSavingCredentials(true);
    try {
      setCredentials(await removeCloudCredentials());
      onNotify("success", t("settings.cloud.credentialsRemovedTitle"));
    } catch (reason) {
      onNotify("error", t("settings.cloud.credentialsRemoveErrorTitle"), typeof reason === "string" ? reason : undefined);
    } finally {
      setSavingCredentials(false);
    }
  }

  async function storeKey() {
    if (key.trim().length < 16) {
      onNotify("error", t("settings.grid.tooShortTitle"), t("settings.grid.tooShortBody"));
      return;
    }
    setSavingKey(true);
    try {
      const status = await setSteamGridDbKey(key.trim());
      onGridStatus(status);
      setKey("");
      onNotify("success", t("settings.grid.savedTitle"), t("settings.grid.savedBody"));
      await onLibraryRefresh();
    } catch (reason) {
      onNotify("error", t("settings.grid.saveErrorTitle"), typeof reason === "string" ? reason : t("settings.grid.saveKeyErrorHint"));
    } finally {
      setSavingKey(false);
    }
  }

  async function clearKey() {
    if (!window.confirm(t("settings.grid.removeConfirm"))) return;
    setSavingKey(true);
    try {
      onGridStatus(await removeSteamGridDbKey());
      onNotify("success", t("settings.grid.removedTitle"), t("settings.grid.removedBody"));
    } catch (reason) {
      onNotify("error", t("settings.grid.removeErrorTitle"), typeof reason === "string" ? reason : undefined);
    } finally {
      setSavingKey(false);
    }
  }

  async function persistSteam() {
    if (!steamForm) return;
    setSavingSteam(true);
    try {
      const updated = await saveSteamSettings(steamForm);
      onConfig(updated);
      onNotify("success", t("settings.steam.savedTitle"), t("settings.steam.savedBody"));
    } catch (reason) {
      onNotify("error", t("settings.steam.saveErrorTitle"), typeof reason === "string" ? reason : undefined);
    } finally {
      setSavingSteam(false);
    }
  }

  async function persistMetadata() {
    if (!metadataForm) return;
    setSavingMetadata(true);
    try {
      await saveMetadataSettings(metadataForm);
      onNotify("success", t("settings.artFilters.savedTitle"), t("settings.artFilters.savedBody"));
      await onLibraryRefresh();
    } catch (reason) {
      onNotify("error", t("settings.artFilters.saveErrorTitle"), typeof reason === "string" ? reason : undefined);
    } finally {
      setSavingMetadata(false);
    }
  }

  function updateKind(kind: "grid" | "hero" | "logo" | "icon", patch: Partial<MetadataConfig["grid"]>) {
    setMetadataForm((current) => {
      if (!current) return current;
      return { ...current, [kind]: { ...current[kind], ...patch } };
    });
  }

  const driveConnected = cloudForm?.remote === "gamesync-drive:";

  return (
    <div className="settings-page">
      <header className="page-header page-header--settings">
        <div>
          <div className="eyebrow">{t("settings.page.eyebrow")}</div>
          <h1>{t("settings.page.title")}</h1>
          <p className="page-subtitle">
            {t("settings.page.subtitle")}
          </p>
        </div>
      </header>

      <div className="settings-grid">
        <section className="settings-card">
          <div className="settings-card__heading">
            <span className="settings-icon"><Languages size={19} /></span>
            <div>
              <h2>{t("settings.language.title")}</h2>
              <p>{t("settings.language.description")}</p>
            </div>
          </div>
          <div className="settings-form settings-form--compact">
            <label>
              <span>{t("settings.language.label")}</span>
              <select
                value={locale}
                onChange={(event) => void setLocale(event.target.value as Locale)}
              >
                {LOCALES.map((option) => (
                  <option key={option} value={option}>
                    {LOCALE_LABELS[option]}
                  </option>
                ))}
              </select>
            </label>
          </div>
          <p className="settings-hint">{t("settings.language.hint")}</p>
        </section>

        <section className="settings-card settings-card--wide">
          <div className="settings-card__heading">
            <span className="settings-icon"><FolderPlus size={19} /></span>
            <div>
              <h2>{t("settings.folders.title")}</h2>
              <p>{t("settings.folders.description")}</p>
            </div>
            <button type="button" className="button button--primary button--small" onClick={onAddFolder} disabled={busy}>
              <FolderPlus size={15} />
              {t("settings.folders.add")}
            </button>
          </div>

          {config && config.manualFolders.length > 0 ? (
            <ul className="folder-list">
              {config.manualFolders.map((folder) => (
                <li key={folder}>
                  <span className="folder-list__icon"><FolderPlus size={16} /></span>
                  <span className="folder-list__name">
                    <strong>{folderName(folder)}</strong>
                    <small>{folder}</small>
                  </span>
                  <button
                    type="button"
                    className="icon-button icon-button--danger"
                    onClick={() => onRemoveFolder(folder)}
                    aria-label={t("settings.folders.removeAriaLabel", { name: folderName(folder) })}
                    title={t("settings.folders.removeTitle")}
                  >
                    <Trash2 size={16} />
                  </button>
                </li>
              ))}
            </ul>
          ) : (
            <div className="folder-empty">
              <FolderX size={22} />
              <p>{t("settings.folders.empty")}</p>
            </div>
          )}
        </section>

        <section className="settings-card">
          <div className="settings-card__heading">
            <span className="settings-icon"><Image size={19} /></span>
            <div>
              <h2>{t("settings.grid.title")}</h2>
              <p>{t("settings.grid.description")}</p>
            </div>
            <span className={`stage-tag ${gridStatus?.configured ? "stage-tag--ok" : ""}`}>
              {gridStatus?.configured ? <><CheckCircle2 size={12} /> {t("settings.grid.connected")}</> : t("settings.grid.disconnected")}
            </span>
          </div>
          {gridStatus?.configured ? (
            <div className="key-status">
              <span className="key-status__icon"><KeyRound size={17} /></span>
              <div>
                <strong>{t("settings.grid.keyStored")}</strong>
                <small>{t("settings.grid.keyStoredHint")}</small>
              </div>
              <button type="button" className="icon-button icon-button--danger" onClick={() => void clearKey()} disabled={savingKey} aria-label={t("settings.grid.keyRemoveAriaLabel")}>
                {savingKey ? <LoaderCircle size={15} className="spin" /> : <Trash2 size={15} />}
              </button>
            </div>
          ) : (
            <div className="settings-form">
              <label>
                <span>{t("settings.grid.keyLabel")}</span>
                <div className="input-with-icon">
                  <KeyRound size={15} />
                  <input
                    type="password"
                    value={key}
                    onChange={(event) => setKey(event.target.value)}
                    placeholder={t("settings.grid.keyPlaceholder")}
                    autoComplete="off"
                  />
                </div>
              </label>
              <button type="button" className="button button--primary button--small" onClick={() => void storeKey()} disabled={savingKey || !key.trim()}>
                {savingKey ? <LoaderCircle size={15} className="spin" /> : <Save size={15} />}
                {t("settings.grid.validate")}
              </button>
            </div>
          )}
          <p className="settings-hint">
            {t("settings.grid.hintBefore")} <strong>steamgriddb.com/api/v2</strong>{t("settings.grid.hintAfter")}
          </p>
        </section>

        <section className="settings-card">
          <div className="settings-card__heading">
            <span className="settings-icon"><MonitorUp size={19} /></span>
            <div>
              <h2>{t("settings.steam.title")}</h2>
              <p>{t("settings.steam.description")}</p>
            </div>
            <span className="stage-tag">{steamStatus?.steamFound ? t("settings.steam.tagDetected") : t("settings.steam.tagManual")}</span>
          </div>
          {steamForm && (
            <div className="settings-form settings-form--compact">
              <label>
                <span>{t("settings.steam.pathLabel")}</span>
                <input
                  value={steamForm.steamPath ?? ""}
                  onChange={(event) => setSteamForm({ ...steamForm, steamPath: event.target.value || null })}
                  placeholder={t("settings.steam.pathPlaceholder")}
                />
              </label>
              <label>
                <span>{t("settings.steam.idLabel")}</span>
                <input
                  value={steamForm.userId ?? ""}
                  onChange={(event) => setSteamForm({ ...steamForm, userId: event.target.value || null })}
                  placeholder={t("settings.steam.idPlaceholder")}
                />
              </label>
              <label className="check-row">
                <input type="checkbox" checked={steamForm.copyArtwork} onChange={(event) => setSteamForm({ ...steamForm, copyArtwork: event.target.checked })} />
                <span>{t("settings.steam.copyArtwork")}</span>
              </label>
              <label className="check-row">
                <input type="checkbox" checked={steamForm.backupBeforeWrite} onChange={(event) => setSteamForm({ ...steamForm, backupBeforeWrite: event.target.checked })} />
                <span>{t("settings.steam.backupBeforeWrite")}</span>
              </label>
              <label className="check-row">
                <input type="checkbox" checked={steamForm.protonEnabled} onChange={(event) => setSteamForm({ ...steamForm, protonEnabled: event.target.checked })} />
                <span>{t("settings.steam.protonEnabled")}</span>
              </label>
              <label>
                <span>{t("settings.steam.protonToolLabel")}</span>
                <input
                  value={steamForm.protonTool}
                  onChange={(event) => setSteamForm({ ...steamForm, protonTool: event.target.value })}
                  placeholder="proton_experimental"
                />
              </label>
              <button type="button" className="button button--primary button--small" onClick={() => void persistSteam()} disabled={savingSteam}>
                {savingSteam ? <LoaderCircle size={15} className="spin" /> : <Save size={15} />}
                {t("settings.steam.save")}
              </button>
            </div>
          )}
        </section>

        <section className="settings-card settings-card--wide">
          <div className="settings-card__heading">
            <span className="settings-icon"><Wand2 size={19} /></span>
            <div>
              <h2>{t("settings.artFilters.title")}</h2>
              <p>{t("settings.artFilters.description")}</p>
            </div>
            <span className="stage-tag">SteamGridDB</span>
          </div>
          {metadataForm && (
            <div className="art-filter-grid">
              {(["grid", "hero", "logo", "icon"] as const).map((kind) => (
                <div className="art-filter" key={kind}>
                  <strong>{t(`settings.artFilters.kinds.${kind}`)}</strong>
                  <label>
                    <span>{t("settings.artFilters.dimensions")}</span>
                    <input
                      value={metadataForm[kind].dimensions.join(", ")}
                      onChange={(event) => updateKind(kind, { dimensions: parseDimensions(event.target.value) })}
                      placeholder="600x900"
                    />
                  </label>
                  <label className="check-row check-row--small">
                    <input type="checkbox" checked={metadataForm[kind].nsfw} onChange={(event) => updateKind(kind, { nsfw: event.target.checked })} />
                    <span>{t("settings.artFilters.allowNsfw")}</span>
                  </label>
                </div>
              ))}
            </div>
          )}
          {metadataForm && (
            <div className="art-filter-footer">
              <label className="check-row">
                <input type="checkbox" checked={metadataForm.autoApplyBest} onChange={(event) => setMetadataForm({ ...metadataForm, autoApplyBest: event.target.checked })} />
                <span>{t("settings.artFilters.autoApply")}</span>
              </label>
              <button type="button" className="button button--primary button--small" onClick={() => void persistMetadata()} disabled={savingMetadata}>
                {savingMetadata ? <LoaderCircle size={15} className="spin" /> : <Save size={15} />}
                {t("settings.artFilters.save")}
              </button>
            </div>
          )}
        </section>

        <section className="settings-card">
          <div className="settings-card__heading">
            <span className="settings-icon"><Database size={19} /></span>
            <div>
              <h2>{t("settings.manifest.title")}</h2>
              <p>{t("settings.manifest.description")}</p>
            </div>
            <span className={`stage-tag ${manifest?.available ? "stage-tag--ok" : ""}`}>
              {manifest?.available ? <><CheckCircle2 size={12} /> {manifest.gameCount.toLocaleString("pt-BR")}</> : t("settings.manifest.notDownloaded")}
            </span>
          </div>
          {manifest?.available ? (
            <div className="key-status">
              <span className="key-status__icon"><Database size={17} /></span>
              <div>
                <strong>{t(manifest.gameCount === 1 ? "settings.manifest.gamesMapped_one" : "settings.manifest.gamesMapped_other", { count: manifest.gameCount })}</strong>
                <small>{formatBytes(manifest.size)} · {manifest.updatedAt ? t("settings.manifest.updatedAt", { when: formatAbsoluteDate(manifest.updatedAt) }) : t("time.unknownDate")}</small>
              </div>
            </div>
          ) : (
            <div className="folder-empty">
              <Download size={22} />
              <p>{t("settings.manifest.empty")}</p>
            </div>
          )}
          <div className="settings-inline-actions">
            <button type="button" className="button button--primary button--small" onClick={() => void downloadManifest()} disabled={manifestBusy}>
              {manifestBusy ? <LoaderCircle size={15} className="spin" /> : <Download size={15} />}
              {manifest?.available ? t("settings.manifest.refresh") : t("settings.manifest.download")}
            </button>
            <button type="button" className="icon-button" onClick={() => void refreshInfrastructure()} aria-label={t("settings.manifest.refreshStatusAriaLabel")}>
              <RefreshCw size={15} />
            </button>
          </div>
          <p className="settings-hint">
            {t("settings.manifest.hint")}
          </p>
        </section>

        <section ref={cloudSectionRef} id="cloud-sync" className="settings-card settings-card--wide cloud-settings">
          <div className="settings-card__heading">
            <span className="settings-icon"><Cloud size={19} /></span>
            <div>
              <h2>{t("settings.cloud.title")}</h2>
              <p>{t("settings.cloud.description")}</p>
            </div>
            <span className={`stage-tag ${cloudReport?.available ? "stage-tag--ok" : ""}`}>
              {cloudReport?.available ? <><CheckCircle2 size={12} /> {t("settings.cloud.rcloneReady")}</> : t("settings.cloud.rcloneMissing")}
            </span>
          </div>
          {cloudForm && (
            <div className="settings-form settings-form--compact">
              <div className={`cloud-connect ${driveConnected ? "is-connected" : ""}`}>
                <span className="cloud-connect__icon">
                  {driveConnected ? <CheckCircle2 size={22} /> : <Cloud size={22} />}
                </span>
                <div className="cloud-connect__copy">
                  <strong>{driveConnected ? t("settings.cloud.driveConnected") : t("settings.cloud.driveConnect")}</strong>
                  <span>
                    {driveConnected
                      ? t("settings.cloud.driveConnectedBody")
                      : t("settings.cloud.driveConnectBody")}
                  </span>
                </div>
                {driveConnected ? (
                  <div className="cloud-connect__actions">
                    <button
                      type="button"
                      className="button button--ghost button--tiny"
                      onClick={() => void connectDrive()}
                      disabled={connectingDrive || disconnectingDrive || savingCloud}
                    >
                      {connectingDrive ? <LoaderCircle size={14} className="spin" /> : <RefreshCw size={14} />}
                      {connectingDrive ? t("settings.cloud.waiting") : t("settings.cloud.reconnect")}
                    </button>
                    <button
                      type="button"
                      className="button button--secondary button--small"
                      onClick={() => void disconnectDrive()}
                      disabled={connectingDrive || disconnectingDrive || savingCloud}
                    >
                      {disconnectingDrive ? <LoaderCircle size={15} className="spin" /> : <LogOut size={15} />}
                      {disconnectingDrive ? t("settings.cloud.signingOut") : t("settings.cloud.signOut")}
                    </button>
                  </div>
                ) : (
                  <button
                    type="button"
                    className="button button--primary button--small"
                    onClick={() => void connectDrive()}
                    disabled={connectingDrive || disconnectingDrive || savingCloud}
                  >
                    {connectingDrive ? <LoaderCircle size={16} className="spin" /> : <LogIn size={16} />}
                    {connectingDrive ? t("settings.cloud.waiting") : t("settings.cloud.connectGoogle")}
                  </button>
                )}
              </div>

              {connectingDrive && (
                <div className="cloud-wait" role="status">
                  <LoaderCircle size={18} className="spin" />
                  <div>
                    <strong>{t("settings.cloud.waitingTitle")}</strong>
                    <span>{t("settings.cloud.waitingBody")}</span>
                  </div>
                </div>
              )}

              {driveError && (
                <div className="cloud-error" role="alert">
                  <TriangleAlert size={18} />
                  <div>
                    <strong>{t("settings.cloud.connectErrorTitle")}</strong>
                    <p>{driveError}</p>
                  </div>
                  <button type="button" className="button button--ghost button--tiny" onClick={() => void connectDrive()} disabled={connectingDrive}>
                    {t("settings.cloud.retry")}
                  </button>
                </div>
              )}

              <div className="cloud-options">
                <label className="check-row">
                  <input type="checkbox" checked={cloudForm.enabled} onChange={(event) => setCloudForm({ ...cloudForm, enabled: event.target.checked })} />
                  <span>{t("settings.cloud.enableLabel")}</span>
                </label>
                <label className="check-row">
                  <input type="checkbox" checked={cloudForm.autoSync} onChange={(event) => setCloudForm({ ...cloudForm, autoSync: event.target.checked })} />
                  <span>{t("settings.cloud.autoSyncLabel")}</span>
                </label>
                <label className="check-row">
                  <input
                    type="checkbox"
                    checked={cloudForm.configSync}
                    onChange={(event) => setCloudForm({ ...cloudForm, configSync: event.target.checked })}
                  />
                  <span>{t("settings.cloud.configSyncLabel")}</span>
                </label>
              </div>

              <div className="settings-inline-actions">
                <button
                  type="button"
                  className="button button--secondary button--small"
                  onClick={() => void pushConfig()}
                  disabled={!driveConnected || configBusy !== null || savingCloud}
                >
                  {configBusy === "push" ? <LoaderCircle size={15} className="spin" /> : <CloudUpload size={15} />}
                  {t("settings.cloud.pushConfig")}
                </button>
                <button
                  type="button"
                  className="button button--ghost button--small"
                  onClick={() => void pullConfig()}
                  disabled={!driveConnected || configBusy !== null || savingCloud}
                >
                  {configBusy === "pull" ? <LoaderCircle size={15} className="spin" /> : <CloudDownload size={15} />}
                  {t("settings.cloud.pullConfig")}
                </button>
                <span className="cloud-runtime">
                  <Cloud size={13} />
                  {t("settings.cloud.configLocation", { folder: cloudForm.folder || "GameSync" })}
                </span>
              </div>

              <div className="settings-inline-actions">
                <button
                  type="button"
                  className="button button--primary button--small"
                  onClick={() => void backupAllSaves()}
                  disabled={backupBusy || busy}
                >
                  {backupBusy ? <LoaderCircle size={15} className="spin" /> : <PackageOpen size={15} />}
                  {backupBusy ? t("settings.cloud.backupRunning") : t("settings.cloud.backupAll")}
                </button>
                <span className="cloud-runtime">
                  <HardDrive size={13} />
                  {backupSummary ?? t("settings.cloud.backupHint")}
                </span>
              </div>

              <div className="settings-inline-actions">
                <button type="button" className="button button--secondary button--small" onClick={() => void persistCloud()} disabled={savingCloud}>
                  {savingCloud ? <LoaderCircle size={15} className="spin" /> : <Save size={15} />}
                  {t("settings.cloud.saveSettings")}
                </button>
                <span className="cloud-runtime">
                  <HardDrive size={13} />
                  {cloudReport?.version ?? cloudReport?.message ?? t("settings.cloud.checkingRclone")}
                </span>
              </div>

              <button
                type="button"
                className="cloud-advanced-toggle"
                aria-expanded={advancedOpen}
                onClick={() => setAdvancedOpen((current) => !current)}
              >
                <span>{t("settings.cloud.advanced")}</span>
                <small>{t("settings.cloud.advancedHint")}</small>
                <ChevronDown size={15} className={advancedOpen ? "is-open" : ""} />
              </button>

              {advancedOpen && (
                <div className="cloud-advanced">
                  <div className="settings-field-grid">
                    <label>
                      <span>{t("settings.cloud.providerLabel")}</span>
                      <select value={cloudForm.provider} onChange={(event) => setCloudForm({ ...cloudForm, provider: event.target.value })}>
                        {CLOUD_PROVIDERS.map((provider) => <option key={provider.id} value={provider.id}>{provider.labelKey ? t(provider.labelKey) : provider.label}</option>)}
                      </select>
                    </label>
                    <label>
                      <span>{t("settings.cloud.remoteLabel")}</span>
                      <input value={cloudForm.remote ?? ""} onChange={(event) => setCloudForm({ ...cloudForm, remote: event.target.value || null })} placeholder="gdrive:" />
                    </label>
                    <label>
                      <span>{t("settings.cloud.folderLabel")}</span>
                      <input value={cloudForm.folder} onChange={(event) => setCloudForm({ ...cloudForm, folder: event.target.value })} placeholder="GameSync" />
                    </label>
                    <label>
                      <span>{t("settings.cloud.keepVersionsLabel")}</span>
                      <input type="number" min={1} max={5} value={cloudForm.keepVersions} onChange={(event) => setCloudForm({ ...cloudForm, keepVersions: Number(event.target.value) || 1 })} />
                    </label>
                    <label>
                      <span>{t("settings.cloud.rclonePathLabel")}</span>
                      <input value={cloudForm.rclonePath ?? ""} onChange={(event) => setCloudForm({ ...cloudForm, rclonePath: event.target.value || null })} placeholder={t("settings.cloud.rclonePathPlaceholder")} />
                    </label>
                    <label>
                      <span>{t("settings.cloud.remoteConfigLabel")}</span>
                      <input value={cloudForm.remoteConfigPath ?? ""} onChange={(event) => setCloudForm({ ...cloudForm, remoteConfigPath: event.target.value || null })} placeholder={t("settings.cloud.remoteConfigPlaceholder")} />
                    </label>
                  </div>

                  <div className="settings-divider" />

                  <div className="settings-subheading">
                    <div>
                      <h3>{t("settings.cloud.credentialsTitle")}</h3>
                      <p>{t("settings.cloud.credentialsDescription")}</p>
                    </div>
                    <span className={`stage-tag ${credentials?.configured ? "stage-tag--ok" : ""}`}>
                      {credentials?.configured ? <><ShieldCheck size={12} /> {t("settings.cloud.inVault")}</> : t("settings.cloud.notConfigured")}
                    </span>
                  </div>
                  {credentials?.configured ? (
                    <div className="key-status">
                      <span className="key-status__icon"><KeyRound size={17} /></span>
                      <div>
                        <strong>{t("settings.cloud.credentialsStored")}</strong>
                        <small>{t("settings.cloud.credentialsSourceHint", { source: credentials.source ?? t("settings.cloud.credentialsSource") })}</small>
                      </div>
                      <button type="button" className="icon-button icon-button--danger" onClick={() => void clearCredentials()} disabled={savingCredentials} aria-label={t("settings.cloud.credentialsRemoveAriaLabel")}>
                        {savingCredentials ? <LoaderCircle size={15} className="spin" /> : <Trash2 size={15} />}
                      </button>
                    </div>
                  ) : (
                    <div className="settings-form">
                      <label>
                        <span>{t("settings.cloud.credentialsLabel")}</span>
                        <textarea
                          rows={5}
                          value={credentialsDraft}
                          onChange={(event) => setCredentialsDraft(event.target.value)}
                          placeholder="[gdrive]\ntype = drive\nscope = drive\ntoken = { ... }"
                          spellCheck={false}
                        />
                      </label>
                      <button type="button" className="button button--primary button--small" onClick={() => void storeCredentials()} disabled={savingCredentials || !credentialsDraft.trim()}>
                        {savingCredentials ? <LoaderCircle size={15} className="spin" /> : <Save size={15} />}
                        {t("settings.grid.validate")}
                      </button>
                    </div>
                  )}
                  <p className="settings-hint">
                    {t("settings.cloud.credentialsHintBefore")} <strong>rclone config</strong>{t("settings.cloud.credentialsHintAfter")}
                  </p>
                </div>
              )}
            </div>
          )}
        </section>

        <section className="settings-card">
          <div className="settings-card__heading">
            <span className="settings-icon"><PackageOpen size={19} /></span>
            <div>
              <h2>{t("settings.zip.title")}</h2>
              <p>{t("settings.zip.description")}</p>
            </div>
            <span className="stage-tag stage-tag--ok">{t("settings.zip.available")}</span>
          </div>
          <p className="settings-hint">
            {t("settings.zip.hintBefore")} <strong>{t("settings.zip.importAction")}</strong> {t("settings.zip.hintMiddle")} <strong>{t("settings.zip.exportAction")}</strong>{t("settings.zip.hintAfter")}
          </p>
        </section>

        <section className="settings-card settings-card--wide settings-card--about">
          <div className="settings-card__heading">
            <span className="settings-icon"><ShieldCheck size={19} /></span>
            <div>
              <h2>{t("settings.about.title")}</h2>
              <p>{t("settings.about.description")}</p>
            </div>
          </div>
          <p className="settings-hint">
            {t("settings.about.hint")}
          </p>
          <div className="credits">
            <p className="credits__line">
              <strong>{t("settings.about.authorLabel")}</strong> JonyGOi (Jony)
            </p>
            <p className="credits__line">
              <strong>{t("settings.about.creditNameLabel")}</strong> {t("settings.about.creditName")}
            </p>
            <p className="credits__line">
              <strong>{t("settings.about.savesManifestLabel")}</strong> {t("settings.about.savesManifest")}
            </p>
            <p className="credits__line">
              <strong>{t("settings.about.cloudAndRemotesLabel")}</strong> {t("settings.about.cloudAndRemotes")} · <strong>{t("settings.about.artworkLabel")}</strong> {t("settings.about.artworkSources")}
            </p>
          </div>
          <button type="button" className="button button--ghost button--small" onClick={onShowOnboarding}>
            <Wand2 size={15} /> {t("settings.about.showOnboarding")}
          </button>
        </section>

        {(config?.metadata.hiddenGames.length ?? 0) > 0 && (
          <section className="settings-card">
            <div className="settings-card__heading">
              <span className="settings-icon"><EyeOff size={19} /></span>
              <div>
                <h2>{t("settings.hidden.title")}</h2>
                <p>
                  {t(config?.metadata.hiddenGames.length === 1 ? "settings.hidden.count_one" : "settings.hidden.count_other", { count: config?.metadata.hiddenGames.length ?? 0 })}
                </p>
              </div>
            </div>
            <p className="settings-hint">
              {t("settings.hidden.hint")}
            </p>
            <button type="button" className="button button--secondary button--small" onClick={onUnhideAll} disabled={busy}>
              <Eye size={15} /> {t("settings.hidden.showAll")}
            </button>
          </section>
        )}
      </div>
    </div>
  );
}
