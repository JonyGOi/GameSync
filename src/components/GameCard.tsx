import { ArrowUpRight, Folder, FolderInput } from "lucide-react";
import type { CSSProperties } from "react";
import type { Game } from "../types";
import { launcherInfo } from "../types";
import { folderName } from "../lib/format";
import { CoverArt } from "./CoverArt";

interface GameCardProps {
  game: Game;
  index: number;
  onOpen: (game: Game) => void;
}

export function GameCard({ game, index, onOpen }: GameCardProps) {
  const launcher = launcherInfo(game.launcher);

  return (
    <article
      className="game-card"
      style={{ animationDelay: `${Math.min(index, 14) * 32}ms` }}
    >
      <button
        type="button"
        className="game-card__hitbox"
        onClick={() => onOpen(game)}
        aria-label={`Abrir detalhes de ${game.name}`}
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
            <span className="manual-badge" title="Adicionado por pasta manual">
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
