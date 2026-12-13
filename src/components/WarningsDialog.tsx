import { useEffect } from "react";
import { AlertTriangle, ShieldCheck, X } from "lucide-react";
import type { ScanWarning } from "../types";
import { launcherInfo } from "../types";
import { useI18n } from "../lib/i18n";

interface WarningsDialogProps {
  open: boolean;
  warnings: ScanWarning[];
  onClose: () => void;
}

export function WarningsDialog({ open, warnings, onClose }: WarningsDialogProps) {
  const { t } = useI18n();
  useEffect(() => {
    if (!open) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") onClose();
    };
    document.addEventListener("keydown", onKeyDown);
    return () => document.removeEventListener("keydown", onKeyDown);
  }, [open, onClose]);

  if (!open) return null;

  return (
    <div className="modal-backdrop" role="presentation" onMouseDown={onClose}>
      <section
        className="warnings-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="warnings-title"
        onMouseDown={(event) => event.stopPropagation()}
      >
        <div className="dialog-heading">
          <span className="warnings-heading-icon"><AlertTriangle size={19} /></span>
          <div>
            <div className="eyebrow">{t("warnings.eyebrow")}</div>
            <h2 id="warnings-title">{t("warnings.title")}</h2>
          </div>
          <button type="button" className="dialog-close dialog-close--inline" onClick={onClose} aria-label={t("warnings.close")}>
            <X size={19} />
          </button>
        </div>

        {warnings.length === 0 ? (
          <div className="warnings-empty">
            <ShieldCheck size={30} />
            <strong>{t("warnings.emptyTitle")}</strong>
            <p>{t("warnings.emptyDescription")}</p>
          </div>
        ) : (
          <ul className="warning-list">
            {warnings.map((warning, index) => {
              const label = warning.launcher ? launcherInfo(warning.launcher).label : "GameSync";
              return (
                <li key={`${label}-${index}`}>
                  <span className="warning-launcher">{label}</span>
                  <p>{warning.message}</p>
                </li>
              );
            })}
          </ul>
        )}

        <div className="warnings-footer">
          <p>{t("warnings.footnote")}</p>
          <button type="button" className="button button--secondary" onClick={onClose}>
            {t("warnings.understood")}
          </button>
        </div>
      </section>
    </div>
  );
}
