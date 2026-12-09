import { Gamepad2 } from "lucide-react";

export function Brand({ compact = false }: { compact?: boolean }) {
  return (
    <div className={`brand ${compact ? "brand--compact" : ""}`}>
      <span className="brand-mark" aria-hidden="true">
        <Gamepad2 size={21} strokeWidth={2.2} />
      </span>
      {!compact && (
        <span className="brand-word">
          Game<span>Sync</span>
        </span>
      )}
    </div>
  );
}
