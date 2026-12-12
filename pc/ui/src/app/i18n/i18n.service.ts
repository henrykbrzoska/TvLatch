import { Injectable, Pipe, PipeTransform, computed, inject, signal } from '@angular/core';
import { en, type Dict, type TranslationKey } from './locales/en';

export const LOCALES = ['en', 'pl', 'es', 'de', 'fr', 'pt', 'it', 'uk', 'zh', 'ja', 'ko', 'hi'] as const;
export type LocaleCode = (typeof LOCALES)[number];

/** BCP-47 tag used for Intl / <html lang>. pt = pt-BR wording, zh = zh-Hans. */
export const LOCALE_TAGS: Record<LocaleCode, string> = {
  en: 'en', pl: 'pl', es: 'es', de: 'de', fr: 'fr', pt: 'pt-BR', it: 'it',
  uk: 'uk', zh: 'zh-Hans', ja: 'ja', ko: 'ko', hi: 'hi',
};

/** Picker labels — never translated, always in their own language/script. */
export const LOCALE_LABELS: Record<LocaleCode, string> = {
  en: 'English', pl: 'Polski', es: 'Español', de: 'Deutsch', fr: 'Français',
  pt: 'Português', it: 'Italiano', uk: 'Українська', zh: '中文', ja: '日本語',
  ko: '한국어', hi: 'हिन्दी',
};

const STORAGE_KEY = 'tvlatch.locale';

const LOADERS: Record<LocaleCode, () => Promise<{ default: Dict }>> = {
  en: () => import('./locales/en').then((m) => ({ default: m.en as Dict })),
  pl: () => import('./locales/pl'),
  es: () => import('./locales/es'),
  de: () => import('./locales/de'),
  fr: () => import('./locales/fr'),
  pt: () => import('./locales/pt'),
  it: () => import('./locales/it'),
  uk: () => import('./locales/uk'),
  zh: () => import('./locales/zh'),
  ja: () => import('./locales/ja'),
  ko: () => import('./locales/ko'),
  hi: () => import('./locales/hi'),
};

function detectInitial(): LocaleCode {
  try {
    const saved = localStorage.getItem(STORAGE_KEY);
    if (saved && (LOCALES as readonly string[]).includes(saved)) return saved as LocaleCode;
  } catch { /* storage unavailable */ }
  const nav = (typeof navigator !== 'undefined' ? navigator.languages ?? [navigator.language] : [])
    .map((l) => l.toLowerCase());
  for (const l of nav) {
    if (l.startsWith('zh')) return 'zh';
    if (l.startsWith('pt')) return 'pt';
    const base = l.split('-')[0];
    if ((LOCALES as readonly string[]).includes(base)) return base as LocaleCode;
  }
  return 'en';
}

type Params = Record<string, string | number>;

/**
 * Signal-based i18n (same pattern as web): dictionary per locale loaded on
 * demand, English fallback, `{{param}}` interpolation, ICU-style plurals via
 * Intl.PluralRules (`key.one` / `key.other` … selected by the count param).
 */
@Injectable({ providedIn: 'root' })
export class I18nService {
  readonly locale = signal<LocaleCode>(detectInitial());
  private readonly dict = signal<Dict>(en);
  private loadSeq = 0;

  readonly tag = computed(() => LOCALE_TAGS[this.locale()]);
  readonly label = computed(() => LOCALE_LABELS[this.locale()]);

  constructor() {
    document.documentElement.lang = LOCALE_TAGS[this.locale()];
    void this.load(this.locale());
  }

  setLocale(code: LocaleCode): void {
    if (!(LOCALES as readonly string[]).includes(code)) return;
    this.locale.set(code);
    try { localStorage.setItem(STORAGE_KEY, code); } catch { /* ignore */ }
    document.documentElement.lang = LOCALE_TAGS[code];
    void this.load(code);
  }

  private async load(code: LocaleCode): Promise<void> {
    const seq = ++this.loadSeq;
    if (code === 'en') { this.dict.set(en); return; }
    try {
      const mod = await LOADERS[code]();
      if (seq === this.loadSeq) this.dict.set({ ...en, ...mod.default });
    } catch {
      if (seq === this.loadSeq) this.dict.set(en);
    }
  }

  /** Plural category for `count` in the current locale (CLDR via Intl). */
  pluralCategory(count: number): string {
    return new Intl.PluralRules(LOCALE_TAGS[this.locale()]).select(count);
  }

  t(key: TranslationKey, params?: Params): string {
    let template: string | undefined;
    if (params && typeof params['count'] === 'number') {
      const cat = this.pluralCategory(params['count']);
      template = this.dict()[`${key}.${cat}` as TranslationKey] ?? this.dict()[`${key}.other` as TranslationKey];
    }
    template ??= this.dict()[key] ?? en[key] ?? key;
    if (!params) return template;
    return template.replace(/\{\{(\w+)\}\}/g, (_, name: string) =>
      params[name] !== undefined ? String(params[name]) : `{{${name}}}`);
  }

  /** Locale-aware date/time formatting (selected locale). */
  formatDateTime(value: string | number | Date): string {
    const d = value instanceof Date ? value : new Date(value);
    return Number.isNaN(d.getTime()) ? String(value) : d.toLocaleString(LOCALE_TAGS[this.locale()]);
  }

  formatTime(value: string | number | Date): string {
    const d = value instanceof Date ? value : new Date(value);
    return Number.isNaN(d.getTime()) ? String(value) : d.toLocaleTimeString(LOCALE_TAGS[this.locale()]);
  }
}

/** `{{ 'key' | t }}` / `{{ 'key' | t:params }}` — pure:false so locale switches re-render. */
@Pipe({ name: 't', standalone: true, pure: false })
export class Tpipe implements PipeTransform {
  private readonly i18n = inject(I18nService);
  transform(key: TranslationKey, params?: Params): string {
    return this.i18n.t(key, params);
  }
}
