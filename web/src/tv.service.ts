import { Service, computed, signal } from '@angular/core';
import { httpResource } from '@angular/common/http';
import {
  ApiLauncherApp,
  AppPolicy,
  LauncherApp,
  LiveInfo,
  StatusInfo,
  TvEvent,
  packageToLabel,
} from './api-types';

const API_BASE_KEY = 'tvlatch.apiBase';
const TOKEN_KEY = 'tvlatch.token';

const DEFAULT_BASE = 'http://127.0.0.1:4317';

export { HttpError, httpStatusOf } from './http-error';
import { HttpError } from './http-error';

/**
 * HTTP client for the TV agent API (shape from tv-agent/rust/src/api.rs).
 * - Bearer token in localStorage, TV address switchable in the UI.
 * - Reads via httpResource (signals, refreshed on demand),
 *   mutations via fetch.
 */
@Service()
export class TvService {
  readonly apiBase = signal<string>(
    localStorage.getItem(API_BASE_KEY) ?? DEFAULT_BASE,
  );
  readonly token = signal<string | null>(localStorage.getItem(TOKEN_KEY));

  /** Counter that forces GET resources to reload. */
  private readonly tick = signal(0);

  readonly isPaired = computed(() => this.token() !== null);

  private authHeaders(): Record<string, string> {
    const t = this.token();
    return t ? { Authorization: `Bearer ${t}` } : {};
  }

  private req(path: string): { url: string; headers: Record<string, string> } | undefined {
    this.tick();
    if (!this.isPaired() && path !== '/health') {
      return undefined;
    }
    return { url: `${this.apiBase()}${path}`, headers: this.authHeaders() };
  }

  /** GET /health — no token, checks only the TV address. */
  readonly health = httpResource<unknown>(() => {
    this.tick();
    return { url: `${this.apiBase()}/health` };
  });

  /** GET /api/status — live status (locked, foreground, heartbeat). */
  readonly status = httpResource<StatusInfo>(() => this.req('/api/status'));

  /** GET /api/rules — rule list (block/limit per app). */
  readonly rules = httpResource<AppPolicy[]>(() => this.req('/api/rules'));

  /** GET /api/events — event log (404 if the agent does not serve it). */
  readonly events = httpResource<TvEvent[]>(() => this.req('/api/events'));

  /** GET /api/packages — package list from the TV (if the agent serves it). */
  readonly packages = httpResource<string[]>(() => this.req('/api/packages'));

  /** GET /api/live — polling (guard_uptime, a11y, capture, Cache-Control: no-store). */
  readonly live = httpResource<LiveInfo>(() => this.req('/api/live'));

  /** Consent/frame state from GET /api/live: "active" | "warming-up" | "no-consent" | null. */
  readonly captureState = computed(() => this.live.value()?.capture ?? null);

  /** GET /api/apps — TV launcher (label, tv, icon path; 404 when missing). */
  readonly appsSrc = httpResource<ApiLauncherApp[]>(() => this.req('/api/apps'));

  /**
   * Apps shown in the launcher grid.
   * When GET /api/apps returns a non-empty list -> map to LauncherApp
   * (icon = full URL from apiBase + icon path); otherwise
   * fallback: union of packages + rules + foreground.
   */
  readonly launcherApps = computed<LauncherApp[]>(() => {
    const fromApi = this.appsSrc.value() ?? [];
    if (fromApi.length > 0) {
      return fromApi
        .map((a) => ({
          package: a.package,
          label: a.label || packageToLabel(a.package),
          icon: a.icon ? `${this.apiBase()}${a.icon}` : null,
          tv: a.tv,
        }))
        .sort((a, b) => a.label.localeCompare(b.label));
    }
    const byPkg = new Map<string, LauncherApp>();
    const add = (pkg: string | undefined | null): void => {
      if (!pkg || byPkg.has(pkg)) {
        return;
      }
      byPkg.set(pkg, {
        package: pkg,
        label: packageToLabel(pkg),
        icon: null,
        tv: true,
      });
    };
    for (const pkg of this.packages.value() ?? []) {
      add(pkg);
    }
    for (const rule of this.rules.value() ?? []) {
      add(rule.package);
    }
    add(this.status.value()?.foreground?.package);
    return [...byPkg.values()].sort((a, b) => a.label.localeCompare(b.label));
  });

  /** TV screen preview URL. */
  screenshotUrl(): string {
    return `${this.apiBase()}/api/screenshot`;
  }

  /**
   * Fetches the JPEG from /api/screenshot as an objectURL.
   * Returns null on 503 (no-consent/warming-up), 404/204 or a network error.
   * Never throws — the caller gets null. Release the URL with revokeScreenshot().
   */
  async fetchScreenshotBlob(): Promise<string | null> {
    if (!this.isPaired()) {
      return null;
    }
    try {
      const res = await fetch(`${this.screenshotUrl()}?t=${Date.now()}`, {
        headers: this.authHeaders(),
        cache: 'no-store',
      });
      if (!res.ok || res.status === 204) {
        return null;
      }
      const blob = await res.blob();
      if (blob.size === 0) {
        return null;
      }
      return URL.createObjectURL(blob);
    } catch {
      return null;
    }
  }

  revokeScreenshot(url: string | null | undefined): void {
    if (url) {
      URL.revokeObjectURL(url);
    }
  }

  // ---------- app icons (GET /api/apps -> icon path) ----------

  /** objectURL icon cache per package (fetched with Bearer, since <img> cannot send the token). */
  readonly iconBlobCache = new Map<string, string>();

  /** Raw icon URL from GET /api/apps (apiBase + icon path) or null. */
  appIconUrl(pkg: string): string | null {
    const found = (this.appsSrc.value() ?? []).find((a) => a.package === pkg);
    if (!found?.icon) {
      return null;
    }
    return `${this.apiBase()}${found.icon}`;
  }

  /** Fetches the icon with Bearer, returns an objectURL (cached); null when missing/on error. */
  async loadIcon(pkg: string): Promise<string | null> {
    const cached = this.iconBlobCache.get(pkg);
    if (cached) {
      return cached;
    }
    const url = this.appIconUrl(pkg);
    if (!url || !this.isPaired()) {
      return null;
    }
    try {
      const res = await fetch(url, { headers: this.authHeaders() });
      if (!res.ok) {
        return null;
      }
      const blob = await res.blob();
      if (blob.size === 0) {
        return null;
      }
      const obj = URL.createObjectURL(blob);
      this.iconBlobCache.set(pkg, obj);
      return obj;
    } catch {
      return null;
    }
  }

  refreshAll(): void {
    this.tick.update((n) => n + 1);
  }

  setApiBase(base: string): void {
    const clean = base.trim().replace(/\/+$/, '');
    if (!clean) {
      return;
    }
    localStorage.setItem(API_BASE_KEY, clean);
    this.apiBase.set(clean);
    this.refreshAll();
  }

  // ---------- pairing (public, no token) ----------

  /** POST /api/pair/code — the TV screen code (simulated by the test binary). */
  async pairCode(): Promise<{ code: string; expires_at?: string }> {
    let res: Response;
    try {
      res = await fetch(`${this.apiBase()}/api/pair/code`, { method: 'POST' });
    } catch {
      throw new HttpError(0);
    }
    if (!res.ok) {
      throw new HttpError(res.status);
    }
    return (await res.json()) as { code: string; expires_at?: string };
  }

  /** POST /api/pair { code } — exchanges the code for a token, stored in localStorage. */
  async pair(code: string): Promise<string> {
    let res: Response;
    try {
      res = await fetch(`${this.apiBase()}/api/pair`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ code: code.trim() }),
      });
    } catch {
      throw new HttpError(0);
    }
    if (!res.ok) {
      throw new HttpError(res.status);
    }
    const body = (await res.json()) as { token: string };
    localStorage.setItem(TOKEN_KEY, body.token);
    this.token.set(body.token);
    this.refreshAll();
    return body.token;
  }

  unpair(): void {
    localStorage.removeItem(TOKEN_KEY);
    this.token.set(null);
  }

  // ---------- mutations (with token) ----------

  private async send<T>(
    method: 'POST' | 'PUT' | 'DELETE',
    path: string,
    body?: unknown,
  ): Promise<T> {
    let res: Response;
    try {
      res = await fetch(`${this.apiBase()}${path}`, {
        method,
        headers: {
          Accept: 'application/json',
          'Content-Type': 'application/json',
          ...this.authHeaders(),
        },
        body: body === undefined ? undefined : JSON.stringify(body),
      });
    } catch {
      throw new HttpError(0);
    }
    if (!res.ok) {
      throw new HttpError(res.status);
    }
    if (res.status === 204) {
      return undefined as T;
    }
    return (await res.json()) as T;
  }

  /** POST /api/rules — new rule (upsert on the agent side). */
  async saveRule(rule: AppPolicy): Promise<void> {
    await this.send<AppPolicy>('POST', '/api/rules', rule);
    this.rules.reload();
  }

  /** PUT /api/rules/:package — update a rule. */
  async updateRule(rule: AppPolicy): Promise<void> {
    await this.send<AppPolicy>(
      'PUT',
      `/api/rules/${encodeURIComponent(rule.package)}`,
      rule,
    );
    this.rules.reload();
  }

  /** DELETE /api/rules/:package — delete a rule. */
  async deleteRule(pkg: string): Promise<void> {
    await this.send<void>('DELETE', `/api/rules/${encodeURIComponent(pkg)}`);
    this.rules.reload();
  }

  /** POST /api/lock {minutes} — "Lock now" (1..10080). */
  async lockNow(minutes = 60): Promise<void> {
    await this.send<unknown>('POST', '/api/lock', { minutes });
    this.status.reload();
  }

  /** DELETE /api/lock — unlock (idempotent, 204). */
  async unlock(): Promise<void> {
    await this.send<void>('DELETE', '/api/lock');
    this.status.reload();
  }

  /** POST /api/rules/:package/grant {minutes} — "+15 min" (requires a rule). */
  async grantMinutes(pkg: string, minutes: number): Promise<void> {
    await this.send<unknown>(
      'POST',
      `/api/rules/${encodeURIComponent(pkg)}/grant`,
      { minutes },
    );
    this.status.reload();
  }
}
