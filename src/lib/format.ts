import { getLocale, t } from "./i18n";

export function formatRelativeDate(isoDate: string): string {
  const timestamp = new Date(isoDate).getTime();
  if (Number.isNaN(timestamp)) {
    return t("time.now");
  }
  const difference = Date.now() - timestamp;
  const minutes = Math.max(0, Math.floor(difference / 60_000));
  if (minutes < 1) return t("time.justNow");
  if (minutes < 60) return t("time.minutesAgo", { count: minutes });
  const hours = Math.floor(minutes / 60);
  if (hours < 24) return t("time.hoursAgo", { count: hours });
  const days = Math.floor(hours / 24);
  return days === 1 ? t("time.dayAgo", { count: days }) : t("time.daysAgo", { count: days });
}

export function coverGradient(seed: string): string {
  let hash = 0;
  for (const character of seed) {
    hash = (hash * 31 + character.charCodeAt(0)) >>> 0;
  }
  const first = hash % 360;
  const second = (first + 42 + (hash % 80)) % 360;
  return `linear-gradient(145deg, hsl(${first} 48% 20%), hsl(${second} 58% 9%))`;
}

export function initials(name: string): string {
  return name
    .split(/[\s:-]+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((word) => word[0]?.toUpperCase() ?? "")
    .join("");
}

export function folderName(path: string): string {
  const normalized = path.replace(/[\\/]+$/, "");
  const pieces = normalized.split(/[\\/]/);
  return pieces[pieces.length - 1] || path;
}

export function pluralize(count: number, singular: string, plural: string): string {
  return `${count} ${count === 1 ? singular : plural}`;
}

export function parseDimensions(value: string): string[] {
  return value
    .split(",")
    .map((item) => item.trim().toLowerCase())
    .filter((item) => /^\d{2,5}x\d{2,5}$/.test(item));
}

export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return "0 B";
  const units = ["B", "KB", "MB", "GB", "TB"];
  const exponent = Math.min(Math.floor(Math.log(bytes) / Math.log(1024)), units.length - 1);
  const value = bytes / 1024 ** exponent;
  const digits = exponent === 0 || value >= 100 ? 0 : 1;
  // Separador decimal do idioma em uso (1,5 GB em português/espanhol, 1.5 GB em inglês).
  const texto = value.toFixed(digits);
  const separador = new Intl.NumberFormat(getLocale()).format(1.5).includes(",") ? "," : ".";
  return `${texto.replace(".", separador)} ${units[exponent]}`;
}

export function formatAbsoluteDate(isoDate: string): string {
  const date = new Date(isoDate);
  if (Number.isNaN(date.getTime())) return t("time.unknownDate");
  return new Intl.DateTimeFormat(getLocale(), {
    day: "2-digit",
    month: "short",
    year: "numeric",
    hour: "2-digit",
    minute: "2-digit"
  }).format(date);
}
