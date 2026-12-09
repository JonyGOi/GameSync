import { useState } from "react";
import type { Game } from "../types";
import { coverGradient, initials } from "../lib/format";
import { artworkUrl } from "../lib/api";

interface CoverArtProps {
  game: Game;
  className?: string;
  eager?: boolean;
}

export function CoverArt({ game, className = "", eager = false }: CoverArtProps) {
  const [failed, setFailed] = useState(false);
  const source = artworkUrl(game.localCover) ?? game.coverUrl;
  const showImage = Boolean(source) && !failed;

  return (
    <div
      className={`cover-art ${className}`}
      style={{ background: coverGradient(game.name + game.id) }}
    >
      {showImage && (
        <img
          src={source ?? ""}
          alt=""
          loading={eager ? "eager" : "lazy"}
          onError={() => setFailed(true)}
          draggable={false}
        />
      )}
      <div className={`cover-fallback ${showImage ? "is-hidden" : ""}`}>
        <span className="cover-grid-pattern" />
        <span className="cover-initials">{initials(game.name)}</span>
        <span className="cover-watermark">GAMESYNC</span>
      </div>
      <div className="cover-vignette" />
    </div>
  );
}
