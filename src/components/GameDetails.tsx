import { useEffect, useState } from "react";
import {
  Check,
  Clipboard,
  Cpu,
  Folder,
  Gamepad2,
  Image as ImageIcon,
  Info,
  X
} from "lucide-react";
import type { Game } from "../types";
import { launcherInfo } from "../types";
import { CoverArt } from "./CoverArt";

interface GameDetailsProps {
  game: Game | null;
  onClose: () => void;
}

export function GameDetails({ game, onClose }: GameDetailsProps) {
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (!game) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") onClose();
    };
    document.addEventListener("keydown", onKeyDown);
    const previousOverflow = document.body.style.overflow;
    document.body.style.overflow = "hidden";
    return () => {
      document.removeEventListener("keydown", onKeyDown);
      document.body.style.overflow = previousOverflow;
    };
  }, [game, onClose]);

  useEffect(() => {
    setCopied(false);
  }, [game?.id]);

  if (!game) return null;

  const launcher = launcherInfo(game.launcher);

  async function copyPath() {
    if (!game) return;
    try {
      await navigator.clipboard.writeText(game.installPath);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1800);
    } catch {
      setCopied(false);
    }
  }

  return (
    <div className="modal-backdrop" role="presentation" onMouseDown={onClose}>
      <section
        className="game-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="game-dialog-title"
        onMouseDown={(event) => event.stopPropagation()}
      >
        <button type="button" className="dialog-close" onClick={onClose} aria-label="Fechar">
          <X size={19} />
        </button>

        <div className="game-dialog__cover-column">
          <CoverArt game={game} className="details-cover" eager />
          <div className="details-cover-meta">
            <span className="meta-label">Fonte</span>
            <span className="launcher-inline" style={{ color: launcher.color }}>
              <span className="launcher-dot" style={{ background: launcher.color }} />
              {game.launcherLabel}
            </span>
          </div>
        </div>

        <div className="game-dialog__content">
          <div className="eyebrow">Detalhes do jogo</div>
          <h2 id="game-dialog-title">{game.name}</h2>

          <div className="detail-pills">
            <span className="detail-pill" style={{ color: launcher.color }}>
              {launcher.label}
            </span>
            {game.steamAppId && (
              <span className="detail-pill">App Steam {game.steamAppId}</span>
            )}
            {game.manual && <span className="detail-pill detail-pill--accent">Pasta manual</span>}
          </div>

          <div className="detail-section">
            <div className="detail-section__title">
              <Folder size={15} />
              Instalação
            </div>
            <div className="path-box">
              <code>{game.installPath}</code>
              <button type="button" onClick={copyPath} aria-label="Copiar caminho">
                {copied ? <Check size={16} /> : <Clipboard size={16} />}
              </button>
            </div>
          </div>

          <div className="detail-grid">
            <div className="mini-detail">
              <span className="mini-detail__icon"><Gamepad2 size={16} /></span>
              <div>
                <span>Launcher</span>
                <strong>{game.launcherLabel}</strong>
              </div>
            </div>
            <div className="mini-detail">
              <span className="mini-detail__icon"><Cpu size={16} /></span>
              <div>
                <span>Executável</span>
                <strong title={game.executable ?? undefined}>
                  {game.executable ? game.executable.split(/[\\/]/).pop() : "Detectado na varredura"}
                </strong>
              </div>
            </div>
            <div className="mini-detail">
              <span className="mini-detail__icon"><ImageIcon size={16} /></span>
              <div>
                <span>Capa</span>
                <strong>{game.coverUrl ? "Steam CDN" : "Arte automática"}</strong>
              </div>
            </div>
            <div className="mini-detail">
              <span className="mini-detail__icon"><Info size={16} /></span>
              <div>
                <span>ID externo</span>
                <strong>{game.externalId ?? "Não informado"}</strong>
              </div>
            </div>
          </div>

          <div className="next-step-note">
            <span className="next-step-spark">✦</span>
            <div>
              <strong>Próxima etapa: galeria SteamGridDB</strong>
              <p>
                Você poderá buscar o jogo, escolher grids, heroes, logos e ícones e
                enviar tudo para a Steam.
              </p>
            </div>
          </div>
        </div>
      </section>
    </div>
  );
}
