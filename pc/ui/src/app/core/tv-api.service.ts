import { Service, computed, inject, signal } from '@angular/core';
import { httpResource } from '@angular/common/http';
import { PairedTvStore } from '../views/paired-tv/paired-tv.store';
import type { PairedTv } from './generated/paired-tv';
import type {
  AppPolicy,
  LiveInfo,
  StatusInfo,
  TvEvent,
} from './api-types';

const ACTIVE_TV_KEY = 'tvlatch.pc.activeTvId';

/**
 * Klient HTTP API agenta TV (kształt z tv-agent/rust/src/api.rs),
 * na aktywnym PairedTv.
 *
 * - apiBase/token jako computed z PairedTvStore (aktywny wpis),
 *   NIE localStorage bezpośrednio (localStorage trzyma tylko activeId).
 * - pairCode/pair przyjmują address jako parametr (adres wpisany w UI).
 * - Odczyty przez httpResource (sygnały), mutacje przez fetch.
 * - Auth ZAWSZE: Authorization: Bearer <token>.
 * - /api/live to polling GET z Cache-Control: no-store (NIE WebSocket).
 */
@Service()
export class TvApiService {
  private readonly tvs = inject(PairedTvStore);

  readonly activeId = signal<string | null>(
    localStorage.getItem(ACTIVE_TV_KEY),
  );

  /** Aktywny wpis PairedTv (z listy store). */
  readonly activeTv = computed<PairedTv | null>(() => {
    const id = this.activeId();
    const list = this.tvs.pairedTvs.value() ?? [];
    return list.find((t) => t.id === id) ?? null;
  });

  readonly apiBase = computed(() => this.activeTv()?.address ?? '');
  readonly token = computed<string | null>(
    () => this.activeTv()?.token ?? null,
  );

  /** Licznik wymuszający przeładowanie zasobów GET. */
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

  /** GET /health — bez tokenu, sprawdza sam adres TV. */
  readonly health = httpResource<unknown>(() => {
    this.tick();
    if (!this.isPaired()) {
      return undefined;
    }
    return { url: `${this.apiBase()}/health` };
  });

  /** GET /api/status — live status (locked, lock_until, foreground, heartbeat). */
  readonly status = httpResource<StatusInfo>(() => this.req('/api/status'));

  /** GET /api/rules — lista reguł (blokada/limit per apka). */
  readonly rules = httpResource<AppPolicy[]>(() => this.req('/api/rules'));

  /** GET /api/events — dziennik (gdy agent go wystawia; inaczej 404). */
  readonly events = httpResource<TvEvent[]>(() => this.req('/api/events'));

  /** GET /api/packages — lista pakietów z TV (gdy agent wystawia). */
  readonly packages = httpResource<string[]>(() => this.req('/api/packages'));

  /**
   * GET /api/live — polling (guard_uptime, a11y, Cache-Control: no-store).
   * To NIE jest WebSocket — zwykły GET odpytywany co 5 s (status page).
   */
  readonly live = httpResource<LiveInfo>(() => this.req('/api/live'));

  refreshAll(): void {
    this.tick.update((n) => n + 1);
  }

  // ---------- parowanie (publiczne, bez tokenu) ----------

  /** POST /api/pair/code — kod z ekranu TV (symulowany przez test-bin). */
  async pairCode(address: string): Promise<{ code: string; expires_at?: string }> {
    const base = address.trim().replace(/\/+$/, '');
    const res = await fetch(`${base}/api/pair/code`, { method: 'POST' });
    if (!res.ok) {
      throw new Error(`POST /api/pair/code -> HTTP ${res.status}`);
    }
    return (await res.json()) as { code: string; expires_at?: string };
  }

  /**
   * POST /api/pair { code } — wymiana kodu na token, zapis jako PairedTv
   * (PairedTv.create) + ustawienie aktywnego. Token jawnym tekstem
   * jak localStorage w PWA — wystarczy na etap 6.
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

  /**
   * POST /api/rules/:package/grant {minutes} — „+15 min”.
   * Wymaga istniejącej reguły (grant dla '*' lub foreground bez reguły
   * NIE istnieje) — 0 < minutes <= 1440.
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
