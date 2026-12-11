import { ChangeDetectionStrategy, Component, DestroyRef, inject, OnInit, signal } from '@angular/core';
import { JsonPipe } from '@angular/common';
import { TvApiService } from '../../core/tv-api.service';

/**
 * Status / live: heartbeat, foreground, globalna blokada + akcje.
 * Live to polling GET /api/live co 5 s (Cache-Control: no-store),
 * NIE WebSocket — odświeżany przez interval czyszczony w DestroyRef.
 */
@Component({
  selector: 'status-page',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [JsonPipe],
  template: `
    <h2>Status TV</h2>
    @if (!tv.isPaired()) {
      <p class="warn">Najpierw <a href="/pair">sparuj urządzenie</a>.</p>
    }
    <p>
      <button type="button" (click)="tv.refreshAll()">Odśwież</button>
    </p>
    @if (tv.status.isLoading()) {
      <p>Ładowanie statusu…</p>
    } @else if (tv.status.error()) {
      <p class="error">Błąd statusu: {{ statusError() }}</p>
    } @else if (tv.status.value()) {
      <dl>
        <dt>Zablokowany</dt>
        <dd>{{ tv.status.value()!.locked ? 'TAK' : 'nie' }}</dd>
        <dt>Aktywna apka</dt>
        <dd>{{ tv.status.value()!.foreground?.package ?? '—' }}</dd>
        @if (tv.status.value()!.foreground?.since) {
          <dt>Od</dt>
          <dd>{{ tv.status.value()!.foreground!.since }}</dd>
        }
        <dt>Blokada do</dt>
        <dd>{{ tv.status.value()!.lock_until ?? '—' }}</dd>
        <dt>Heartbeat</dt>
        <dd>{{ tv.status.value()!.heartbeat }}</dd>
      </dl>
    }
    <h3>Stan na żywo (polling /api/live)</h3>
    @if (tv.live.isLoading()) {
      <p>Ładowanie live…</p>
    } @else if (tv.live.error()) {
      <p class="error">Błąd live: {{ liveError() }}</p>
      <p><a href="/pair">Sprawdź parowanie</a></p>
    } @else if (tv.live.value()) {
      <dl>
        <dt>Uptime guarda</dt>
        <dd>{{ tv.live.value()!.guard_uptime }} s</dd>
        <dt>A11y</dt>
        <dd>{{ tv.live.value()!.a11y === null ? 'brak danych' : 'ok' }}</dd>
      </dl>
    }
    <h3>Blokada całego TV</h3>
    <p class="row">
      <label>
        Minut
        <input #lockMin type="number" value="60" min="1" max="10080" />
      </label>
      <button type="button" (click)="lock(lockMin.value)" [disabled]="busy() || !tv.isPaired()">
        Zablokuj teraz
      </button>
      <button type="button" (click)="grant()" [disabled]="busy() || !tv.isPaired()">
        +15 min (aktywna apka)
      </button>
      <button type="button" (click)="unlock()" [disabled]="busy() || !tv.isPaired()">
        Odblokuj
      </button>
    </p>
    @if (actionError()) {
      <p class="error">Błąd: {{ actionError() }}</p>
    }
    <h3>Surowy JSON</h3>
    <pre>{{ tv.status.value() | json }}</pre>
  `,
  styles: [
    `
      .error { color: #b00020; }
      .warn { background: #fff4d6; padding: 0.5rem; }
      .row { display: flex; gap: 0.5rem; flex-wrap: wrap; }
      dl { display: grid; grid-template-columns: auto 1fr; gap: 0.25rem 1rem; }
      dt { font-weight: bold; }
      pre { background: #f4f4f4; padding: 0.75rem; overflow-x: auto; }
    `,
  ],
})
export class StatusPage implements OnInit {
  readonly tv = inject(TvApiService);
  readonly busy = signal(false);
  readonly actionError = signal<string | null>(null);

  constructor() {
    const destroy = inject(DestroyRef);
    const id = setInterval(() => this.tv.live.reload(), 5000);
    destroy.onDestroy(() => clearInterval(id));
  }

  ngOnInit(): void {
    this.tv.refreshAll();
  }

  statusError(): string {
    const e = this.tv.status.error();
    return e instanceof Error ? e.message : String(e);
  }

  liveError(): string {
    const e = this.tv.live.error();
    return e instanceof Error ? e.message : String(e);
  }

  private async run(fn: () => Promise<void>): Promise<void> {
    this.busy.set(true);
    this.actionError.set(null);
    try {
      await fn();
    } catch (err) {
      this.actionError.set(err instanceof Error ? err.message : String(err));
    } finally {
      this.busy.set(false);
    }
  }

  lock(minutesStr: string): void {
    const minutes = Number(minutesStr) || 60;
    void this.run(() => this.tv.lockNow(minutes));
  }

  unlock(): void {
    void this.run(() => this.tv.unlock());
  }

  grant(): void {
    const pkg = this.tv.status.value()?.foreground?.package;
    if (!pkg) {
      this.actionError.set('Brak aktywnej apki (foreground).');
      return;
    }
    void this.run(() => this.tv.grantMinutes(pkg, 15));
  }
}
