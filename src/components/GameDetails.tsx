import { useEffect, useState } from "react";
import {
  Check,
  Clipboard,
  Cpu,
  Download,
  Folder,
  Gamepad2,
  HardDrive,
  Image as ImageIcon,
  Info,
  Layers3,
  MonitorUp,
  RotateCcw,
  EyeOff,
  Sparkles,
  LoaderCircle,
  Trash2,
  X
} from "lucide-react";
import type { Game } from "../types";
import { launcherInfo } from "../types";
import { artworkUrl } from "../lib/api";
import { CoverArt } from "./CoverArt";
import { lockPageScroll } from "../lib/scrollLock";
import { useI18n } from "../lib/i18n";

interface GameDetailsProps {
  game: Game | null;
  onClose: () => void;
  steamOwned: boolean;
  /** Operação de atalho em andamento neste jogo (adicionar/remover). */
  steamBusy?: "add" | "remove" | null;
  onPickArtwork: (game: Game) => void;
  onDownloadArtwork: (game: Game) => void;
  onAddToSteam: (game: Game) => void;
  onRemoveFromSteam: (game: Game) => void;
  onClearArtwork: (game: Game) => void;
  onHideGame: (game: Game) => void;
  onManageSaves: (game: Game) => void;
}

export function GameDetails({
  game,
  onClose,
  steamOwned,
  steamBusy = null,
  onPickArtwork,
  onDownloadArtwork,
  onAddToSteam,
  onRemoveFromSteam,
  onClearArtwork,
  onHideGame,
  onManageSaves
}: GameDetailsProps) {
  const { t } = useI18n();
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (!game) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") onClose();
    };
    document.addEventListener("keydown", onKeyDown);
    const unlock = lockPageScroll();
    return () => {
      document.removeEventListener("keydown", onKeyDown);
      unlock();
    };
  }, [game, onClose]);

  useEffect(() => {
    setCopied(false);
  }, [game?.id]);

  if (!game) return null;

  const launcher = launcherInfo(game.launcher);
  const hasCustomArtwork = Boolean(game.localCover || game.localHero || game.localLogo || game.localIcon);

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
        <button type="button" className="dialog-close" onClick={onClose} aria-label={t("gameDetails.close")}>
          <X size={19} />
        </button>

        <div className="game-dialog__cover-column">
          <CoverArt game={game} className="details-cover" eager />
          <div className="details-cover-meta">
            <span className="meta-label">{t("gameDetails.source")}</span>
            <span className="launcher-inline" style={{ color: launcher.color }}>
              <span className="launcher-dot" style={{ background: launcher.color }} />
              {game.launcherLabel}
            </span>
          </div>
          {hasCustomArtwork && (
            <span className="artwork-owned-badge"><Sparkles size={13} /> {t("gameDetails.customArtwork")}</span>
          )}
        </div>

        <div className="game-dialog__content">
          <div className="eyebrow">{t("gameDetails.eyebrow")}</div>
          <h2 id="game-dialog-title">{game.name}</h2>

          <div className="detail-pills">
            <span className="detail-pill" style={{ color: launcher.color }}>
              {launcher.label}
            </span>
            {game.steamAppId && (
              <span className="detail-pill">{t("gameDetails.pills.steamApp", { id: game.steamAppId })}</span>
            )}
            {game.sgdbGameId && <span className="detail-pill">SGDB {game.sgdbGameId}</span>}
            {steamOwned && <span className="detail-pill detail-pill--accent">{t("gameDetails.pills.steamShortcut")}</span>}
            {game.manual && <span className="detail-pill detail-pill--accent">{t("gameDetails.pills.manualFolder")}</span>}
          </div>

          <div className="detail-section">
            <div className="detail-section__title">
              <Folder size={15} />
              {t("gameDetails.installation")}
            </div>
            <div className="path-box">
              <code>{game.installPath}</code>
              <button type="button" onClick={copyPath} aria-label={t("gameDetails.copyPath")}>
                {copied ? <Check size={16} /> : <Clipboard size={16} />}
              </button>
            </div>
          </div>

          <div className="detail-grid">
            <div className="mini-detail">
              <span className="mini-detail__icon"><Gamepad2 size={16} /></span>
              <div>
                <span>{t("gameDetails.labels.launcher")}</span>
                <strong>{game.launcherLabel}</strong>
              </div>
            </div>
            <div className="mini-detail">
              <span className="mini-detail__icon"><Cpu size={16} /></span>
              <div>
                <span>{t("gameDetails.labels.executable")}</span>
                <strong title={game.executable ?? undefined}>
                  {game.executable ? game.executable.split(/[\\/]/).pop() : t("gameDetails.detectedInScan")}
                </strong>
              </div>
            </div>
            <div className="mini-detail">
              <span className="mini-detail__icon"><ImageIcon size={16} /></span>
              <div>
                <span>{t("gameDetails.labels.artwork")}</span>
                <strong>{hasCustomArtwork ? t("gameDetails.artworkCustom") : game.coverUrl ? "Steam CDN" : t("gameDetails.artworkAuto")}</strong>
              </div>
            </div>
            <div className="mini-detail">
              <span className="mini-detail__icon"><Info size={16} /></span>
              <div>
                <span>{t("gameDetails.labels.externalId")}</span>
                <strong>{game.externalId ?? t("gameDetails.notInformed")}</strong>
              </div>
            </div>
          </div>

          {(game.localHero || game.localLogo || game.localIcon) && (
            <div className="artwork-strip">
              {game.localHero && (
                <figure><img src={artworkUrl(game.localHero) ?? ""} alt="" /><figcaption>{t("gameDetails.hero")}</figcaption></figure>
              )}
              {game.localLogo && (
                <figure className="artwork-strip__contain"><img src={artworkUrl(game.localLogo) ?? ""} alt="" /><figcaption>{t("gameDetails.logo")}</figcaption></figure>
              )}
              {game.localIcon && (
                <figure className="artwork-strip__contain"><img src={artworkUrl(game.localIcon) ?? ""} alt="" /><figcaption>{t("gameDetails.icon")}</figcaption></figure>
              )}
            </div>
          )}

          <div className="detail-actions">
            <button type="button" className="button button--primary" onClick={() => onPickArtwork(game)}>
              <Sparkles size={16} />
              {t("gameDetails.pickArtwork")}
            </button>
            <button type="button" className="button button--secondary" onClick={() => onDownloadArtwork(game)}>
              <Download size={16} />
              {t("gameDetails.downloadArtwork")}
            </button>
            <button type="button" className="button button--secondary" onClick={() => onManageSaves(game)}>
              <HardDrive size={16} />
              {t("gameDetails.saves")}
            </button>
            {game.launcher === "steam" ? (
              <button type="button" className="button button--secondary" disabled>
                <MonitorUp size={16} />
                {t("gameDetails.alreadyOnSteam")}
              </button>
            ) : steamOwned ? (
              <button
                type="button"
                className="button button--secondary"
                onClick={() => onRemoveFromSteam(game)}
                disabled={steamBusy !== null}
                aria-busy={steamBusy === "remove"}
              >
                {steamBusy === "remove" ? <LoaderCircle size={16} className="spin" /> : <Trash2 size={16} />}
                {steamBusy === "remove" ? t("gameDetails.removing") : t("gameDetails.removeShortcut")}
              </button>
            ) : (
              <button
                type="button"
                className="button button--secondary"
                onClick={() => onAddToSteam(game)}
                disabled={steamBusy !== null}
                aria-busy={steamBusy === "add"}
              >
                {steamBusy === "add" ? <LoaderCircle size={16} className="spin" /> : <MonitorUp size={16} />}
                {steamBusy === "add" ? t("gameDetails.adding") : t("gameDetails.addToSteam")}
              </button>
            )}
            {hasCustomArtwork && (
              <button type="button" className="button button--ghost" onClick={() => onClearArtwork(game)}>
                <RotateCcw size={15} />
                {t("gameDetails.restoreArtwork")}
              </button>
            )}
            <button type="button" className="button button--ghost" onClick={() => onHideGame(game)}>
              <EyeOff size={15} />
              {t("gameDetails.hide")}
            </button>
          </div>

          <p className="detail-footnote">
            <Layers3 size={13} />
            {t("gameDetails.footnote")}
          </p>
        </div>
      </section>
    </div>
  );
}
