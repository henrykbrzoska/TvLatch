import { Component, inject, signal } from '@angular/core';
import { MatButtonModule } from '@angular/material/button';
import { MatCardModule } from '@angular/material/card';
import { MatCheckboxModule } from '@angular/material/checkbox';
import { MatFormFieldModule } from '@angular/material/form-field';
import { MatIconModule } from '@angular/material/icon';
import { MatInputModule } from '@angular/material/input';
import { MatListModule } from '@angular/material/list';
import { MatProgressBarModule } from '@angular/material/progress-bar';
import { MatSelectModule } from '@angular/material/select';
import { TimeRange, labelToMinutes, minutesToLabel } from '../api-types';
import { TvService } from '../tv.service';
import { I18nService } from '../i18n/i18n.service';
import { TPipe } from '../i18n/t.pipe';

/**
 * Schedules: edits the time ranges (schedule) of the selected rule.
 * Saved via PUT /api/rules/:package (schedule field of core TimeRange).
 */
@Component({
  selector: 'schedules-page',
  imports: [
    MatButtonModule,
    MatCardModule,
    MatCheckboxModule,
    MatFormFieldModule,
    MatIconModule,
    MatInputModule,
    MatListModule,
    MatProgressBarModule,
    MatSelectModule,
    TPipe,
  ],
  template: `
    <h2>{{ 'sched.title' | t }}</h2>
    @if (!tv.isPaired()) {
      <p class="warn" [innerHTML]="i18n.t('common.pairFirstHtml')"></p>
    }
    <div class="pkg-row">
      <mat-form-field class="pkg-field">
        <mat-label>{{ 'sched.package' | t }}</mat-label>
        <mat-select
          [value]="selected() ?? ''"
          (selectionChange)="select($event.value)"
        >
          <mat-option value="">{{ 'sched.selectNone' | t }}</mat-option>
          @for (rule of tv.rules.value() ?? []; track rule.package) {
            <mat-option [value]="rule.package">{{ rule.package }}</mat-option>
          }
        </mat-select>
      </mat-form-field>
      <button mat-stroked-button type="button" (click)="tv.rules.reload()">
        <mat-icon>refresh</mat-icon>
        {{ 'sched.refresh' | t }}
      </button>
    </div>
    @if (selected()) {
      <h3>{{ selected() }}</h3>
      <mat-list>
        @for (r of ranges(); track $index) {
          <mat-list-item>
            <span matListItemTitle>
              {{ fmt(r.start_minutes) }}–{{ fmt(r.end_minutes) }}
            </span>
            <span matListItemLine>({{ daysLabel(r) }})</span>
            <button
              mat-icon-button
              matListItemMeta
              type="button"
              [attr.aria-label]="'sched.deleteRange' | t"
              (click)="removeRange($index)"
            >
              <mat-icon>delete</mat-icon>
            </button>
          </mat-list-item>
        } @empty {
          <mat-list-item>
            <span matListItemLine>{{ 'sched.noRanges' | t }}</span>
          </mat-list-item>
        }
      </mat-list>

      <mat-card class="add-card" appearance="outlined">
        <mat-card-content>
          <form
            class="add-form"
            (submit)="$event.preventDefault(); addRange(startBox.value, endBox.value)"
          >
            <mat-form-field class="time-field">
              <mat-label>{{ 'sched.from' | t }}</mat-label>
              <input matInput #startBox type="text" value="20:00" size="5" />
            </mat-form-field>
            <mat-form-field class="time-field">
              <mat-label>{{ 'sched.to' | t }}</mat-label>
              <input matInput #endBox type="text" value="22:00" size="5" />
            </mat-form-field>
            <fieldset class="days-fieldset">
              <legend>{{ 'sched.days' | t }}</legend>
              <div class="days">
                @for (d of dayNames(); track $index) {
                  <mat-checkbox
                    [checked]="newDays[$index]"
                    (change)="newDays[$index] = $event.checked"
                  >
                    {{ d }}
                  </mat-checkbox>
                }
              </div>
            </fieldset>
            <button mat-raised-button type="submit">
              <mat-icon>add</mat-icon>
              {{ 'sched.addRange' | t }}
            </button>
          </form>
        </mat-card-content>
      </mat-card>

      <p class="save-row">
        <button
          mat-raised-button
          type="button"
          (click)="save()"
          [disabled]="saving()"
        >
          <mat-icon>save</mat-icon>
          {{ 'sched.save' | t }}
        </button>
      </p>
      @if (saving()) {
        <mat-progress-bar mode="indeterminate" [attr.aria-label]="'sched.saving' | t" />
      }
    }
    @if (error()) {
      <p class="error">{{ 'common.error' | t:{msg: error()} }}</p>
    }
  `,
  styles: [
    `
      .error {
        color: var(--mat-sys-error);
      }
      .warn {
        background: var(--mat-sys-secondary-container);
        color: var(--mat-sys-on-secondary-container);
        padding: 0.5rem 0.75rem;
        border-radius: 0.5rem;
      }
      .pkg-row {
        display: flex;
        gap: 0.75rem;
        flex-wrap: wrap;
        align-items: center;
      }
      .pkg-field {
        flex: 1 1 16rem;
        max-width: 28rem;
      }
      .add-card {
        margin-top: 1rem;
      }
      .add-form {
        display: flex;
        gap: 0.75rem;
        flex-wrap: wrap;
        align-items: start;
      }
      .time-field {
        width: 8rem;
      }
      .days-fieldset {
        border: 1px solid var(--mat-sys-outline-variant);
        border-radius: 0.5rem;
        padding: 0.5rem 0.75rem 0.75rem;
        margin: 0;
      }
      .days {
        display: flex;
        gap: 0.25rem 0.75rem;
        flex-wrap: wrap;
      }
      .save-row {
        margin-top: 1rem;
      }
    `,
  ],
})
export class SchedulesPage {
  readonly tv = inject(TvService);
  readonly i18n = inject(I18nService);
  readonly selected = signal<string | null>(null);
  readonly ranges = signal<TimeRange[]>([]);
  readonly saving = signal(false);
  readonly error = signal<string | null>(null);
  newDays: boolean[] = [true, true, true, true, false, false, false];

  fmt = minutesToLabel;

  dayNames(): string[] {
    // Recomputed per render so a locale switch renames the checkboxes.
    this.i18n.locale();
    return this.i18n.weekdays('short');
  }

  daysLabel(r: TimeRange): string {
    const names = this.i18n.weekdays('short');
    const on = r.days
      .map((v, i) => (v ? names[i] : null))
      .filter((v) => v !== null);
    return on.length === 7 ? this.i18n.t('sched.everyDay') : on.join(', ') || this.i18n.t('sched.noDays');
  }

  select(pkg: string): void {
    this.selected.set(pkg || null);
    const rule = (this.tv.rules.value() ?? []).find((r) => r.package === pkg);
    this.ranges.set(
      (rule?.schedule ?? []).map((r) => ({
        start_minutes: r.start_minutes,
        end_minutes: r.end_minutes,
        days: [...r.days],
      })),
    );
  }

  addRange(start: string, end: string): void {
    const s = labelToMinutes(start);
    const e = labelToMinutes(end);
    if (s === null || e === null || e <= s) {
      this.error.set(this.i18n.t('sched.invalidRange'));
      return;
    }
    this.error.set(null);
    this.ranges.update((rs) => [
      ...rs,
      { start_minutes: s, end_minutes: e, days: [...this.newDays] },
    ]);
  }

  removeRange(i: number): void {
    this.ranges.update((rs) => rs.filter((_, j) => j !== i));
  }

  async save(): Promise<void> {
    const pkg = this.selected();
    const rule = (this.tv.rules.value() ?? []).find((r) => r.package === pkg);
    if (!pkg || !rule) {
      return;
    }
    this.saving.set(true);
    this.error.set(null);
    try {
      await this.tv.updateRule({ ...rule, schedule: this.ranges() });
    } catch (err) {
      this.error.set(this.i18n.httpError(err));
    } finally {
      this.saving.set(false);
    }
  }
}
