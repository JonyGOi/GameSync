import {
  Cloud,
  FolderInput,
  Gamepad2,
  LibraryBig,
  Settings2,
  Sparkles
} from "lucide-react";
import { Brand } from "./Brand";

export type Page = "library" | "steam" | "settings";

interface SidebarProps {
  page: Page;
  onNavigate: (page: Page) => void;
  gameCount: number;
  onBackupZip: () => void;
  onCloud: () => void;
}

export function Sidebar({ page, onNavigate, gameCount, onBackupZip, onCloud }: SidebarProps) {
  return (
    <aside className="sidebar">
      <Brand />

      <div className="sidebar-section-label">Biblioteca</div>
      <nav className="sidebar-nav" aria-label="Navegação principal">
        <button
          type="button"
          className={`nav-item ${page === "library" ? "is-active" : ""}`}
          onClick={() => onNavigate("library")}
        >
          <LibraryBig size={18} />
          <span>Meus jogos</span>
          <span className="nav-count">{gameCount}</span>
        </button>

        <button
          type="button"
          className={`nav-item ${page === "steam" ? "is-active" : ""}`}
          onClick={() => onNavigate("steam")}
        >
          <Gamepad2 size={18} />
          <span>Atalhos Steam</span>
        </button>

        <button type="button" className="nav-item" onClick={onCloud} aria-label="Sincronização">
          <Cloud size={18} />
          <span>Sincronização</span>
        </button>

        <button type="button" className="nav-item" onClick={onBackupZip} aria-label="Backup ZIP">
          <FolderInput size={18} />
          <span>Backup ZIP</span>
        </button>
      </nav>

      <div className="sidebar-spacer" />

      <div className="build-card">
        <div className="build-card__top">
          <span className="build-icon"><Sparkles size={15} /></span>
          <span>Versão 1.0</span>
        </div>
        <strong>Tudo pronto</strong>
        <p>Capas, atalhos Steam, saves na nuvem e backup ZIP.</p>
        <div className="build-progress">
          <span style={{ width: "100%" }} />
        </div>
      </div>

      <button
        type="button"
        className={`nav-item settings-link ${page === "settings" ? "is-active" : ""}`}
        onClick={() => onNavigate("settings")}
      >
        <Settings2 size={18} />
        <span>Configurações</span>
      </button>
      <div className="sidebar-version">GameSync v{__APP_VERSION__}</div>
    </aside>
  );
}