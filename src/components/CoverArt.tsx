import { useEffect, useState } from "react";
import type { Game } from "../types";
import { coverGradient, initials } from "../lib/format";
import { artworkUrl } from "../lib/api";

interface CoverArtProps {
  game: Game;
  className?: string;
  eager?: boolean;
}

export function CoverArt({ game, className = "", eager = false }: CoverArtProps) {
  const source = artworkUrl(game.localCover) ?? game.coverUrl;
  // O erro é específico da imagem anterior: sem zerar quando a arte é trocada,
  // o card continuava mostrando o espaço reservado depois de aplicar uma capa.
  const [failedSource, setFailedSource] = useState<string | null>(null);
  useEffect(() => {
    setFailedSource(null);
  }, [source]);
  const showImage = Boolean(source) && failedSource !== source;

  return (
    <div
      className={`cover-art ${className}`}
      style={{ background: coverGradient(game.name + game.id) }}
    >
      {showImage && (
        <img
          // Força o navegador a recarregar quando a arte muda no mesmo caminho.
          key={source ?? ""}
          src={source ?? ""}
          alt=""
          loading={eager ? "eager" : "lazy"}
          onError={() => setFailedSource(source ?? null)}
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
