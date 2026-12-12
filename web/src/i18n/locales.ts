/** Supported locales. `code` is the file name in src/i18n/<code>.json. */
export interface LocaleMeta {
  code: string;
  /** Untranslated label shown in the picker. */
  label: string;
  /** BCP-47 tag for <html lang>, Intl APIs and PluralRules. */
  bcp47: string;
}

export const LOCALES: LocaleMeta[] = [
  { code: 'en', label: 'English', bcp47: 'en' },
  { code: 'pl', label: 'Polski', bcp47: 'pl' },
  { code: 'es', label: 'Español', bcp47: 'es' },
  { code: 'de', label: 'Deutsch', bcp47: 'de' },
  { code: 'fr', label: 'Français', bcp47: 'fr' },
  { code: 'pt', label: 'Português', bcp47: 'pt-BR' },
  { code: 'it', label: 'Italiano', bcp47: 'it' },
  { code: 'uk', label: 'Українська', bcp47: 'uk' },
  { code: 'zh-Hans', label: '中文', bcp47: 'zh-Hans' },
  { code: 'ja', label: '日本語', bcp47: 'ja' },
  { code: 'ko', label: '한국어', bcp47: 'ko' },
  { code: 'hi', label: 'हिन्दी', bcp47: 'hi' },
];

export const DEFAULT_LOCALE = 'en';
export const LOCALE_STORAGE_KEY = 'tvlatch.locale';

export function isLocaleCode(code: string): boolean {
  return LOCALES.some((l) => l.code === code);
}

export function bcp47For(code: string): string {
  return LOCALES.find((l) => l.code === code)?.bcp47 ?? code;
}

/** Map a browser language tag to one of the 12 locale codes (or null). */
export function matchBrowserLocale(tags: readonly string[]): string | null {
  const norm = (t: string): string => t.trim().replace('_', '-');
  for (const raw of tags) {
    const t = norm(raw);
    const low = t.toLowerCase();
    if (low === 'zh-hans' || low === 'zh-cn' || low === 'zh-sg') return 'zh-Hans';
    if (low.startsWith('zh')) return 'zh-Hans';
    if (low === 'pt-br' || low === 'pt') return 'pt';
    if (low === 'es-419' || low.startsWith('es')) return 'es';
    const base = low.split('-')[0];
    const hit = LOCALES.find((l) => l.code.toLowerCase() === low || l.code.toLowerCase() === base);
    if (hit) return hit.code;
  }
  return null;
}
