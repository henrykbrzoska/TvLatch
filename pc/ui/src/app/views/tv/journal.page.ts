import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { TvApiService } from '../../core/tv-api.service';

/**
 * Dziennik zdarzeń z TV (GET /api/events, gdy agent wystawia).
 * Wpis to {ts, package, verdict, reason} (EventRow z db.rs).
 */
@Component({
  selector: 'journal-page',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <h2>Dziennik</h2>
    @if (!tv.isPaired()) {
      <p class="warn">Najpierw <a href="/pair">sparuj urządzenie</a>.</p>
    }
    <p><button type="button" (click)="tv.events.reload()">Odśwież</button></p>
    @if (tv.events.isLoading()) {
      <p>Ładowanie dziennika…</p>
    } @else if (tv.events.error()) {
      <p class="error">Błąd dziennika: {{ eventsError() }}</p>
    } @else {
      <ul>
        @for (ev of tv.events.value() ?? []; track $index) {
          <li>
            <time>{{ ev.ts }}</time>
            <strong>{{ ev.verdict }}</strong>
            <code>{{ ev.package }}</code>
            <span>{{ ev.reason }}</span>
          </li>
        } @empty {
          <li>Brak wpisów.</li>
        }
      </ul>
    }
  `,
  styles: [
    `
      .error { color: #b00020; }
      .warn { background: #fff4d6; padding: 0.5rem; }
      ul { padding-left: 0; list-style: none; }
      li { border-bottom: 1px solid #eee; padding: 0.4rem 0; display: flex; gap: 0.5rem; flex-wrap: wrap; }
      time { color: #555; }
    `,
  ],
})
export class JournalPage {
  readonly tv = inject(TvApiService);

  eventsError(): string {
    const e = this.tv.events.error();
    return e instanceof Error ? e.message : String(e);
  }
}
