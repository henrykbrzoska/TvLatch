import { Service, computed, inject, signal } from '@angular/core';
import { httpResource } from '@angular/common/http';
import { PairedTvStore } from '../views/paired-tv/paired-tv.store';
import type { PairedTv } from './generated/paired-tv';
import type {
  ApiLauncherApp,
  AppPolicy,
  CaptureState,
  LauncherApp,
  LiveInfo,
  StatusInfo,
  TvEvent,
} from './api-types';
import { packageToLabel } from './api-types';

const ACTIVE_TV_KEY = 'tvlatch.pc.activeTvId';

/**
 * HTTP client for the TV agent API (shape from tv-agent/rust/src/api.rs),
 * on the active PairedTv.
 *
 * - apiBase/token are computed from PairedTvStore (the active entry),
 *   NOT read from localStorage directly (localStorage holds only activeId).
 * - pairCode/pair take the address as a parameter (the address typed in the UI).
 * - Reads via httpResource (signals), mutations via fetch.
 * - Auth ALWAYS: Authorization: Bearer <token>.
 * - /api/live is GET polling with Cache-Control: no-store (NOT a WebSocket).
 */
@Service()
export class TvApiService {
  private readonly tvs = inject(PairedTvStore);

  readonly activeId = signal<string | null>(
    localStorage.getItem(ACTIVE_TV_KEY),
  );

  /** The active PairedTv entry (from the store list). */
  readonly activeTv = computed<PairedTv | null>(() => {
    const id = this.activeId();
    const list = this.tvs.pairedTvs.value() ?? [];
    return list.find((t) => t.id === id) ?? null;
  });

  readonly apiBase = computed(() => this.activeTv()?.address ?? '');
  readonly token = computed<string | null>(
    () => this.activeTv()?.token ?? null,
  );

  /** Counter that forces GET resources to reload. */
  private readonly tick = signal(0);

  readonly isPaired = computed(() => this.activeTv() !== null);

  setActive(id: string | null): void {
    if (id === null) {
      localStorage.removeItem(ACTIVE_TV_KEY);
    } else {
      localStorage.setItem(ACTIVE_TV_KEY, id);
    }
    this.activeId.set(id);
    this.refreshAll();
  }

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
    if (!this.isPaired()) {
      return undefined;
    }
    return { url: `${this.apiBase()}/health` };
  });

  /** GET /api/status — live status (locked, lock_until, foreground, heartbeat). */
  readonly status = httpResource<StatusInfo>(() => this.req('/api/status'));

  /** GET /api/rules — rule list (block/limit per app). */
  readonly rules = httpResource<AppPolicy[]>(() => this.req('/api/rules'));

  /** GET /api/events — event log (404 if the agent does not serve it). */
  readonly events = httpResource<TvEvent[]>(() => this.req('/api/events'));

  /** GET /api/packages — package list from the TV (if the agent serves it). */
  readonly packages = httpResource<string[]>(() => this.req('/api/packages'));

  /** GET /api/apps — the real launcher apps (404 if the agent does not serve it). */
  readonly appsSrc = httpResource<ApiLauncherApp[]>(() => this.req('/api/apps'));

  /**
   * Launcher tiles: real data from GET /api/apps (icon = apiBase + path),
   * falling back to a join of packages + rules when empty/404.
   * tv = true when the package looks like a TV/leanback app (name
   * heuristic: tv, leanback, android.tv) — only used for the badge.
   */
  readonly launcherApps = computed<LauncherApp[]>(() => {
    const apiApps = this.appsSrc.value();
    if (apiApps && apiApps.length > 0) {
      return apiApps.map((a) => ({
        package: a.package,
        label: a.label || packageToLabel(a.package),
        icon: a.icon ? `${this.apiBase()}${a.icon}` : null,
        tv: a.tv,
      }));
    }
    const pkgs = this.packages.value() ?? [];
    const rules = this.rules.value() ?? [];
    const rulePkgs = new Set(rules.map((r) => r.package));
    const all = new Set<string>([...pkgs, ...rulePkgs]);
    return [...all]
      .sort((a, b) => a.localeCompare(b))
      .map((pkg) => {
        const last = pkg.split('.').pop() ?? pkg;
        return {
          package: pkg,
          label: packageToLabel(pkg),
          icon: null,
          tv: /tv|leanback|android\.tv/i.test(pkg) || /tv|leanback/i.test(last),
        } satisfies LauncherApp;
      });
  });

  /** Icon objectURL cache: package -> objectURL (fetched with Bearer). */
  readonly iconBlobCache = signal<ReadonlyMap<string, string>>(new Map());

  /** App icon URL (full address from apiBase) or null when there is no icon. */
  appIconUrl(pkg: string): string | null {
    return this.launcherApps().find((a) => a.package === pkg)?.icon ?? null;
  }

  /**
   * Fetches the app icon as an objectURL (fetch with Bearer) and caches it
   * in iconBlobCache. Returns null when there is no icon / on error / 404.
   */
  async loadIcon(pkg: string): Promise<string | null> {
    const cached = this.iconBlobCache().get(pkg);
    if (cached) {
      return cached;
    }
    const url = this.appIconUrl(pkg);
    if (!url || !this.isPaired()) {
      return null;
    }
    try {
      const res = await fetch(url, { headers: this.authHeaders() });
      if (!res.ok || res.status === 204) {
        return null;
      }
      const blob = await res.blob();
      if (!blob.size) {
        return null;
      }
      const objectUrl = URL.createObjectURL(blob);
      this.iconBlobCache.update((m) => new Map(m).set(pkg, objectUrl));
      return objectUrl;
    } catch {
      return null;
    }
  }

  /**
   * Screen capture state from GET /api/live (the `capture` field).
   * null = the agent does not send the field (older version) or no live data.
   */
  readonly captureState = computed<CaptureState | null>(
    () => this.live.value()?.capture ?? null,
  );

  /** Reason for the missing frame from the last 503 GET /api/screenshot response. */
  readonly screenshotReason = signal<string | null>(null);

  /** X-Captured-At header of the last successful frame (ISO) or null. */
  readonly screenshotCapturedAt = signal<string | null>(null);

  /** TV preview URL (GET /api/screenshot?t=...); no frame -> 503 {reason}. */
  screenshotUrl(): string {
    return `${this.apiBase()}/api/screenshot?t=${Date.now()}`;
  }

  /**
   * Fetches the screenshot as an objectURL (fetch with Bearer, ?t= cache-buster).
   * Contract: 200 -> image/jpeg (no-store, X-Captured-At); no frame ->
   * 503 {reason} — then returns null WITHOUT throwing and stores the reason
   * in screenshotReason (also null on a network error / 404 / 204).
   * Release with revokeScreenshot(url).
   */
  async fetchScreenshotBlob(): Promise<string | null> {
    if (!this.isPaired()) {
      return null;
    }
    try {
      const res = await fetch(this.screenshotUrl(), {
        headers: { ...this.authHeaders(), 'Cache-Control': 'no-store' },
      });
      if (res.status === 503) {
        this.screenshotReason.set(await this.readReason(res));
        this.screenshotCapturedAt.set(null);
        return null;
      }
      if (!res.ok || res.status === 204) {
        this.screenshotReason.set(null);
        this.screenshotCapturedAt.set(null);
        return null;
      }
      const blob = await res.blob();
      if (!blob.size) {
        this.screenshotReason.set(null);
        this.screenshotCapturedAt.set(null);
        return null;
      }
      this.screenshotReason.set(null);
      this.screenshotCapturedAt.set(res.headers.get('X-Captured-At'));
      return URL.createObjectURL(blob);
    } catch {
      this.screenshotReason.set(null);
      this.screenshotCapturedAt.set(null);
      return null;
    }
  }

  /** Reads {reason} from a 503 response; null when missing/unparseable. */
  private async readReason(res: Response): Promise<string | null> {
    try {
      const body = (await res.json()) as { reason?: unknown };
      return typeof body.reason === 'string' && body.reason ? body.reason : null;
    } catch {
      return null;
    }
  }

  /** Releases an objectURL returned by fetchScreenshotBlob. */
  revokeScreenshot(url: string | null): void {
    if (url) {
      URL.revokeObjectURL(url);
    }
  }

  /**
   * GET /api/live — polling (guard_uptime, a11y, Cache-Control: no-store).
   * This is NOT a WebSocket — a plain GET polled every 5 s (status page).
   */
  readonly live = httpResource<LiveInfo>(() => this.req('/api/live'));

  refreshAll(): void {
    this.tick.update((n) => n + 1);
  }

  // ---------- pairing (public, no token) ----------

  /** POST /api/pair/code — the TV screen code (simulated by the test binary). */
  async pairCode(address: string): Promise<{ code: string; expires_at?: string }> {
    const base = address.trim().replace(/\/+$/, '');
    const res = await fetch(`${base}/api/pair/code`, { method: 'POST' });
    if (!res.ok) {
      throw new Error(`POST /api/pair/code -> HTTP ${res.status}`);
    }
    return (await res.json()) as { code: string; expires_at?: string };
  }

  /**
   * POST /api/pair { code } — exchanges the code for a token, stores it as a
   * PairedTv (PairedTv.create) and makes it active. The token is plain text,
   * like localStorage in the PWA — good enough for stage 6.
   */
  async pair(address: string, name: string, code: string): Promise<PairedTv> {
    const base = address.trim().replace(/\/+$/, '');
    const res = await fetch(`${base}/api/pair`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ code: code.trim() }),
    });
    if (!res.ok) {
      throw new Error(`POST /api/pair -> HTTP ${res.status}`);
    }
    const body = (await res.json()) as { token: string };
    const created = await this.tvs.create({
      name: name.trim() || base,
      address: base,
      token: body.token,
    });
    this.setActive(created.id);
    return created;
  }

  // ---------- mutations (with token) ----------

  private async send<T>(
    method: 'POST' | 'PUT' | 'DELETE',
    path: string,
    body?: unknown,
  ): Promise<T> {
    const res = await fetch(`${this.apiBase()}${path}`, {
      method,
      headers: {
        Accept: 'application/json',
        'Content-Type': 'application/json',
        ...this.authHeaders(),
      },
      body: body === undefined ? undefined : JSON.stringify(body),
    });
    if (!res.ok) {
      throw new Error(`${method} ${path} -> HTTP ${res.status}`);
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

  /**
   * POST /api/rules/:package/grant {minutes} — "+15 min".
   * Requires an existing rule (there is NO grant for '*' or for a
   * foreground app without a rule) — 0 < minutes <= 1440.
   */
  async grantMinutes(pkg: string, minutes: number): Promise<void> {
    await this.send<unknown>(
      'POST',
      `/api/rules/${encodeURIComponent(pkg)}/grant`,
      { minutes },
    );
    this.status.reload();
  }
}
