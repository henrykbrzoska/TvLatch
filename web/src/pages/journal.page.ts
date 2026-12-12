import { Component, inject } from '@angular/core';
import { MatButtonModule } from '@angular/material/button';
import { MatCardModule } from '@angular/material/card';
import { MatChipsModule } from '@angular/material/chips';
import { MatIconModule } from '@angular/material/icon';
import { MatListModule } from '@angular/material/list';
import { MatProgressBarModule } from '@angular/material/progress-bar';
import { TvService } from '../tv.service';
import { I18nService } from '../i18n/i18n.service';
import { TPipe } from '../i18n/t.pipe';

/** TV event log (GET /api/events, when the agent serves it). */
@Component({
  selector: 'journal-page',
  imports: [
    MatButtonModule,
    MatCardModule,
    MatChipsModule,
    MatIconModule,
    MatListModule,
    MatProgressBarModule,
    TPipe,
  ],
  template: `
    <div class="header">
      <h2>{{ 'log.title' | t }}</h2>
      <button
        mat-raised-button
        type="button"
        [disabled]="tv.events.isLoading()"
        (click)="tv.events.reload()"
      >
        <mat-icon>refresh</mat-icon>
        {{ 'log.refresh' | t }}
      </button>
    </div>

    @if (!tv.isPaired()) {
      <mat-card appearance="outlined" class="warn">
        <mat-card-content>
          <span [innerHTML]="i18n.t('common.pairFirstHtml')"></span>
        </mat-card-content>
      </mat-card>
    }

    @if (tv.events.isLoading()) {
      <mat-progress-bar mode="indeterminate" [attr.aria-label]="'log.loading' | t" />
    } @else if (tv.events.error()) {
      <mat-card appearance="outlined" class="error">
        <mat-card-content>
          <mat-icon>error_outline</mat-icon>
          {{ 'log.loadError' | t:{msg: eventsError()} }}
        </mat-card-content>
      </mat-card>
    } @else {
      @let events = tv.events.value() ?? [];
      @if (events.length === 0) {
        <mat-card appearance="outlined" class="empty">
          <mat-card-content>{{ 'log.empty' | t }}</mat-card-content>
        </mat-card>
      } @else {
        <mat-list>
          @for (ev of events; track $index) {
            <mat-list-item lines="3">
              <span matListItemTitle class="title">
                <mat-chip-set>
                  <mat-chip
                    disableRipple
                    [highlighted]="true"
                    [attr.data-verdict]="ev.verdict.toLowerCase()"
                  >
                    {{ verdictLabel(ev.verdict) }}
                  </mat-chip>
                </mat-chip-set>
                <code>{{ ev.package }}</code>
              </span>
              <span matListItemLine class="ts">
                <time>{{ fmtTs(ev.ts) }}</time>
              </span>
              <span matListItemLine>{{ reasonLabel(ev.reason) }}</span>
            </mat-list-item>
            @if (!$last) {
              <mat-divider />
            }
          }
        </mat-list>
      }
    }
  `,
  styles: [
    `
      :host { display: block; }
      .header {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 1rem;
        flex-wrap: wrap;
        margin-bottom: 0.75rem;
      }
      mat-card { margin-bottom: 0.75rem; }
      .warn {
        background: var(--mat-sys-tertiary-container);
        color: var(--mat-sys-on-tertiary-container);
      }
      .warn a { color: inherit; }
      .error { color: var(--mat-sys-error); }
      .error mat-card-content { display: flex; align-items: center; gap: 0.5rem; }
      .empty { color: var(--mat-sys-on-surface-variant); }
      .title { display: flex; align-items: center; gap: 0.5rem; }
      .ts { color: var(--mat-sys-on-surface-variant); }
      mat-chip-set { display: inline-flex; }
      mat-chip[data-verdict='block'],
      mat-chip[data-verdict='blocked'],
      mat-chip[data-verdict='deny'],
      mat-chip[data-verdict='denied'] {
        --mat-chip-elevated-selected-container-color: var(--mat-sys-error-container);
        --mat-chip-selected-label-text-color: var(--mat-sys-on-error-container);
      }
      mat-chip[data-verdict='allow'],
      mat-chip[data-verdict='allowed'] {
        --mat-chip-elevated-selected-container-color: var(--mat-sys-secondary-container);
        --mat-chip-selected-label-text-color: var(--mat-sys-on-secondary-container);
      }
    `,
  ],
})
export class JournalPage {
  readonly tv = inject(TvService);
  readonly i18n = inject(I18nService);

  eventsError(): string {
    return this.i18n.httpError(this.tv.events.error());
  }

  verdictLabel(v: string): string {
    return this.i18n.map('verdict', v);
  }

  reasonLabel(r: string): string {
    return this.i18n.map('reason', r);
  }

  fmtTs(ts: string): string {
    const d = new Date(ts);
    return isNaN(d.getTime()) ? ts : this.i18n.fmtDate(d, { dateStyle: 'medium', timeStyle: 'medium' });
  }
}
