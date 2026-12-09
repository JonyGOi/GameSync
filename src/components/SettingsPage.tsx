import { useEffect, useState } from "react";
import {
  CheckCircle2,
  Cloud,
  Eye,
  FolderPlus,
  FolderX,
  Image,
  KeyRound,
  LoaderCircle,
  MonitorUp,
  PackageOpen,
  Save,
  ShieldCheck,
  Trash2,
  Wand2
} from "lucide-react";
import type { AppConfig, MetadataConfig, SteamConfig, SteamGridDbStatus, SteamStatus } from "../types";
import { folderName } from "../lib/format";
import { parseDimensions } from "../lib/format";
import {
  removeSteamGridDbKey,
  saveMetadataSettings,
  saveSteamSettings,
  setSteamGridDbKey
} from "../lib/api";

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
  onNotify
}: SettingsPageProps) {
  const [key, setKey] = useState("");
  const [savingKey, setSavingKey] = useState(false);
  const [steamForm, setSteamForm] = useState<SteamConfig | null>(config?.steam ?? null);
  const [savingSteam, setSavingSteam] = useState(false);
  const [metadataForm, setMetadataForm] = useState<MetadataConfig | null>(config?.metadata ?? null);
  const [savingMetadata, setSavingMetadata] = useState(false);

  useEffect(() => {
    if (config?.steam) setSteamForm(config.steam);
    if (config?.metadata) setMetadataForm(config.metadata);
  }, [config]);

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

        <section className="settings-card is-locked">
          <div className="settings-card__heading">
            <span className="settings-icon"><Cloud size={19} /></span>
            <div>
              <h2>Sincronização</h2>
              <p>Google Drive, Dropbox, OneDrive, S3 e WebDAV.</p>
            </div>
            <span className="stage-tag">Etapa 3</span>
          </div>
          <p className="settings-hint">
            O rclone será embutido no app com login guiado e criptografia dos saves.
          </p>
        </section>

        <section className="settings-card is-locked">
          <div className="settings-card__heading">
            <span className="settings-icon"><PackageOpen size={19} /></span>
            <div>
              <h2>Backup em ZIP</h2>
              <p>Exporte e importe saves sem depender da nuvem.</p>
            </div>
            <span className="stage-tag">Etapa 4</span>
          </div>
          <p className="settings-hint">
            Inclui manifest, verificação SHA-256, AES-256 e proteção contra path traversal.
          </p>
        </section>

        <section className="settings-card settings-card--wide settings-card--about">
          <div className="settings-card__heading">
            <span className="settings-icon"><ShieldCheck size={19} /></span>
            <div>
              <h2>Sobre esta build</h2>
              <p>GameSync 0.2.0 · Tauri 2 + React · Windows e Linux</p>
            </div>
          </div>
          <p className="settings-hint">
            Etapa 2 concluída: artes da SteamGridDB, atalhos binários da Steam, Proton e backups automáticos.
          </p>
        </section>
      </div>
    </div>
  );
}
