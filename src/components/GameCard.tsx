import { ArrowUpRight, Check, Folder, FolderInput } from "lucide-react";
import type { CSSProperties } from "react";
import type { Game } from "../types";
import { launcherInfo } from "../types";
import { folderName } from "../lib/format";
import { CoverArt } from "./CoverArt";
import { useI18n } from "../lib/i18n";

interface GameCardProps {
  game: Game;
  index: number;
  selected: boolean;
  selectionMode: boolean;
  onOpen: (game: Game) => void;
  onToggleSelect: (game: Game) => void;
}

export function GameCard({
  game,
  index,
  selected,
  selectionMode,
  onOpen,
  onToggleSelect
}: GameCardProps) {
  const { t } = useI18n();
  const launcher = launcherInfo(game.launcher);

  return (
    <article
      className={`game-card ${selected ? "is-selected" : ""}`}
      style={{ animationDelay: `${Math.min(index, 14) * 32}ms` }}
    >
      <button
        type="button"
        className={`game-card__select ${selected ? "is-on" : ""}`}
        aria-label={selected ? t("gameCard.deselectAriaLabel", { name: game.name }) : t("gameCard.selectAriaLabel", { name: game.name })}
        aria-pressed={selected}
        onClick={() => onToggleSelect(game)}
      >
        {selected && <Check size={13} />}
      </button>
      <button
        type="button"
        className="game-card__hitbox"
        onClick={() => (selectionMode ? onToggleSelect(game) : onOpen(game))}
        aria-label={t("gameCard.openAriaLabel", { name: game.name })}
      >
        <div className="game-cover-wrap">
          <CoverArt game={game} />
          <span
            className="launcher-badge"
            style={{ "--launcher-color": launcher.color } as CSSProperties}
          >
            <span className="launcher-dot" />
            {game.launcherLabel}
          </span>
          {game.manual && (
            <span className="manual-badge" title={t("gameCard.manualBadge")}>
              <FolderInput size={13} />
            </span>
          )}
          <span className="cover-action" aria-hidden="true">
            <ArrowUpRight size={17} />
          </span>
        </div>

        <div className="game-card__body">
          <h3 title={game.name}>{game.name}</h3>
          <p className="game-path" title={game.installPath}>
            <Folder size={13} />
            <span>{folderName(game.installPath)}</span>
          </p>
        </div>
      </button>
    </article>
  );
}
