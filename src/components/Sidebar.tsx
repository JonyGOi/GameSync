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
}

export function Sidebar({ page, onNavigate, gameCount }: SidebarProps) {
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

        <button type="button" className="nav-item is-future" disabled>
          <Cloud size={18} />
          <span>Sincronização</span>
          <span className="nav-soon">Etapa 4</span>
        </button>

        <button type="button" className="nav-item is-future" disabled>
          <FolderInput size={18} />
          <span>Backup ZIP</span>
          <span className="nav-soon">Etapa 4</span>
        </button>
      </nav>

      <div className="sidebar-spacer" />

      <div className="build-card">
        <div className="build-card__top">
          <span className="build-icon"><Sparkles size={15} /></span>
          <span>Etapa 2 de 6</span>
        </div>
        <strong>Artes e atalhos</strong>
        <p>SteamGridDB, capas na grade e suporte a Proton.</p>
        <div className="build-progress">
          <span style={{ width: "33.3%" }} />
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
      <div className="sidebar-version">GameSync v0.2.0</div>
    </aside>
  );
}