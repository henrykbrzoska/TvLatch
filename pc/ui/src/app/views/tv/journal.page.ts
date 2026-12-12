import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { TvApiService } from '../../core/tv-api.service';
import { I18nService, Tpipe } from '../../i18n/i18n.service';
import type { TranslationKey } from '../../i18n/locales/en';

/**
 * TV event log (GET /api/events, when the agent serves it).
 * An entry is {ts, package, verdict, reason} (EventRow from db.rs).
 * verdict/reason are API values — mapped to translated text, unknown shown as-is.
 */
@Component({
  selector: 'journal-page',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [Tpipe],
  template: `
    <h2>{{ 'journal.title' | t }}</h2>
    @if (!tv.isPaired()) {
      <p class="warn"><a href="/pair">{{ 'common.pairFirst' | t }}</a></p>
    }
    <p><button type="button" (click)="tv.events.reload()">{{ 'common.refresh' | t }}</button></p>
    @if (tv.events.isLoading()) {
      <p>{{ 'journal.loading' | t }}</p>
    } @else if (tv.events.error()) {
      <p class="error">{{ 'journal.error' | t: { message: eventsError() } }}</p>
    } @else {
      <ul>
        @for (ev of tv.events.value() ?? []; track $index) {
          <li>
            <time>{{ i18n.formatDateTime(ev.ts) }}</time>
            <strong>{{ verdictLabel(ev.verdict) }}</strong>
            <code>{{ ev.package }}</code>
            <span>{{ reasonLabel(ev.reason) }}</span>
          </li>
        } @empty {
          <li>{{ 'journal.empty' | t }}</li>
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
  protected readonly i18n = inject(I18nService);

  eventsError(): string {
    const e = this.tv.events.error();
    return e instanceof Error ? e.message : String(e);
  }

  /** API verdict mapped to translated text; unknown values shown as-is. */
  verdictLabel(verdict: string): string {
    const key = `api.verdict.${verdict}` as TranslationKey;
    const mapped = this.i18n.t(key);
    return mapped === key ? verdict : mapped;
  }

  /** API reason mapped to translated text; unknown values shown as-is. */
  reasonLabel(reason: string): string {
    const key = `api.reason.${reason}` as TranslationKey;
    const mapped = this.i18n.t(key);
    return mapped === key ? reason : mapped;
  }
}
