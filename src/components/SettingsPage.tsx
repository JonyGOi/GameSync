import {
  Cloud,
  FolderPlus,
  FolderX,
  Image,
  KeyRound,
  PackageOpen,
  ShieldCheck,
  Trash2
} from "lucide-react";
import type { AppConfig } from "../types";
import { folderName } from "../lib/format";

interface SettingsPageProps {
  config: AppConfig | null;
  busy: boolean;
  onAddFolder: () => void;
  onRemoveFolder: (path: string) => void;
}

export function SettingsPage({ config, busy, onAddFolder, onRemoveFolder }: SettingsPageProps) {
  return (
    <div className="settings-page">
      <header className="page-header page-header--settings">
        <div>
          <div className="eyebrow">Preferências</div>
          <h1>Configurações</h1>
          <p className="page-subtitle">
            Ajuste as fontes da biblioteca e prepare o GameSync para as próximas etapas.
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

        <section className="settings-card is-locked">
          <div className="settings-card__heading">
            <span className="settings-icon"><Image size={19} /></span>
            <div>
              <h2>SteamGridDB</h2>
              <p>Capas, heroes, logos e ícones.</p>
            </div>
            <span className="stage-tag">Etapa 2</span>
          </div>
          <div className="locked-preview">
            <KeyRound size={16} />
            <span>Chave de API</span>
            <code>sua-chave-fica-aqui</code>
          </div>
          <p className="settings-hint">
            A chave será guardada no cofre do sistema, nunca em texto puro.
          </p>
        </section>

        <section className="settings-card is-locked">
          <div className="settings-card__heading">
            <span className="settings-icon"><Cloud size={19} /></span>
            <div>
              <h2>Sincronização</h2>
              <p>Google Drive, Dropbox, OneDrive, S3 e WebDAV.</p>
            </div>
            <span className="stage-tag">Etapa 4</span>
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
              <p>GameSync 0.1.0 · Tauri 2 + React · Windows e Linux</p>
            </div>
          </div>
          <p className="settings-hint">
            Etapa 1 concluída: descoberta de jogos, leitura de manifestos e biblioteca local.
            Os dados de seleção e integrações serão adicionados nas próximas etapas.
          </p>
        </section>
      </div>
    </div>
  );
}
