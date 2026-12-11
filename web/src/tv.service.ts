import { Service, computed, signal } from '@angular/core';
import { httpResource } from '@angular/common/http';
import {
  AppPolicy,
  LiveInfo,
  StatusInfo,
  TvEvent,
} from './api-types';

const API_BASE_KEY = 'tvlatch.apiBase';
const TOKEN_KEY = 'tvlatch.token';

const DEFAULT_BASE = 'http://127.0.0.1:4317';

/**
 * Klient HTTP API agenta TV (kształt z tv-agent/rust/src/api.rs).
 * - Bearer token w localStorage, adres TV przełączalny w UI.
 * - Odczyty przez httpResource (sygnały, odświeżane na żądanie),
 *   mutacje przez fetch.
 */
@Service()
export class TvService {
  readonly apiBase = signal<string>(
    localStorage.getItem(API_BASE_KEY) ?? DEFAULT_BASE,
  );
  readonly token = signal<string | null>(localStorage.getItem(TOKEN_KEY));

  /** Licznik wymuszający przeładowanie zasobów GET. */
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

  /** GET /health — bez tokenu, sprawdza sam adres TV. */
  readonly health = httpResource<unknown>(() => {
    this.tick();
    return { url: `${this.apiBase()}/health` };
  });

  /** GET /api/status — live status (locked, foreground, heartbeat). */
  readonly status = httpResource<StatusInfo>(() => this.req('/api/status'));

  /** GET /api/rules — lista reguł (blokada/limit per apka). */
  readonly rules = httpResource<AppPolicy[]>(() => this.req('/api/rules'));

  /** GET /api/events — dziennik (gdy agent go wystawia; inaczej 404). */
  readonly events = httpResource<TvEvent[]>(() => this.req('/api/events'));

  /** GET /api/packages — lista pakietów z TV (gdy agent wystawia). */
  readonly packages = httpResource<string[]>(() => this.req('/api/packages'));

  /** GET /api/live — polling (guard_uptime, a11y, Cache-Control: no-store). */
  readonly live = httpResource<LiveInfo>(() => this.req('/api/live'));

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

  // ---------- parowanie (publiczne, bez tokenu) ----------

  /** POST /api/pair/code — kod z ekranu TV (symulowany przez test-bin). */
  async pairCode(): Promise<{ code: string; expires_at?: string }> {
    const res = await fetch(`${this.apiBase()}/api/pair/code`, { method: 'POST' });
    if (!res.ok) {
      throw new Error(`POST /api/pair/code -> HTTP ${res.status}`);
    }
    return (await res.json()) as { code: string; expires_at?: string };
  }

  /** POST /api/pair { code } — wymiana kodu na token, zapis w localStorage. */
  async pair(code: string): Promise<string> {
    const res = await fetch(`${this.apiBase()}/api/pair`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ code: code.trim() }),
    });
    if (!res.ok) {
      throw new Error(`POST /api/pair -> HTTP ${res.status}`);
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

  // ---------- mutacje (z tokenem) ----------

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

  /** POST /api/rules — nowa reguła (upsert po stronie agenta). */
  async saveRule(rule: AppPolicy): Promise<void> {
    await this.send<AppPolicy>('POST', '/api/rules', rule);
    this.rules.reload();
  }

  /** PUT /api/rules/:package — aktualizacja reguły. */
  async updateRule(rule: AppPolicy): Promise<void> {
    await this.send<AppPolicy>(
      'PUT',
      `/api/rules/${encodeURIComponent(rule.package)}`,
      rule,
    );
    this.rules.reload();
  }

  /** DELETE /api/rules/:package — usunięcie reguły. */
  async deleteRule(pkg: string): Promise<void> {
    await this.send<void>('DELETE', `/api/rules/${encodeURIComponent(pkg)}`);
    this.rules.reload();
  }

  /** POST /api/lock {minutes} — „Zablokuj teraz” (1..10080). */
  async lockNow(minutes = 60): Promise<void> {
    await this.send<unknown>('POST', '/api/lock', { minutes });
    this.status.reload();
  }

  /** DELETE /api/lock — odblokowanie (idempotentne, 204). */
  async unlock(): Promise<void> {
    await this.send<void>('DELETE', '/api/lock');
    this.status.reload();
  }

  /** POST /api/rules/:package/grant {minutes} — „+15 min” (wymaga reguły). */
  async grantMinutes(pkg: string, minutes: number): Promise<void> {
    await this.send<unknown>(
      'POST',
      `/api/rules/${encodeURIComponent(pkg)}/grant`,
      { minutes },
    );
    this.status.reload();
  }
}
