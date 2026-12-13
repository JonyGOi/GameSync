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
import { pluralize } from "../lib/format";
import { restartSteam } from "../lib/api";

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

  async function handleRestart() {
    setRestarting(true);
    try {
      const result = await restartSteam();
      pushToast(
        "success",
        "Steam reiniciada",
        result.wasRunning
          ? "Ela foi fechada e aberta de novo: os atalhos e as capas já devem estar na biblioteca."
          : "A Steam não estava aberta, então só abri de novo. Os atalhos já vão aparecer na biblioteca."
      );
      // O estado muda (ela estava fechando e volta rodando), então relemos.
      onRestarted();
    } catch (reason) {
      pushToast("error", "Não foi possível reiniciar a Steam", errorMessage(reason));
    } finally {
      setRestarting(false);
    }
  }

  return (
    <div className="settings-page steam-page">
      <header className="page-header page-header--settings">
        <div>
          <div className="eyebrow">Integração</div>
          <h1>Atalhos da Steam</h1>
          <p className="page-subtitle">
            Jogos de outros launchers aparecem na Steam com capa, hero e suporte a Proton.
          </p>
        </div>
        <div className="page-header__actions">
          <button type="button" className="button button--secondary" onClick={onRefresh} disabled={busy}>
            {busy ? <LoaderCircle size={16} className="spin" /> : <RefreshCw size={16} />}
            Atualizar
          </button>
          <button type="button" className="button button--primary" onClick={() => void onRemoveAll()} disabled={busy || shortcuts.length === 0}>
            <Trash2 size={16} />
            Remover todos
          </button>
        </div>
      </header>

      {status && !status.steamFound ? (
        <section className="steam-missing">
          <span className="steam-missing__icon"><AlertTriangle size={24} /></span>
          <div>
            <h2>Steam não encontrada</h2>
            <p>
              Instale a Steam ou informe o caminho da instalação nas configurações para criar atalhos.
            </p>
            <button type="button" className="button button--secondary button--small" onClick={onOpenSettings}>
              Abrir configurações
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
                  <h2>Perfil ativo</h2>
                  <p>{status?.userId ? `Steam ID ${status.userId}` : "Detectando perfil…"}</p>
                </div>
              </div>
              <div className="steam-path">
                <FolderOpen size={15} />
                <code title={status?.shortcutsPath ?? undefined}>{status?.shortcutsPath ?? "shortcuts.vdf não localizado"}</code>
              </div>
            </section>
            <section className="settings-card">
              <div className="settings-card__heading">
                <span className="settings-icon"><MonitorUp size={19} /></span>
                <div>
                  <h2>Atalhos GameSync</h2>
                  <p>{pluralize(shortcuts.length, "jogo criado pelo app", "jogos criados pelo app")}</p>
                </div>
              </div>
              <div className="steam-counts">
                <span><strong>{shortcuts.length}</strong> GameSync</span>
                <span><strong>{Math.max((status?.shortcutCount ?? 0) - shortcuts.length, 0)}</strong> outros</span>
              </div>
            </section>
            <section className="settings-card">
              <div className="settings-card__heading">
                <span className="settings-icon"><ShieldCheck size={19} /></span>
                <div>
                  <h2>Escrita segura</h2>
                  <p>Backup automático antes de alterar a Steam.</p>
                </div>
              </div>
              <p className="settings-hint">
                O GameSync só remove atalhos marcados por ele. Jogos nativos da Steam nunca são tocados.
              </p>
            </section>
          </div>

          <section className="settings-card settings-card--wide">
            <div className="settings-card__heading">
              <span className="settings-icon"><Gamepad2 size={19} /></span>
              <div>
                <h2>Biblioteca da Steam</h2>
                <p>Atalhos não-Steam criados pelo GameSync neste perfil.</p>
              </div>
              <button type="button" className="button button--secondary button--small" onClick={onRefresh} disabled={busy}>
                <RefreshCw size={14} />
                Recarregar
              </button>
            </div>

            {shortcuts.length === 0 ? (
              <div className="folder-empty steam-empty">
                <Gamepad2 size={24} />
                <p>Nenhum atalho GameSync na Steam.</p>
                <small>Abra um jogo da biblioteca e use “Adicionar à Steam”.</small>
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
              <h2>{status?.steamRunning ? "Reinicie a Steam para ver os atalhos" : "Steam fechada"}</h2>
              <p>
                {status?.steamRunning
                  ? "A Steam só relê o shortcuts.vdf ao abrir. Adicione quantos jogos quiser e reinicie uma vez — nada é reiniciado sozinho."
                  : "Abra a Steam para ela carregar os atalhos gravados. Se já adicionou todos os jogos, pode abrir agora."}
              </p>
            </div>
            <button
              type="button"
              className="button button--primary"
              onClick={() => void handleRestart()}
              disabled={restarting || busy}
            >
              {restarting ? <LoaderCircle size={16} className="spin" /> : <RotateCcw size={16} />}
              {restarting ? "Reiniciando…" : status?.steamRunning ? "Reiniciar Steam" : "Abrir Steam"}
            </button>
          </section>

          <div className="steam-note">
            <ExternalLink size={15} />
            <span>
              Capas novas também só aparecem depois de reiniciar a Steam.
            </span>
          </div>
        </>
      )}
    </div>
  );
}
