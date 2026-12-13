import {
  Cloud,
  FolderInput,
  Gamepad2,
  LibraryBig,
  Settings2,
  Sparkles
} from "lucide-react";
import { Brand } from "./Brand";
import { useI18n } from "../lib/i18n";

export type Page = "library" | "steam" | "settings";

interface SidebarProps {
  page: Page;
  onNavigate: (page: Page) => void;
  gameCount: number;
  onBackupZip: () => void;
  onCloud: () => void;
}

export function Sidebar({ page, onNavigate, gameCount, onBackupZip, onCloud }: SidebarProps) {
  const { t } = useI18n();

  return (
    <aside className="sidebar">
      <Brand />

      <div className="sidebar-section-label">{t("sidebar.section.library")}</div>
      <nav className="sidebar-nav" aria-label={t("sidebar.nav.ariaLabel")}>
        <button
          type="button"
          className={`nav-item ${page === "library" ? "is-active" : ""}`}
          onClick={() => onNavigate("library")}
        >
          <LibraryBig size={18} />
          <span>{t("sidebar.nav.games")}</span>
          <span className="nav-count">{gameCount}</span>
        </button>

        <button
          type="button"
          className={`nav-item ${page === "steam" ? "is-active" : ""}`}
          onClick={() => onNavigate("steam")}
        >
          <Gamepad2 size={18} />
          <span>{t("sidebar.nav.steam")}</span>
        </button>

        <button
          type="button"
          className="nav-item"
          onClick={onCloud}
          aria-label={t("sidebar.nav.syncAriaLabel")}
        >
          <Cloud size={18} />
          <span>{t("sidebar.nav.sync")}</span>
        </button>

        <button
          type="button"
          className="nav-item"
          onClick={onBackupZip}
          aria-label={t("sidebar.nav.backupAriaLabel")}
        >
          <FolderInput size={18} />
          <span>{t("sidebar.nav.backup")}</span>
        </button>
      </nav>

      <div className="sidebar-spacer" />

      <div className="build-card">
        <div className="build-card__top">
          <span className="build-icon"><Sparkles size={15} /></span>
          <span>{t("sidebar.build.version")}</span>
        </div>
        <strong>{t("sidebar.build.ready")}</strong>
        <p>{t("sidebar.build.description")}</p>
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
        <span>{t("sidebar.nav.settings")}</span>
      </button>
      <div className="sidebar-version">GameSync v{__APP_VERSION__}</div>
    </aside>
  );
}
