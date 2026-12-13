import { useState } from "react";
import {
  AlertTriangle,
  CheckCircle2,
  ExternalLink,
  FolderOpen,
  Gamepad2,
  LoaderCircle,
  MonitorUp,
  Power,
  RefreshCw,
  RotateCcw,
  ShieldCheck,
  Trash2
} from "lucide-react";
import type { OwnedShortcut, SteamStatus } from "../types";
import { restartSteam } from "../lib/api";
import { useI18n } from "../lib/i18n";

interface SteamPageProps {
  status: SteamStatus | null;
  shortcuts: OwnedShortcut[];
  busy: boolean;
  onRefresh: () => void;
  onRemoveAll: () => void;
  onOpenSettings: () => void;
  onRestarted: () => void;
  pushToast: (kind: "success" | "error" | "info", title: string, body?: string) => void;
  errorMessage: (error: unknown) => string;
}

export function SteamPage({
  status,
  shortcuts,
  busy,
  onRefresh,
  onRemoveAll,
  onOpenSettings,
  onRestarted,
  pushToast,
  errorMessage
}: SteamPageProps) {
  const [restarting, setRestarting] = useState(false);
  const { t } = useI18n();

  async function handleRestart() {
    setRestarting(true);
    try {
      const result = await restartSteam();
      pushToast(
        "success",
        t("steam.restart.doneTitle"),
        result.wasRunning ? t("steam.restart.doneBody") : t("steam.restart.doneBodyClosed")
      );
      // O estado muda (ela estava fechando e volta rodando), então relemos.
      onRestarted();
    } catch (reason) {
      pushToast("error", t("steam.restart.errorTitle"), errorMessage(reason));
    } finally {
      setRestarting(false);
    }
  }

  return (
    <div className="settings-page steam-page">
      <header className="page-header page-header--settings">
        <div>
          <div className="eyebrow">{t("steam.eyebrow")}</div>
          <h1>{t("steam.title")}</h1>
          <p className="page-subtitle">
            {t("steam.subtitle")}
          </p>
        </div>
        <div className="page-header__actions">
          <button type="button" className="button button--secondary" onClick={onRefresh} disabled={busy}>
            {busy ? <LoaderCircle size={16} className="spin" /> : <RefreshCw size={16} />}
            {t("steam.actions.refresh")}
          </button>
          <button type="button" className="button button--primary" onClick={() => void onRemoveAll()} disabled={busy || shortcuts.length === 0}>
            <Trash2 size={16} />
            {t("steam.actions.removeAll")}
          </button>
        </div>
      </header>

      {status && !status.steamFound ? (
        <section className="steam-missing">
          <span className="steam-missing__icon"><AlertTriangle size={24} /></span>
          <div>
            <h2>{t("steam.missing.title")}</h2>
            <p>
              {t("steam.missing.description")}
            </p>
            <button type="button" className="button button--secondary button--small" onClick={onOpenSettings}>
              {t("steam.missing.openSettings")}
            </button>
          </div>
        </section>
      ) : (
        <>
          <div className="steam-summary-grid">
            <section className="settings-card">
              <div className="settings-card__heading">
                <span className="settings-icon"><CheckCircle2 size={19} /></span>
                <div>
                  <h2>{t("steam.profile.title")}</h2>
                  <p>{status?.userId ? t("steam.profile.id", { id: status.userId }) : t("steam.profile.detecting")}</p>
                </div>
              </div>
              <div className="steam-path">
                <FolderOpen size={15} />
                <code title={status?.shortcutsPath ?? undefined}>{status?.shortcutsPath ?? t("steam.profile.noFile")}</code>
              </div>
            </section>
            <section className="settings-card">
              <div className="settings-card__heading">
                <span className="settings-icon"><MonitorUp size={19} /></span>
                <div>
                  <h2>{t("steam.shortcuts.title")}</h2>
                  <p>{t(shortcuts.length === 1 ? "steam.shortcuts.count_one" : "steam.shortcuts.count_other", { count: shortcuts.length })}</p>
                </div>
              </div>
              <div className="steam-counts">
                <span><strong>{shortcuts.length}</strong> GameSync</span>
                <span><strong>{Math.max((status?.shortcutCount ?? 0) - shortcuts.length, 0)}</strong> {t("steam.shortcuts.others")}</span>
              </div>
            </section>
            <section className="settings-card">
              <div className="settings-card__heading">
                <span className="settings-icon"><ShieldCheck size={19} /></span>
                <div>
                  <h2>{t("steam.safeWrite.title")}</h2>
                  <p>{t("steam.safeWrite.description")}</p>
                </div>
              </div>
              <p className="settings-hint">
                {t("steam.safeWrite.hint")}
              </p>
            </section>
          </div>

          <section className="settings-card settings-card--wide">
            <div className="settings-card__heading">
              <span className="settings-icon"><Gamepad2 size={19} /></span>
              <div>
                <h2>{t("steam.library.title")}</h2>
                <p>{t("steam.library.description")}</p>
              </div>
              <button type="button" className="button button--secondary button--small" onClick={onRefresh} disabled={busy}>
                <RefreshCw size={14} />
                {t("steam.library.reload")}
              </button>
            </div>

            {shortcuts.length === 0 ? (
              <div className="folder-empty steam-empty">
                <Gamepad2 size={24} />
                <p>{t("steam.library.empty")}</p>
                <small>{t("steam.library.emptyHint")}</small>
              </div>
            ) : (
              <ul className="steam-shortcut-list">
                {shortcuts.map((shortcut) => (
                  <li key={shortcut.appid}>
                    <span className="steam-shortcut__badge">
                      {shortcut.appName.slice(0, 1).toUpperCase()}
                    </span>
                    <span className="steam-shortcut__name">
                      <strong>{shortcut.appName}</strong>
                      <small title={shortcut.exe}>{shortcut.exe}</small>
                    </span>
                    {shortcut.proton && <span className="steam-shortcut__proton">Proton</span>}
                    <code>{shortcut.appid}</code>
                  </li>
                ))}
              </ul>
            )}
          </section>

          <section className="steam-restart" aria-live="polite">
            <span className="steam-restart__icon">
              {status?.steamRunning ? <AlertTriangle size={20} /> : <Power size={20} />}
            </span>
            <div className="steam-restart__text">
              <h2>{status?.steamRunning ? t("steam.restart.title") : t("steam.restart.titleClosed")}</h2>
              <p>
                {status?.steamRunning ? t("steam.restart.body") : t("steam.restart.bodyClosed")}
              </p>
            </div>
            <button
              type="button"
              className="button button--primary"
              onClick={() => void handleRestart()}
              disabled={restarting || busy}
            >
              {restarting ? <LoaderCircle size={16} className="spin" /> : <RotateCcw size={16} />}
              {restarting ? t("steam.restart.restarting") : status?.steamRunning ? t("steam.restart.restartAction") : t("steam.restart.openAction")}
            </button>
          </section>

          <div className="steam-note">
            <ExternalLink size={15} />
            <span>
              {t("steam.note")}
            </span>
          </div>
        </>
      )}
    </div>
  );
}
