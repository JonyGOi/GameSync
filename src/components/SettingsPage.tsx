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
import { formatAbsoluteDate, formatBytes, pluralize } from "../lib/format";

const CLOUD_PROVIDERS = [
  { id: "google-drive", label: "Google Drive" },
  { id: "dropbox", label: "Dropbox" },
  { id: "onedrive", label: "OneDrive" },
  { id: "s3", label: "Amazon S3 / compatível" },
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
      onNotify("success", "Nuvem configurada", "As próximas sincronizações usam estes ajustes.");
    } catch (reason) {
      onNotify("error", "Não foi possível salvar a nuvem", typeof reason === "string" ? reason : undefined);
    } finally {
      setSavingCloud(false);
    }
  }

  async function pushConfig() {
    setConfigBusy("push");
    try {
      const report = await cloudConfigPush();
      onNotify("success", "Configuração no Drive", report.message);
    } catch (reason) {
      onNotify("error", "Não foi possível enviar a configuração", messageOf(reason));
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
        onNotify("success", "Configuração atualizada", result.message);
      } else {
        onNotify("info", "Nada para buscar", result.message);
      }
    } catch (reason) {
      onNotify("error", "Não foi possível buscar a configuração", messageOf(reason));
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
        `${report.snapshots} snapshot(s) de ${report.games} jogo(s)`,
        `${report.files} arquivo(s), ${formatBytes(report.bytes)}`
      ];
      if (report.cloudReady) parts.push(`${report.uploaded} enviado(s) ao Drive`);
      const summary = parts.join(" · ");
      setBackupSummary(
        report.failures.length ? `${summary} — falhas: ${report.failures.join(" | ")}` : summary
      );
      await onLibraryRefresh();
      onNotify(
        report.failures.length ? "error" : "success",
        "Backup dos saves",
        report.failures.length ? report.failures[0] : summary
      );
    } catch (reason) {
      onNotify("error", "O backup falhou", messageOf(reason));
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
      onNotify("success", "Google Drive conectado", "O remote gamesync-drive está pronto para enviar e baixar saves.");
    } catch (reason) {
      const message = messageOf(reason) ?? "Não foi possível abrir a autorização do Google.";
      setDriveError(message);
      onNotify("error", "Não foi possível conectar o Google Drive", message);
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
      onNotify("success", "Google Drive desconectado", "O token do Google foi removido deste computador.");
    } catch (reason) {
      const message = messageOf(reason) ?? "Não foi possível sair da conta do Google Drive.";
      setDriveError(message);
      onNotify("error", "Não foi possível desconectar o Google Drive", message);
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
        "Manifesto Ludusavi atualizado",
        `${pluralize(status.gameCount, "jogo mapeado", "jogos mapeados")} · ${formatBytes(status.size)}`
      );
    } catch (reason) {
      onNotify("error", "Não foi possível baixar o manifesto", typeof reason === "string" ? reason : undefined);
    } finally {
      setManifestBusy(false);
    }
  }

  async function storeCredentials() {
    if (credentialsDraft.trim().length < 10) {
      onNotify("error", "Configuração vazia", "Cole o conteúdo do rclone.conf com pelo menos um remote.");
      return;
    }
    setSavingCredentials(true);
    try {
      setCredentials(await setCloudCredentials(credentialsDraft.trim()));
      setCredentialsDraft("");
      setCloudReport(await cloudStatus().catch(() => null));
      onNotify("success", "Credenciais guardadas", "O rclone.conf foi salvo no cofre do sistema.");
    } catch (reason) {
      onNotify("error", "Não foi possível guardar", typeof reason === "string" ? reason : undefined);
    } finally {
      setSavingCredentials(false);
    }
  }

  async function clearCredentials() {
    if (!window.confirm("Remover as credenciais do rclone do cofre do sistema?")) return;
    setSavingCredentials(true);
    try {
      setCredentials(await removeCloudCredentials());
      onNotify("success", "Credenciais removidas");
    } catch (reason) {
      onNotify("error", "Não foi possível remover", typeof reason === "string" ? reason : undefined);
    } finally {
      setSavingCredentials(false);
    }
  }

  async function storeKey() {
    if (key.trim().length < 16) {
      onNotify("error", "Chave muito curta", "Cole a chave completa gerada em steamgriddb.com/api/v2.");
      return;
    }
    setSavingKey(true);
    try {
      const status = await setSteamGridDbKey(key.trim());
      onGridStatus(status);
      setKey("");
      onNotify("success", "SteamGridDB conectada", "A chave foi validada e guardada no cofre do sistema.");
      await onLibraryRefresh();
    } catch (reason) {
      onNotify("error", "Não foi possível validar a chave", typeof reason === "string" ? reason : "Confira a chave e a conexão.");
    } finally {
      setSavingKey(false);
    }
  }

  async function clearKey() {
    if (!window.confirm("Remover a chave da SteamGridDB do cofre do sistema?")) return;
    setSavingKey(true);
    try {
      onGridStatus(await removeSteamGridDbKey());
      onNotify("success", "Chave removida", "A SteamGridDB foi desconectada.");
    } catch (reason) {
      onNotify("error", "Não foi possível remover a chave", typeof reason === "string" ? reason : undefined);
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
      onNotify("success", "Preferências da Steam guardadas", "As próximas escritas usam estas opções.");
    } catch (reason) {
      onNotify("error", "Não foi possível salvar", typeof reason === "string" ? reason : undefined);
    } finally {
      setSavingSteam(false);
    }
  }

  async function persistMetadata() {
    if (!metadataForm) return;
    setSavingMetadata(true);
    try {
      await saveMetadataSettings(metadataForm);
      onNotify("success", "Filtros de arte guardados", "As galerias passam a usar estes filtros.");
      await onLibraryRefresh();
    } catch (reason) {
      onNotify("error", "Não foi possível salvar os filtros", typeof reason === "string" ? reason : undefined);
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
          <div className="eyebrow">Preferências</div>
          <h1>Configurações</h1>
          <p className="page-subtitle">
            Chaves ficam no cofre do sistema. Nada de senha ou token em texto puro.
          </p>
        </div>
      </header>

      <div className="settings-grid">
        <section className="settings-card settings-card--wide">
          <div className="settings-card__heading">
            <span className="settings-icon"><FolderPlus size={19} /></span>
            <div>
              <h2>Pastas manuais</h2>
              <p>Adicione jogos que não foram instalados por um launcher conhecido.</p>
            </div>
            <button type="button" className="button button--primary button--small" onClick={onAddFolder} disabled={busy}>
              <FolderPlus size={15} />
              Adicionar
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
                    aria-label={`Remover ${folderName(folder)}`}
                    title="Remover pasta"
                  >
                    <Trash2 size={16} />
                  </button>
                </li>
              ))}
            </ul>
          ) : (
            <div className="folder-empty">
              <FolderX size={22} />
              <p>Nenhuma pasta manual adicionada.</p>
            </div>
          )}
        </section>

        <section className="settings-card">
          <div className="settings-card__heading">
            <span className="settings-icon"><Image size={19} /></span>
            <div>
              <h2>SteamGridDB</h2>
              <p>Capas, heroes, logos e ícones.</p>
            </div>
            <span className={`stage-tag ${gridStatus?.configured ? "stage-tag--ok" : ""}`}>
              {gridStatus?.configured ? <><CheckCircle2 size={12} /> Conectada</> : "Não conectada"}
            </span>
          </div>
          {gridStatus?.configured ? (
            <div className="key-status">
              <span className="key-status__icon"><KeyRound size={17} /></span>
              <div>
                <strong>Chave guardada no cofre</strong>
                <small>Windows Credential Manager · Secret Service no Linux</small>
              </div>
              <button type="button" className="icon-button icon-button--danger" onClick={() => void clearKey()} disabled={savingKey} aria-label="Remover chave">
                {savingKey ? <LoaderCircle size={15} className="spin" /> : <Trash2 size={15} />}
              </button>
            </div>
          ) : (
            <div className="settings-form">
              <label>
                <span>Chave da API v2</span>
                <div className="input-with-icon">
                  <KeyRound size={15} />
                  <input
                    type="password"
                    value={key}
                    onChange={(event) => setKey(event.target.value)}
                    placeholder="Cole sua chave da SteamGridDB"
                    autoComplete="off"
                  />
                </div>
              </label>
              <button type="button" className="button button--primary button--small" onClick={() => void storeKey()} disabled={savingKey || !key.trim()}>
                {savingKey ? <LoaderCircle size={15} className="spin" /> : <Save size={15} />}
                Validar e guardar
              </button>
            </div>
          )}
          <p className="settings-hint">
            Obtenha uma chave gratuita em <strong>steamgriddb.com/api/v2</strong>. Ela nunca é gravada no config.json.
          </p>
        </section>

        <section className="settings-card">
          <div className="settings-card__heading">
            <span className="settings-icon"><MonitorUp size={19} /></span>
            <div>
              <h2>Steam</h2>
              <p>Atalhos, capas e Proton.</p>
            </div>
            <span className="stage-tag">{steamStatus?.steamFound ? "Detectada" : "Manual"}</span>
          </div>
          {steamForm && (
            <div className="settings-form settings-form--compact">
              <label>
                <span>Caminho da Steam</span>
                <input
                  value={steamForm.steamPath ?? ""}
                  onChange={(event) => setSteamForm({ ...steamForm, steamPath: event.target.value || null })}
                  placeholder="Detectar automaticamente"
                />
              </label>
              <label>
                <span>Steam ID (opcional)</span>
                <input
                  value={steamForm.userId ?? ""}
                  onChange={(event) => setSteamForm({ ...steamForm, userId: event.target.value || null })}
                  placeholder="Perfil mais recente"
                />
              </label>
              <label className="check-row">
                <input type="checkbox" checked={steamForm.copyArtwork} onChange={(event) => setSteamForm({ ...steamForm, copyArtwork: event.target.checked })} />
                <span>Copiar artes do GameSync para a grade da Steam</span>
              </label>
              <label className="check-row">
                <input type="checkbox" checked={steamForm.backupBeforeWrite} onChange={(event) => setSteamForm({ ...steamForm, backupBeforeWrite: event.target.checked })} />
                <span>Criar backup antes de alterar arquivos da Steam</span>
              </label>
              <label className="check-row">
                <input type="checkbox" checked={steamForm.protonEnabled} onChange={(event) => setSteamForm({ ...steamForm, protonEnabled: event.target.checked })} />
                <span>Preparar atalhos Windows para Proton no Linux</span>
              </label>
              <label>
                <span>Ferramenta Proton</span>
                <input
                  value={steamForm.protonTool}
                  onChange={(event) => setSteamForm({ ...steamForm, protonTool: event.target.value })}
                  placeholder="proton_experimental"
                />
              </label>
              <button type="button" className="button button--primary button--small" onClick={() => void persistSteam()} disabled={savingSteam}>
                {savingSteam ? <LoaderCircle size={15} className="spin" /> : <Save size={15} />}
                Guardar Steam
              </button>
            </div>
          )}
        </section>

        <section className="settings-card settings-card--wide">
          <div className="settings-card__heading">
            <span className="settings-icon"><Wand2 size={19} /></span>
            <div>
              <h2>Filtros automáticos de arte</h2>
              <p>Usados na escolha da melhor imagem e nas galerias por tipo.</p>
            </div>
            <span className="stage-tag">SteamGridDB</span>
          </div>
          {metadataForm && (
            <div className="art-filter-grid">
              {(["grid", "hero", "logo", "icon"] as const).map((kind) => (
                <div className="art-filter" key={kind}>
                  <strong>{kind === "grid" ? "Capas" : kind === "hero" ? "Heroes" : kind === "logo" ? "Logos" : "Ícones"}</strong>
                  <label>
                    <span>Dimensões</span>
                    <input
                      value={metadataForm[kind].dimensions.join(", ")}
                      onChange={(event) => updateKind(kind, { dimensions: parseDimensions(event.target.value) })}
                      placeholder="600x900"
                    />
                  </label>
                  <label className="check-row check-row--small">
                    <input type="checkbox" checked={metadataForm[kind].nsfw} onChange={(event) => updateKind(kind, { nsfw: event.target.checked })} />
                    <span>Permitir NSFW</span>
                  </label>
                </div>
              ))}
            </div>
          )}
          {metadataForm && (
            <div className="art-filter-footer">
              <label className="check-row">
                <input type="checkbox" checked={metadataForm.autoApplyBest} onChange={(event) => setMetadataForm({ ...metadataForm, autoApplyBest: event.target.checked })} />
                <span>Aplicar automaticamente a melhor arte ao encontrar um jogo</span>
              </label>
              <button type="button" className="button button--primary button--small" onClick={() => void persistMetadata()} disabled={savingMetadata}>
                {savingMetadata ? <LoaderCircle size={15} className="spin" /> : <Save size={15} />}
                Guardar filtros
              </button>
            </div>
          )}
        </section>

        <section className="settings-card">
          <div className="settings-card__heading">
            <span className="settings-icon"><Database size={19} /></span>
            <div>
              <h2>Manifesto Ludusavi</h2>
              <p>Mapeia nomes de jogos para pastas de save no Windows e no Proton.</p>
            </div>
            <span className={`stage-tag ${manifest?.available ? "stage-tag--ok" : ""}`}>
              {manifest?.available ? <><CheckCircle2 size={12} /> {manifest.gameCount.toLocaleString("pt-BR")}</> : "Não baixado"}
            </span>
          </div>
          {manifest?.available ? (
            <div className="key-status">
              <span className="key-status__icon"><Database size={17} /></span>
              <div>
                <strong>{pluralize(manifest.gameCount, "jogo mapeado", "jogos mapeados")}</strong>
                <small>{formatBytes(manifest.size)} · {manifest.updatedAt ? `atualizado ${formatAbsoluteDate(manifest.updatedAt)}` : "data desconhecida"}</small>
              </div>
            </div>
          ) : (
            <div className="folder-empty">
              <Download size={22} />
              <p>Nenhum manifesto local.</p>
            </div>
          )}
          <div className="settings-inline-actions">
            <button type="button" className="button button--primary button--small" onClick={() => void downloadManifest()} disabled={manifestBusy}>
              {manifestBusy ? <LoaderCircle size={15} className="spin" /> : <Download size={15} />}
              {manifest?.available ? "Atualizar manifesto" : "Baixar manifesto"}
            </button>
            <button type="button" className="icon-button" onClick={() => void refreshInfrastructure()} aria-label="Atualizar status">
              <RefreshCw size={15} />
            </button>
          </div>
          <p className="settings-hint">
            Fonte oficial: github.com/mtkennerly/ludusavi-manifest, mantido por mtkennerly. O GameSync baixa o manifesto sozinho na primeira vez e guarda o arquivo no cache local, então ele funciona offline. Ele já cobre os saves locais de jogos da Epic e de emuladores de Xbox.
          </p>
        </section>

        <section ref={cloudSectionRef} id="cloud-sync" className="settings-card settings-card--wide cloud-settings">
          <div className="settings-card__heading">
            <span className="settings-icon"><Cloud size={19} /></span>
            <div>
              <h2>Sincronização com a nuvem</h2>
              <p>Sincronize seus saves pelo Google Drive em um clique.</p>
            </div>
            <span className={`stage-tag ${cloudReport?.available ? "stage-tag--ok" : ""}`}>
              {cloudReport?.available ? <><CheckCircle2 size={12} /> rclone pronto</> : "rclone ausente"}
            </span>
          </div>
          {cloudForm && (
            <div className="settings-form settings-form--compact">
              <div className={`cloud-connect ${driveConnected ? "is-connected" : ""}`}>
                <span className="cloud-connect__icon">
                  {driveConnected ? <CheckCircle2 size={22} /> : <Cloud size={22} />}
                </span>
                <div className="cloud-connect__copy">
                  <strong>{driveConnected ? "Google Drive conectado" : "Entrar com o Google Drive"}</strong>
                  <span>
                    {driveConnected
                      ? "Sua conta está conectada e os saves já podem ser enviados para a nuvem. Clique em Sair para desconectar."
                      : "O navegador abre a tela de autorização do Google. O token fica guardado no cofre do sistema."}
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
                      {connectingDrive ? "Aguardando…" : "Reconectar"}
                    </button>
                    <button
                      type="button"
                      className="button button--secondary button--small"
                      onClick={() => void disconnectDrive()}
                      disabled={connectingDrive || disconnectingDrive || savingCloud}
                    >
                      {disconnectingDrive ? <LoaderCircle size={15} className="spin" /> : <LogOut size={15} />}
                      {disconnectingDrive ? "Saindo…" : "Sair"}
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
                    {connectingDrive ? "Aguardando…" : "Entrar com Google"}
                  </button>
                )}
              </div>

              {connectingDrive && (
                <div className="cloud-wait" role="status">
                  <LoaderCircle size={18} className="spin" />
                  <div>
                    <strong>Aguardando a autorização no navegador</strong>
                    <span>Se a aba não abrir, procure a janela do Google no navegador padrão. O GameSync continua aberto aqui.</span>
                  </div>
                </div>
              )}

              {driveError && (
                <div className="cloud-error" role="alert">
                  <TriangleAlert size={18} />
                  <div>
                    <strong>Não foi possível conectar</strong>
                    <p>{driveError}</p>
                  </div>
                  <button type="button" className="button button--ghost button--tiny" onClick={() => void connectDrive()} disabled={connectingDrive}>
                    Tentar de novo
                  </button>
                </div>
              )}

              <div className="cloud-options">
                <label className="check-row">
                  <input type="checkbox" checked={cloudForm.enabled} onChange={(event) => setCloudForm({ ...cloudForm, enabled: event.target.checked })} />
                  <span>Ativar sincronização de saves com a nuvem</span>
                </label>
                <label className="check-row">
                  <input type="checkbox" checked={cloudForm.autoSync} onChange={(event) => setCloudForm({ ...cloudForm, autoSync: event.target.checked })} />
                  <span>Enviar automaticamente ao criar um snapshot</span>
                </label>
                <label className="check-row">
                  <input
                    type="checkbox"
                    checked={cloudForm.configSync}
                    onChange={(event) => setCloudForm({ ...cloudForm, configSync: event.target.checked })}
                  />
                  <span>Guardar a configuração do app no Drive (busca ao abrir em outro PC)</span>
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
                  Enviar config
                </button>
                <button
                  type="button"
                  className="button button--ghost button--small"
                  onClick={() => void pullConfig()}
                  disabled={!driveConnected || configBusy !== null || savingCloud}
                >
                  {configBusy === "pull" ? <LoaderCircle size={15} className="spin" /> : <CloudDownload size={15} />}
                  Buscar config
                </button>
                <span className="cloud-runtime">
                  <Cloud size={13} />
                  Configuração fica em {cloudForm.folder || "GameSync"}/app/config.json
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
                  {backupBusy ? "Fazendo backup…" : "Backup de todos os saves"}
                </button>
                <span className="cloud-runtime">
                  <HardDrive size={13} />
                  {backupSummary ?? "Snapshot de cada jogo com save e envio ao Drive."}
                </span>
              </div>

              <div className="settings-inline-actions">
                <button type="button" className="button button--secondary button--small" onClick={() => void persistCloud()} disabled={savingCloud}>
                  {savingCloud ? <LoaderCircle size={15} className="spin" /> : <Save size={15} />}
                  Guardar ajustes
                </button>
                <span className="cloud-runtime">
                  <HardDrive size={13} />
                  {cloudReport?.version ?? cloudReport?.message ?? "Verificando rclone…"}
                </span>
              </div>

              <button
                type="button"
                className="cloud-advanced-toggle"
                aria-expanded={advancedOpen}
                onClick={() => setAdvancedOpen((current) => !current)}
              >
                <span>Avançado</span>
                <small>Provedor, remote, pastas, rclone e credenciais</small>
                <ChevronDown size={15} className={advancedOpen ? "is-open" : ""} />
              </button>

              {advancedOpen && (
                <div className="cloud-advanced">
                  <div className="settings-field-grid">
                    <label>
                      <span>Provedor</span>
                      <select value={cloudForm.provider} onChange={(event) => setCloudForm({ ...cloudForm, provider: event.target.value })}>
                        {CLOUD_PROVIDERS.map((provider) => <option key={provider.id} value={provider.id}>{provider.label}</option>)}
                      </select>
                    </label>
                    <label>
                      <span>Remote do rclone</span>
                      <input value={cloudForm.remote ?? ""} onChange={(event) => setCloudForm({ ...cloudForm, remote: event.target.value || null })} placeholder="gdrive:" />
                    </label>
                    <label>
                      <span>Pasta dentro do remote</span>
                      <input value={cloudForm.folder} onChange={(event) => setCloudForm({ ...cloudForm, folder: event.target.value })} placeholder="GameSync" />
                    </label>
                    <label>
                      <span>Versões mantidas (1–5)</span>
                      <input type="number" min={1} max={5} value={cloudForm.keepVersions} onChange={(event) => setCloudForm({ ...cloudForm, keepVersions: Number(event.target.value) || 1 })} />
                    </label>
                    <label>
                      <span>Caminho do rclone (opcional)</span>
                      <input value={cloudForm.rclonePath ?? ""} onChange={(event) => setCloudForm({ ...cloudForm, rclonePath: event.target.value || null })} placeholder="Detectar no PATH" />
                    </label>
                    <label>
                      <span>rclone.conf externo (opcional)</span>
                      <input value={cloudForm.remoteConfigPath ?? ""} onChange={(event) => setCloudForm({ ...cloudForm, remoteConfigPath: event.target.value || null })} placeholder="Usar credenciais do cofre" />
                    </label>
                  </div>

                  <div className="settings-divider" />

                  <div className="settings-subheading">
                    <div>
                      <h3>Credenciais do rclone</h3>
                      <p>O conteúdo de rclone.conf fica no cofre do sistema, nunca no config.json.</p>
                    </div>
                    <span className={`stage-tag ${credentials?.configured ? "stage-tag--ok" : ""}`}>
                      {credentials?.configured ? <><ShieldCheck size={12} /> No cofre</> : "Não configuradas"}
                    </span>
                  </div>
                  {credentials?.configured ? (
                    <div className="key-status">
                      <span className="key-status__icon"><KeyRound size={17} /></span>
                      <div>
                        <strong>Credenciais guardadas</strong>
                        <small>{credentials.source ?? "Cofre do sistema"} · remotes disponíveis para o rclone</small>
                      </div>
                      <button type="button" className="icon-button icon-button--danger" onClick={() => void clearCredentials()} disabled={savingCredentials} aria-label="Remover credenciais">
                        {savingCredentials ? <LoaderCircle size={15} className="spin" /> : <Trash2 size={15} />}
                      </button>
                    </div>
                  ) : (
                    <div className="settings-form">
                      <label>
                        <span>Conteúdo do rclone.conf</span>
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
                        Validar e guardar
                      </button>
                    </div>
                  )}
                  <p className="settings-hint">
                    Gere o arquivo com <strong>rclone config</strong> em qualquer máquina. Se o Google limitar o login automático, use esta opção para importar credenciais próprias.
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
              <h2>Backup em ZIP</h2>
              <p>Exporte e importe saves sem depender da nuvem.</p>
            </div>
            <span className="stage-tag stage-tag--ok">Disponível</span>
          </div>
          <p className="settings-hint">
            Use <strong>Importar ZIP</strong> na biblioteca ou selecione jogos e escolha <strong>Exportar ZIP</strong>. O arquivo inclui manifest.json, SHA-256 por arquivo e AES-256 opcional.
          </p>
        </section>

        <section className="settings-card settings-card--wide settings-card--about">
          <div className="settings-card__heading">
            <span className="settings-icon"><ShieldCheck size={19} /></span>
            <div>
              <h2>Sobre esta build</h2>
              <p>GameSync 1.3.10 · Tauri 2 + React · Windows e Linux</p>
            </div>
          </div>
          <p className="settings-hint">
            Biblioteca completa com capas da SteamGridDB, atalhos e Proton, snapshots e nuvem via rclone, backup ZIP e restauração seletiva.
          </p>
          <div className="credits">
            <p className="credits__line">
              <strong>Criado e mantido por</strong> JonyGOi (Jony)
            </p>
            <p className="credits__line">
              <strong>Nome nos créditos</strong> João Pedro Favoni Fernandes
            </p>
            <p className="credits__line">
              <strong>Manifesto de saves</strong> Ludusavi Manifest, de mtkennerly (dados públicos de saves)
            </p>
            <p className="credits__line">
              <strong>Nuvem e remotes</strong> rclone · <strong>Capas</strong> SteamGridDB, Steam, GOG, Wikipedia, YouTube
            </p>
          </div>
          <button type="button" className="button button--ghost button--small" onClick={onShowOnboarding}>
            <Wand2 size={15} /> Rever apresentação
          </button>
        </section>

        {(config?.metadata.hiddenGames.length ?? 0) > 0 && (
          <section className="settings-card">
            <div className="settings-card__heading">
              <span className="settings-icon"><EyeOff size={19} /></span>
              <div>
                <h2>Jogos ocultos</h2>
                <p>
                  {config?.metadata.hiddenGames.length}{" "}
                  {config?.metadata.hiddenGames.length === 1 ? "jogo escondido" : "jogos escondidos"} da biblioteca.
                </p>
              </div>
            </div>
            <p className="settings-hint">
              Os jogos continuam no PC e podem ser mostrados de novo a qualquer momento.
            </p>
            <button type="button" className="button button--secondary button--small" onClick={onUnhideAll} disabled={busy}>
              <Eye size={15} /> Mostrar todos de novo
            </button>
          </section>
        )}
      </div>
    </div>
  );
}
