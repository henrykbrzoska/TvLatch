import { Injectable, computed, signal } from '@angular/core';
import { DEFAULT_LOCALE, LOCALE_STORAGE_KEY, bcp47For, isLocaleCode, matchBrowserLocale } from './locales';
import { httpStatusOf } from '../http-error';

export type Dict = Record<string, unknown>;

function getPath(dict: Dict, key: string): unknown {
  let cur: unknown = dict;
  for (const part of key.split('.')) {
    if (typeof cur !== 'object' || cur === null) return undefined;
    cur = (cur as Dict)[part];
  }
  return cur;
}

/** {name} placeholder substitution. Unknown placeholders stay as-is. */
export function fill(template: string, params?: Record<string, string | number>): string {
  if (!params) return template;
  return template.replace(/\{(\w+)\}/g, (m, name: string) => {
    const v = params[name];
    return v === undefined ? m : String(v);
  });
}

/**
 * Small signal-based i18n service (no @angular/localize reload needed).
 * - Dictionaries live in src/i18n/<code>.json, loaded on demand via fetch.
 * - English is bundled via static import (source + fallback).
 * - Choice persisted in localStorage as tvlatch.locale; <html lang> follows BCP-47.
 * - `t` supports {params} and ICU-style plurals via Intl.PluralRules.
 */
@Injectable({ providedIn: 'root' })
export class I18nService {
  readonly locale = signal<string>(DEFAULT_LOCALE);
  /** Raw dictionaries per loaded locale (en always present). */
  private readonly dicts = signal<Record<string, Dict>>({});
  /** Bumps when any dictionary loads so `t` recomputes. */
  private readonly rev = signal(0);
  private readonly pluralCache = new Map<string, Intl.PluralRules>();
  private loading: string | null = null;

  /** BCP-47 tag for Intl APIs and <html lang>. */
  readonly tag = computed(() => bcp47For(this.locale()));

  constructor() {
    const stored = this.readStored();
    const initial = stored ?? matchBrowserLocale(navigator.languages ?? [navigator.language]) ?? DEFAULT_LOCALE;
    this.locale.set(initial);
    this.applyHtmlLang(initial);
    void this.ensure(initial);
  }

  private readStored(): string | null {
    try {
      const v = localStorage.getItem(LOCALE_STORAGE_KEY);
      return v && isLocaleCode(v) ? v : null;
    } catch {
      return null;
    }
  }

  private applyHtmlLang(code: string): void {
    try {
      document.documentElement.lang = bcp47For(code);
    } catch {
      /* non-DOM (tests) */
    }
  }

  /** Load the dictionary for `code` if missing. English is bundled. */
  async ensure(code: string): Promise<void> {
    if (this.dicts()[code]) return;
    if (this.loading === code) return;
    if (code === 'en') {
      const mod = await import('./en');
      this.dicts.update((d) => ({ ...d, en: (mod.default ?? mod) as Dict }));
      this.rev.update((n) => n + 1);
      return;
    }
    this.loading = code;
    try {
      const res = await fetch(`./i18n/${code}.json`, { headers: { Accept: 'application/json' } });
      if (!res.ok) throw new Error(`i18n ${code}: HTTP ${res.status}`);
      const json = (await res.json()) as Dict;
      this.dicts.update((d) => ({ ...d, [code]: json }));
      this.rev.update((n) => n + 1);
    } catch {
      /* keep English fallback */
    } finally {
      this.loading = null;
    }
  }

  async setLocale(code: string): Promise<void> {
    if (!isLocaleCode(code)) return;
    await this.ensure(code);
    // If the fetch failed, dict may still be missing — fall back to English.
    this.locale.set(this.dicts()[code] ? code : DEFAULT_LOCALE);
    try {
      localStorage.setItem(LOCALE_STORAGE_KEY, this.locale());
    } catch {
      /* private mode */
    }
    this.applyHtmlLang(this.locale());
  }

  /** Translate `key` with optional params. Falls back to English, then the key itself. */
  t(key: string, params?: Record<string, string | number>): string {
    this.rev();
    const loc = this.locale();
    const raw = getPath(this.dicts()[loc] ?? {}, key) ?? getPath(this.dicts()['en'] ?? {}, key);
    if (raw === undefined || raw === null) return key;
    if (typeof raw === 'string') return fill(raw, params);
    // Plural object: {one, few, many, other, ...} + {count}
    if (typeof raw === 'object' && params && typeof params['count'] === 'number') {
      const n = params['count'] as number;
      const cat = this.plural(loc, n);
      const table = raw as Record<string, string>;
      const template = table[cat] ?? table['other'] ?? key;
      return fill(template, params);
    }
    return key;
  }

  /** Translate an API machine value via a map section; unknown values pass through. */
  map(section: 'verdict' | 'reason' | 'capture' | 'http', value: string, params?: Record<string, string | number>): string {
    this.rev();
    const loc = this.locale();
    const norm = value.toLowerCase();
    const hit =
      getPath(this.dicts()[loc] ?? {}, `map.${section}.${norm}`) ??
      getPath(this.dicts()[loc] ?? {}, `map.${section}.${value}`) ??
      getPath(this.dicts()['en'] ?? {}, `map.${section}.${norm}`) ??
      getPath(this.dicts()['en'] ?? {}, `map.${section}.${value}`);
    if (typeof hit === 'string') return fill(hit, params);
    return value;
  }

  /** Locale-aware date/time formatting. */
  fmtDate(d: Date | string | number, opts?: Intl.DateTimeFormatOptions): string {    try {
      return new Intl.DateTimeFormat(this.tag(), opts).format(new Date(d));
    } catch {
      return String(d);
    }
  }

  time(d: Date | string | number, opts?: Intl.DateTimeFormatOptions): string {
    return this.fmtDate(d, { hour: '2-digit', minute: '2-digit', second: '2-digit', ...opts });
  }

  number(n: number, opts?: Intl.NumberFormatOptions): string {
    try {
      return new Intl.NumberFormat(this.tag(), opts).format(n);
    } catch {
      return String(n);
    }
  }

  /** Short weekday names starting Monday (for schedule day checkboxes). */
  weekdays(style: 'short' | 'long' = 'short'): string[] {
    // Monday 2026-01-05 .. Sunday 2026-01-11 (2026-01-05 is a Monday).
    const out: string[] = [];
    for (let i = 0; i < 7; i++) {
      const d = new Date(Date.UTC(2026, 0, 5 + i, 12, 0, 0));
      try {
        out.push(new Intl.DateTimeFormat(this.tag(), { weekday: style, timeZone: 'UTC' }).format(d));
      } catch {
        out.push(['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'][i]);
      }
    }
    return out;
  }

  /** Map an HTTP/network failure to a parent-friendly translated message. */
  httpError(err: unknown, status?: number): string {
    const s = status ?? httpStatusOf(err);
    if (s === 401) return this.map('http', 'expired');
    if (s === 404) return this.map('http', 'notFound');
    if (s === 410) return this.map('http', 'gone');
    if (s === 503) return this.map('http', 'unavailable');
    if (typeof s === 'number' && s > 0) return this.map('http', 'generic', { status: s });
    const msg = err instanceof Error ? err.message : String(err ?? '');
    if (/failed to fetch|networkerror|load failed|network error/i.test(msg)) {
      return this.map('http', 'network');
    }
    return msg || this.map('http', 'network');
  }

  private plural(code: string, n: number): string {
    const tag = bcp47For(code);
    let pr = this.pluralCache.get(tag);
    if (!pr) {
      try {
        pr = new Intl.PluralRules(tag);
      } catch {
        pr = new Intl.PluralRules('en');
      }
      this.pluralCache.set(tag, pr);
    }
    try {
      return pr.select(n);
    } catch {
      return 'other';
    }
  }
}
