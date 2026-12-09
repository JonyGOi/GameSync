import { useEffect, useMemo, useState } from "react";
import {
  Check,
  Image as ImageIcon,
  LoaderCircle,
  Search,
  Sparkles,
  Wand2,
  X
} from "lucide-react";
import type {
  ArtworkAsset,
  ArtworkGallery,
  ArtworkKind,
  ArtworkSelection,
  Game,
  SteamGridDbGame
} from "../types";
import {
  applyBestSteamGridDbArtwork,
  applySteamGridDbArtwork,
  artworkUrl,
  searchSteamGridDb,
  steamGridDbAssets,
  steamGridDbGallery
} from "../lib/api";

interface ArtworkPickerProps {
  game: Game;
  onClose: () => void;
  onApplied: (message: string) => void;
}

const KINDS: { id: ArtworkKind; label: string; hint: string }[] = [
  { id: "grid", label: "Capas", hint: "600 × 900" },
  { id: "hero", label: "Heroes", hint: "1920 × 620" },
  { id: "logo", label: "Logos", hint: "transparente" },
  { id: "icon", label: "Ícones", hint: "512 × 512" }
];

const STYLES = ["alternate", "no_logo", "material", "blur", "official"];

function messageOf(error: unknown): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  return "Não foi possível falar com a SteamGridDB.";
}

export function ArtworkPicker({ game, onClose, onApplied }: ArtworkPickerProps) {
  const [query, setQuery] = useState(game.name);
  const [results, setResults] = useState<SteamGridDbGame[]>([]);
  const [gameId, setGameId] = useState<number | null>(game.sgdbGameId);
  const [gameName, setGameName] = useState(game.name);
  const [gallery, setGallery] = useState<ArtworkGallery | null>(null);
  const [assets, setAssets] = useState<Record<ArtworkKind, ArtworkAsset[]>>({ grid: [], hero: [], logo: [], icon: [] });
  const [tab, setTab] = useState<ArtworkKind>("grid");
  const [selection, setSelection] = useState<Partial<Record<ArtworkKind, ArtworkAsset>>>({});
  const [styles, setStyles] = useState<string[]>([]);
  const [safeOnly, setSafeOnly] = useState(true);
  const [searching, setSearching] = useState(false);
  const [loading, setLoading] = useState(false);
  const [applying, setApplying] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape" && !applying) onClose();
    };
    document.addEventListener("keydown", onKeyDown);
    const previousOverflow = document.body.style.overflow;
    document.body.style.overflow = "hidden";
    return () => {
      document.removeEventListener("keydown", onKeyDown);
      document.body.style.overflow = previousOverflow;
    };
  }, [applying, onClose]);

  useEffect(() => {
    if (game.sgdbGameId) {
      setGameId(game.sgdbGameId);
      void loadGallery(game.sgdbGameId);
    } else {
      void runSearch(game.name, false);
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [game.id]);

  async function runSearch(term: string, pickFirst: boolean = false) {
    if (term.trim().length < 2) {
      setError("Digite pelo menos dois caracteres para buscar.");
      return;
    }
    setSearching(true);
    setError(null);
    try {
      const found = await searchSteamGridDb(term.trim());
      setResults(found);
      if (pickFirst && found.length > 0) {
        await loadGallery(found[0].id, found[0].name);
      } else if (found.length === 0) {
        setError("Nenhum jogo correspondente na SteamGridDB. Tente outro nome.");
      }
    } catch (reason) {
      setError(messageOf(reason));
    } finally {
      setSearching(false);
    }
  }

  async function loadGallery(sgdbId: number, name?: string) {
    setGameId(sgdbId);
    setLoading(true);
    setError(null);
    setSelection({});
    try {
      const loaded = await steamGridDbGallery(sgdbId);
      setGallery(loaded);
      setGameName(name ?? loaded.gameName);
      setAssets({ grid: loaded.grid, hero: loaded.hero, logo: loaded.logo, icon: loaded.icon });
      setResults((current) => {
        if (current.some((item) => item.id === sgdbId)) return current;
        return [
          {
            id: loaded.sgdbGameId,
            name: loaded.gameName,
            releaseDate: null,
            verified: false,
            types: [],
            steamAppId: loaded.steamAppId
          },
          ...current
        ];
      });
    } catch (reason) {
      setError(messageOf(reason));
    } finally {
      setLoading(false);
    }
  }

  async function applyFilters() {
    if (!gameId) return;
    setLoading(true);
    setError(null);
    try {
      const filtered = await steamGridDbAssets(gameId, tab, {
        styles,
        nsfw: !safeOnly,
        humor: !safeOnly,
        epilepsy: !safeOnly
      });
      setAssets((current) => ({ ...current, [tab]: filtered }));
    } catch (reason) {
      setError(messageOf(reason));
    } finally {
      setLoading(false);
    }
  }

  function toggleStyle(style: string) {
    setStyles((current) =>
      current.includes(style) ? current.filter((item) => item !== style) : [...current, style]
    );
  }

  function choose(asset: ArtworkAsset) {
    setSelection((current) => ({ ...current, [tab]: asset }));
  }

  const selectedCount = Object.keys(selection).length;
  const currentSelection = selection[tab];
  const visibleAssets = assets[tab] ?? [];

  const chosenSummary = useMemo(
    () =>
      (["grid", "hero", "logo", "icon"] as ArtworkKind[])
        .filter((kind) => selection[kind])
        .map((kind) => KINDS.find((item) => item.id === kind)?.label ?? kind),
    [selection]
  );

  async function applySelected() {
    if (!gameId || selectedCount === 0) return;
    const choices: ArtworkSelection[] = (["grid", "hero", "logo", "icon"] as ArtworkKind[])
      .filter((kind) => selection[kind])
      .map((kind) => ({
        assetType: kind,
        imageId: selection[kind]!.id,
        url: selection[kind]!.url
      }));
    setApplying(true);
    setError(null);
    try {
      await applySteamGridDbArtwork(game.id, gameId, choices);
      onApplied(`Artes da SteamGridDB aplicadas a ${game.name}.`);
      onClose();
    } catch (reason) {
      setError(messageOf(reason));
    } finally {
      setApplying(false);
    }
  }

  async function applyBest() {
    if (!gameId) return;
    setApplying(true);
    setError(null);
    try {
      await applyBestSteamGridDbArtwork(game.id, gameId);
      onApplied(`Melhores artes escolhidas automaticamente para ${game.name}.`);
      onClose();
    } catch (reason) {
      setError(messageOf(reason));
    } finally {
      setApplying(false);
    }
  }

  return (
    <div className="modal-backdrop" role="presentation" onMouseDown={() => !applying && onClose()}>
      <section
        className="artwork-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="artwork-dialog-title"
        onMouseDown={(event) => event.stopPropagation()}
      >
        <header className="artwork-dialog__header">
          <div>
            <div className="eyebrow">SteamGridDB</div>
            <h2 id="artwork-dialog-title">Galeria de {game.name}</h2>
            <p>{gameId ? `Jogo selecionado: ${gameName}` : "Busque o jogo para carregar as artes."}</p>
          </div>
          <button type="button" className="dialog-close dialog-close--static" onClick={onClose} disabled={applying} aria-label="Fechar">
            <X size={19} />
          </button>
        </header>

        <div className="artwork-search">
          <div className="artwork-search__field">
            <Search size={17} />
            <input
              value={query}
              onChange={(event) => setQuery(event.target.value)}
              onKeyDown={(event) => {
                if (event.key === "Enter" && !searching) void runSearch(query, true);
              }}
              placeholder="Nome do jogo na SteamGridDB"
              aria-label="Buscar jogo na SteamGridDB"
            />
          </div>
          <button
            type="button"
            className="button button--secondary button--small"
            onClick={() => void runSearch(query, true)}
            disabled={searching || loading}
          >
            {searching ? <LoaderCircle size={15} className="spin" /> : <Search size={15} />}
            Buscar
          </button>
        </div>

        {results.length > 0 && (
          <div className="artwork-results">
            {results.slice(0, 8).map((result) => (
              <button
                type="button"
                key={result.id}
                className={`artwork-result ${gameId === result.id ? "is-active" : ""}`}
                onClick={() => void loadGallery(result.id, result.name)}
                disabled={loading || applying}
              >
                <span>{result.name}</span>
                {result.verified && <Check size={12} />}
                {result.steamAppId && <small>App {result.steamAppId}</small>}
              </button>
            ))}
          </div>
        )}

        {gameId && (
          <>
            <div className="artwork-toolbar">
              <div className="artwork-tabs" role="tablist">
                {KINDS.map((kind) => (
                  <button
                    type="button"
                    role="tab"
                    aria-selected={tab === kind.id}
                    key={kind.id}
                    className={`artwork-tab ${tab === kind.id ? "is-active" : ""}`}
                    onClick={() => setTab(kind.id)}
                  >
                    {kind.label}
                    <span>{(assets[kind.id] ?? []).length}</span>
                    {selection[kind.id] && <Check size={13} />}
                  </button>
                ))}
              </div>
              <span className="artwork-hint">{KINDS.find((item) => item.id === tab)?.hint}</span>
            </div>

            <div className="artwork-filters">
              <span className="artwork-filters__label">Estilo</span>
              {STYLES.map((style) => (
                <button
                  type="button"
                  key={style}
                  className={`filter-chip ${styles.includes(style) ? "is-active" : ""}`}
                  onClick={() => toggleStyle(style)}
                >
                  {style === "no_logo" ? "sem logo" : style}
                </button>
              ))}
              <label className="artwork-safe">
                <input type="checkbox" checked={safeOnly} onChange={(event) => setSafeOnly(event.target.checked)} />
                Ocultar conteúdo sensível
              </label>
              <button type="button" className="button button--ghost button--tiny" onClick={() => void applyFilters()} disabled={loading}>
                Aplicar filtros
              </button>
            </div>

            {error && <div className="artwork-error">{error}</div>}

            <div className={`artwork-grid artwork-grid--${tab}`} aria-busy={loading}>
              {loading && visibleAssets.length === 0 && (
                <div className="artwork-loading"><LoaderCircle size={22} className="spin" /> Carregando artes…</div>
              )}
              {!loading && visibleAssets.length === 0 && (
                <div className="artwork-empty">
                  <ImageIcon size={24} />
                  <strong>Nenhuma arte neste filtro</strong>
                  <p>Desmarque estilos ou reative conteúdo sensível para ver mais opções.</p>
                </div>
              )}
              {visibleAssets.map((asset) => {
                const active = currentSelection?.id === asset.id;
                return (
                  <button
                    type="button"
                    key={asset.id}
                    className={`artwork-tile ${active ? "is-selected" : ""}`}
                    onClick={() => choose(asset)}
                    aria-pressed={active}
                    title={`${asset.style || "arte"} · ${asset.width}×${asset.height} · ${asset.upvotes} votos`}
                  >
                    <img src={asset.thumb || asset.url} alt="" loading="lazy" draggable={false} />
                    <span className="artwork-tile__meta">
                      <span>{asset.width}×{asset.height}</span>
                      <span>{asset.style || "oficial"}</span>
                    </span>
                    {active && <span className="artwork-tile__check"><Check size={15} /></span>}
                  </button>
                );
              })}
            </div>
          </>
        )}

        {!gameId && !loading && (
          <div className="artwork-intro">
            <Wand2 size={26} />
            <strong>Encontre a arte perfeita</strong>
            <p>Busque pelo nome, escolha grids, heroes, logos e ícones e envie tudo para a Steam.</p>
          </div>
        )}

        <footer className="artwork-dialog__footer">
          <div className="artwork-picked">
            {selectedCount > 0 ? (
              <><Sparkles size={15} /> {selectedCount} arte(s): {chosenSummary.join(", ")}</>
            ) : (
              <span>Selecione uma arte de cada tipo. As outras permanecem como estão.</span>
            )}
          </div>
          <div className="artwork-dialog__actions">
            <button type="button" className="button button--secondary" onClick={onClose} disabled={applying}>
              Cancelar
            </button>
            <button type="button" className="button button--secondary" onClick={() => void applyBest()} disabled={!gameId || loading || applying}>
              {applying ? <LoaderCircle size={15} className="spin" /> : <Wand2 size={15} />}
              Melhor automática
            </button>
            <button type="button" className="button button--primary" onClick={() => void applySelected()} disabled={!gameId || selectedCount === 0 || applying}>
              {applying ? <LoaderCircle size={15} className="spin" /> : <Check size={15} />}
              Aplicar seleção
            </button>
          </div>
        </footer>
      </section>
    </div>
  );
}
