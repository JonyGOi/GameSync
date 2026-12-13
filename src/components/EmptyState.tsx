import { Folder, FolderPlus, Gamepad2, RefreshCw, SearchX } from "lucide-react";
import { useI18n } from "../lib/i18n";

interface EmptyStateProps {
  filtered: boolean;
  busy: boolean;
  onScan: () => void;
  onAddFolder: () => void;
  onScanFolder: () => void;
  onClearFilters: () => void;
}

export function EmptyState({
  filtered,
  busy,
  onScan,
  onAddFolder,
  onScanFolder,
  onClearFilters
}: EmptyStateProps) {
  const { t } = useI18n();

  if (filtered) {
    return (
      <div className="empty-state empty-state--compact">
        <span className="empty-icon"><SearchX size={28} /></span>
        <h2>{t("emptyState.filtered.title")}</h2>
        <p>{t("emptyState.filtered.description")}</p>
        <button type="button" className="button button--secondary" onClick={onClearFilters}>
          {t("emptyState.filtered.action")}
        </button>
      </div>
    );
  }

  return (
    <div className="empty-state">
      <div className="empty-orbit" aria-hidden="true">
        <span className="empty-orbit__ring" />
        <span className="empty-orbit__ring empty-orbit__ring--two" />
        <span className="empty-icon empty-icon--large"><Gamepad2 size={38} /></span>
      </div>
      <div className="eyebrow">{t("emptyState.empty.eyebrow")}</div>
      <h2>{t("emptyState.empty.title")}</h2>
      <p>{t("emptyState.empty.description")}</p>
      <div className="empty-actions">
        <button type="button" className="button button--primary" onClick={onScan} disabled={busy}>
          <RefreshCw size={16} className={busy ? "spin" : ""} />
          {t("emptyState.empty.scan")}
        </button>
        <button type="button" className="button button--secondary" onClick={onScanFolder}>
          <Folder size={16} />
          {t("emptyState.empty.scanFolder")}
        </button>
        <button type="button" className="button button--ghost" onClick={onAddFolder}>
          <FolderPlus size={16} />
          {t("emptyState.empty.addFolder")}
        </button>
      </div>
    </div>
  );
}
