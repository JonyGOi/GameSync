import { useState } from "react";
import { AlertTriangle, LoaderCircle, RotateCcw, X } from "lucide-react";
import type { SteamStatus } from "../types";
import { restartSteam } from "../lib/api";
import { useI18n } from "../lib/i18n";

interface SteamRestartBannerProps {
  status: SteamStatus | null;
  /** Alguma gravação de atalho aconteceu nesta sessão. */
  pendingSince: number | null;
  busy: boolean;
  onRestarted: () => void;
  onDismiss: () => void;
  onNotify: (kind: "success" | "error" | "info", title: string, body?: string) => void;
  errorMessage: (error: unknown) => string;
}

/**
 * Aviso vermelho fixo no canto: a Steam carrega o `shortcuts.vdf` só ao abrir,
 * então o atalho recém-gravado não aparece até reiniciar. Fica na tela até o
 * usuário reiniciar ou dispensar — um toast que some em segundos não resolvia,
 * porque quem adiciona vários jogos só percebe no fim.
 *
 * Nunca reinicia sozinho: quem está adicionando vários jogos seguidos precisa
 * terminar antes.
 */
export function SteamRestartBanner({
  status,
  pendingSince,
  busy,
  onRestarted,
  onDismiss,
  onNotify,
  errorMessage
}: SteamRestartBannerProps) {
  const [restarting, setRestarting] = useState(false);
  const { t } = useI18n();
  // Só aparece quando há motivo: atalho gravado nesta sessão e Steam aberta.
  if (!pendingSince || !status?.steamRunning) return null;

  async function handleRestart() {
    setRestarting(true);
    try {
      const result = await restartSteam();
      onNotify(
        "success",
        t("steam.restart.doneTitle"),
        result.wasRunning ? t("steam.restart.doneBody") : t("steam.restart.doneBodyClosed")
      );
      onRestarted();
    } catch (reason) {
      onNotify("error", t("steam.restart.errorTitle"), errorMessage(reason));
    } finally {
      setRestarting(false);
    }
  }

  return (
    <aside className="steam-alert" role="alert" aria-live="assertive">
      <span className="steam-alert__icon">
        <AlertTriangle size={18} />
      </span>
      <div className="steam-alert__text">
        <strong>{t("steam.alert.title")}</strong>
        <p>{t("steam.alert.body")}</p>
      </div>
      <div className="steam-alert__actions">
        <button
          type="button"
          className="button button--primary button--small"
          onClick={() => void handleRestart()}
          disabled={restarting || busy}
        >
          {restarting ? <LoaderCircle size={14} className="spin" /> : <RotateCcw size={14} />}
          {restarting ? t("steam.restart.restarting") : t("steam.alert.action")}
        </button>
        <button type="button" className="steam-alert__dismiss" onClick={onDismiss} aria-label={t("steam.alert.dismiss")}>
          <X size={14} />
        </button>
      </div>
    </aside>
  );
}
