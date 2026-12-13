/**
 * i18n do GameSync — sem nenhuma dependência nova.
 *
 * Uso num componente:
 *
 *   import { useI18n } from "../lib/i18n";
 *   const { t } = useI18n();
 *   <h2>{t("sidebar.nav.games")}</h2>
 *   <p>{t("library.count_other", { count: 12 })}</p>
 *
 * Fora de componente (handlers, funções soltas) use o `t` exportado direto:
 *
 *   import { t } from "../lib/i18n";
 *
 * Busca de uma chave, nesta ordem: idioma escolhido → inglês → a própria chave.
 * `t` nunca lança erro e nunca devolve `undefined`; uma tradução faltando
 * aparece como a chave (fácil de achar) e o app segue funcionando.
 *
 * O idioma vive num store de módulo; `useI18n()` assina com
 * `useSyncExternalStore`, então TODO componente que usa o hook é
 * re-renderizado quando o idioma muda — sem Context e sem prop drilling.
 */
import { useSyncExternalStore } from "react";
import { ptBR } from "../locales/pt-BR";
import { en } from "../locales/en";
import { es } from "../locales/es";
import { isTauri } from "./api";

/** Idiomas com tradução. Qualquer outro valor cai no inglês. */
export type Locale = "pt-BR" | "en" | "es";

export const LOCALES: readonly Locale[] = ["pt-BR", "en", "es"];

/** Português é a fonte da verdade: toda chave nasce aqui. */
export const SOURCE_LOCALE: Locale = "pt-BR";

/** Idioma usado quando não há como descobrir o do sistema. */
export const FALLBACK_LOCALE: Locale = "en";

/** Nome de cada idioma escrito no próprio idioma. */
export const LOCALE_LABELS: Record<Locale, string> = {
  "pt-BR": "Português (Brasil)",
  en: "English",
  es: "Español"
};

/** Chave pontuada, ex.: `"sidebar.nav.games"`. */
export type MessageKey = string;

/** Parâmetros da interpolação `{nome}`. */
export type TranslationParams = Record<string, string | number>;

type Dictionary = { [key: string]: string | Dictionary };

const DICTIONARIES: Record<Locale, Dictionary> = {
  "pt-BR": ptBR,
  en,
  es
};

// ---------------------------------------------------------------------------
// Normalização de códigos de idioma
// ---------------------------------------------------------------------------

/** Primeira parte de um código (`"pt"` de `"pt-PT"`). */
function primarySubtag(raw: string): string {
  return raw.trim().toLowerCase().split(/[-_.@]/)[0];
}

/**
 * Converte qualquer código (`"pt_PT"`, `"pt-BR"`, `"en_US"`, `"es-419"`,
 * `"de-DE"`, `""`) num idioma suportado. Não suportado ou vazio → `"en"`.
 * Qualquer variante de português, inclusive de Portugal, vira `"pt-BR"`
 * (é o único português que temos).
 */
export function normalizeLocale(raw: string | null | undefined): Locale {
  switch (primarySubtag(raw ?? "")) {
    case "pt":
      return "pt-BR";
    case "es":
      return "es";
    case "en":
      return "en";
    default:
      return FALLBACK_LOCALE;
  }
}

/** `true` quando `value` é um dos três idiomas (sem tradução necessária). */
export function isLocale(value: unknown): value is Locale {
  return typeof value === "string" && (LOCALES as readonly string[]).includes(value);
}

/** Código BCP 47 para `Intl`/`toLocaleString` (ex.: datas, números). */
export function intlLocale(locale: Locale = getLocale()): string {
  return locale;
}

// ---------------------------------------------------------------------------
// Tradução
// ---------------------------------------------------------------------------

function lookup(dictionary: Dictionary, key: MessageKey): string | undefined {
  let node: string | Dictionary | undefined = dictionary;
  for (const part of key.split(".")) {
    if (typeof node !== "object" || node === null) return undefined;
    node = node[part];
  }
  return typeof node === "string" ? node : undefined;
}

function interpolate(message: string, params?: TranslationParams): string {
  if (!params) return message;
  return message.replace(/\{(\w+)\}/g, (match, name: string) => {
    const value = params[name];
    // Parâmetro ausente: mantém `{nome}` em vez de mostrar "undefined".
    return value === undefined || value === null ? match : String(value);
  });
}

/** Traduz `key` no idioma atual (veja o comentário do topo do arquivo). */
export function t(key: MessageKey, params?: TranslationParams): string {
  if (typeof key !== "string" || key.length === 0) return "";
  const message =
    lookup(DICTIONARIES[currentLocale], key) ??
    (currentLocale === FALLBACK_LOCALE ? undefined : lookup(DICTIONARIES[FALLBACK_LOCALE], key)) ??
    key;
  return interpolate(message, params);
}

// ---------------------------------------------------------------------------
// Store do idioma
// ---------------------------------------------------------------------------

/** Espelho local: evita um "pisca" no primeiro frame antes do config.json. */
const STORAGE_KEY = "gamesync.locale";

let currentLocale: Locale = FALLBACK_LOCALE;
const listeners = new Set<() => void>();

/** Idioma em uso agora. */
export function getLocale(): Locale {
  return currentLocale;
}

function applyLocale(locale: Locale): void {
  if (locale === currentLocale) return;
  currentLocale = locale;
  if (typeof document !== "undefined") {
    document.documentElement.lang = locale;
  }
  listeners.forEach((listener) => listener());
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

function getSnapshot(): Locale {
  return currentLocale;
}

function readStoredLocale(): Locale | null {
  try {
    const stored = window.localStorage.getItem(STORAGE_KEY);
    return isLocale(stored) ? stored : null;
  } catch {
    return null;
  }
}

function storeLocale(locale: Locale | null): void {
  try {
    if (locale) window.localStorage.setItem(STORAGE_KEY, locale);
    else window.localStorage.removeItem(STORAGE_KEY);
  } catch {
    /* modo privado: o config.json continua valendo */
  }
}

/**
 * Salva o idioma escolhido pelo usuário. No app desktop vai para o
 * `config.json` (`language`) — assim a escolha vale em todas as janelas e
 * acompanha a configuração sincronizada; o localStorage é só espelho.
 */
export async function setLocale(locale: Locale): Promise<void> {
  if (!isLocale(locale)) {
    console.warn(`[i18n] Idioma não suportado: ${String(locale)}. Mantendo ${currentLocale}.`);
    return;
  }
  applyLocale(locale);
  storeLocale(locale);
  if (!isTauri) return;
  try {
    const { saveLanguage } = await import("./api");
    await saveLanguage(locale);
  } catch (reason) {
    console.warn("[i18n] Não foi possível salvar o idioma na configuração:", reason);
  }
}

// ---------------------------------------------------------------------------
// Detecção do idioma do sistema
// ---------------------------------------------------------------------------

let systemLocalePromise: Promise<Locale> | null = null;

/**
 * Idioma do sistema: comando `system_language` (Rust) no desktop e
 * `navigator.language` na demonstração no navegador. Download sob demanda para
 * este módulo não arrastar `@tauri-apps/api` para qualquer import. Nunca rejeita.
 * O resultado fica guardado para o resto da sessão.
 */
export function detectSystemLocale(): Promise<Locale> {
  if (!systemLocalePromise) {
    systemLocalePromise = (async () => {
      let raw: string | null = null;
      if (isTauri) {
        try {
          const { invoke } = await import("@tauri-apps/api/core");
          raw = await invoke<string>("system_language");
        } catch (reason) {
          console.warn("[i18n] Não foi possível ler o idioma do sistema:", reason);
        }
      }
      if (!raw && typeof navigator !== "undefined") {
        raw = navigator.language;
      }
      return normalizeLocale(raw);
    })();
  }
  return systemLocalePromise;
}

/** Idioma guardado no `config.json` (`null` = usuário nunca escolheu um). */
async function readConfigLocale(): Promise<Locale | null> {
  if (!isTauri) return null;
  try {
    const { getConfig } = await import("./api");
    const config = await getConfig();
    return isLocale(config.language) ? config.language : null;
  } catch {
    return null;
  }
}

let initPromise: Promise<Locale> | null = null;

/**
 * Define o idioma na inicialização, nesta ordem:
 *   1. `language` do `config.json` (escolha explícita do usuário);
 *   2. espelho do `localStorage` — vale para a demonstração no navegador e
 *      cobre o caso em que o config ainda não chegou;
 *   3. idioma do sistema (Rust / `navigator.language`).
 *
 * Idempotente: chamar de novo devolve a mesma promessa. Nunca rejeita.
 * O app fica com o idioma padrão até a resposta chegar (milissegundos).
 */
export function initLocale(): Promise<Locale> {
  if (initPromise) return initPromise;
  initPromise = (async () => {
    try {
      const stored = readStoredLocale();
      if (stored) applyLocale(stored);
      const [fromConfig, system] = await Promise.all([readConfigLocale(), detectSystemLocale()]);
      applyLocale(fromConfig ?? stored ?? system);
      return currentLocale;
    } catch (reason) {
      console.warn("[i18n] Falha ao iniciar o idioma:", reason);
      return currentLocale;
    }
  })();
  return initPromise;
}

// ---------------------------------------------------------------------------
// Hook
// ---------------------------------------------------------------------------

export interface I18n {
  /** Traduz uma chave no idioma atual. */
  t: (key: MessageKey, params?: TranslationParams) => string;
  /** Idioma em uso. */
  locale: Locale;
  /** Troca e salva o idioma (a promessa resolve quando a gravação termina). */
  setLocale: (locale: Locale) => Promise<void>;
}

/**
 * Hook do i18n; re-renderiza o componente quando o idioma muda.
 *
 * ```tsx
 * const { t, locale, setLocale } = useI18n();
 * ```
 */
export function useI18n(): I18n {
  const locale = useSyncExternalStore(subscribe, getSnapshot, getSnapshot);
  // `t` lê o idioma do store a cada chamada, então não precisa ser recriado
  // por idioma: o que muda o texto é o re-render acima.
  return { t, locale, setLocale };
}

// ---------------------------------------------------------------------------
// Paridade entre as línguas (checagem de desenvolvimento)
// ---------------------------------------------------------------------------

/** Todas as chaves-folha de um dicionário, em ordem. */
export function listKeys(
  dictionary: Dictionary = DICTIONARIES[SOURCE_LOCALE],
  prefix = ""
): string[] {
  const keys: string[] = [];
  for (const [name, value] of Object.entries(dictionary)) {
    const path = prefix ? `${prefix}.${name}` : name;
    if (typeof value === "string") keys.push(path);
    else keys.push(...listKeys(value, path));
  }
  return keys.sort();
}

/** Chaves do português que faltam em `locale`. */
export function missingKeys(locale: Locale): string[] {
  if (locale === SOURCE_LOCALE) return [];
  return listKeys().filter((key) => lookup(DICTIONARIES[locale], key) === undefined);
}

if (import.meta.env?.DEV) {
  for (const locale of LOCALES) {
    const missing = missingKeys(locale);
    if (missing.length > 0) {
      console.warn(`[i18n] ${locale} sem tradução para: ${missing.join(", ")}`);
    }
  }
}
