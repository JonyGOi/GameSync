export function formatRelativeDate(isoDate: string): string {
  const timestamp = new Date(isoDate).getTime();
  if (Number.isNaN(timestamp)) {
    return "agora";
  }
  const difference = Date.now() - timestamp;
  const minutes = Math.max(0, Math.floor(difference / 60_000));
  if (minutes < 1) return "agora mesmo";
  if (minutes < 60) return `há ${minutes} min`;
  const hours = Math.floor(minutes / 60);
  if (hours < 24) return `há ${hours} h`;
  const days = Math.floor(hours / 24);
  return `há ${days} ${days === 1 ? "dia" : "dias"}`;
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
