import { Folder, FolderPlus, Gamepad2, RefreshCw, SearchX } from "lucide-react";

interface EmptyStateProps {
  filtered: boolean;
  busy: boolean;
  onScan: () => void;
  onAddFolder: () => void;
  onScanFolder: () => void;
  onClearFilters: () => void;
}

export function EmptyState({
  filtered,
  busy,
  onScan,
  onAddFolder,
  onScanFolder,
  onClearFilters
}: EmptyStateProps) {
  if (filtered) {
    return (
      <div className="empty-state empty-state--compact">
        <span className="empty-icon"><SearchX size={28} /></span>
        <h2>Nenhum jogo com esses filtros</h2>
        <p>Tente buscar outro nome ou volte a ver todos os launchers.</p>
        <button type="button" className="button button--secondary" onClick={onClearFilters}>
          Limpar filtros
        </button>
      </div>
    );
  }

  return (
    <div className="empty-state">
      <div className="empty-orbit" aria-hidden="true">
        <span className="empty-orbit__ring" />
        <span className="empty-orbit__ring empty-orbit__ring--two" />
        <span className="empty-icon empty-icon--large"><Gamepad2 size={38} /></span>
      </div>
      <div className="eyebrow">Sua estante está vazia</div>
      <h2>Vamos encontrar seus jogos</h2>
      <p>
        O GameSync procura automaticamente por instalações de Steam, Epic,
        GOG, Xbox, Battle.net, itch.io e outros launchers.
      </p>
      <div className="empty-actions">
        <button type="button" className="button button--primary" onClick={onScan} disabled={busy}>
          <RefreshCw size={16} className={busy ? "spin" : ""} />
          Escanear agora
        </button>
        <button type="button" className="button button--secondary" onClick={onScanFolder}>
          <Folder size={16} />
          Varrer pasta
        </button>
        <button type="button" className="button button--ghost" onClick={onAddFolder}>
          <FolderPlus size={16} />
          Adicionar pasta
        </button>
      </div>
    </div>
  );
}
