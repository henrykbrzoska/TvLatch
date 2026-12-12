import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { labelToMinutes, minutesToLabel } from '../../core/api-types';
import type { TimeRange } from '../../core/api-types';
import { TvApiService } from '../../core/tv-api.service';
import { I18nService, Tpipe } from '../../i18n/i18n.service';
import type { TranslationKey } from '../../i18n/locales/en';

/**
 * Schedules: edits the time ranges (schedule) of the selected rule.
 * Saved via PUT /api/rules/:package (schedule field of core TimeRange).
 */
@Component({
  selector: 'schedules-page',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [Tpipe],
  template: `
    <h2>{{ 'schedules.title' | t }}</h2>
    @if (!tv.isPaired()) {
      <p class="warn"><a href="/pair">{{ 'common.pairFirst' | t }}</a></p>
    }
    <p>
      <label>
        {{ 'schedules.package' | t }}
        <select #pkgBox (change)="select(pkgBox.value)">
          <option value="">{{ 'common.select' | t }}</option>
          @for (rule of tv.rules.value() ?? []; track rule.package) {
            <option [value]="rule.package">{{ rule.package }}</option>
          }
        </select>
      </label>
      <button type="button" (click)="tv.rules.reload()">{{ 'common.refresh' | t }}</button>
    </p>
    @if (selected()) {
      <h3>{{ selected() }}</h3>
      <ul>
        @for (r of ranges(); track $index) {
          <li>
            {{ fmt(r.start_minutes) }}–{{ fmt(r.end_minutes) }}
            ({{ daysLabel(r) }})
            <button type="button" (click)="removeRange($index)">{{ 'schedules.delete' | t }}</button>
          </li>
        } @empty {
          <li>{{ 'schedules.empty' | t }}</li>
        }
      </ul>
      <form (submit)="$event.preventDefault(); addRange(startBox.value, endBox.value)">
        <label>{{ 'schedules.from' | t }} <input #startBox type="text" value="20:00" size="5" /></label>
        <label>{{ 'schedules.to' | t }} <input #endBox type="text" value="22:00" size="5" /></label>
        <fieldset>
          <legend>{{ 'schedules.days' | t }}</legend>
          @for (d of dayNames(); track $index) {
            <label class="day">
              <input
                type="checkbox"
                [checked]="newDays[$index]"
                (change)="newDays[$index] = dayBox.checked"
                #dayBox
              />
              {{ d }}
            </label>
          }
        </fieldset>
        <button type="submit">{{ 'schedules.addRange' | t }}</button>
      </form>
      <p>
        <button type="button" (click)="save()" [disabled]="saving()">{{ 'schedules.save' | t }}</button>
      </p>
    }
    @if (error()) {
      <p class="error">{{ 'common.error' | t: { message: error()! } }}</p>
    }
  `,
  styles: [
    `
      .error { color: #b00020; }
      .warn { background: #fff4d6; padding: 0.5rem; }
      form { display: flex; gap: 0.75rem; flex-wrap: wrap; align-items: end; margin-top: 1rem; }
      label { display: flex; flex-direction: column; gap: 0.25rem; }
      .day { flex-direction: row; align-items: center; }
      fieldset { display: flex; gap: 0.5rem; flex-wrap: wrap; }
    `,
  ],
})
export class SchedulesPage {
  readonly tv = inject(TvApiService);
  private readonly i18n = inject(I18nService);
  readonly selected = signal<string | null>(null);
  readonly ranges = signal<TimeRange[]>([]);
  readonly saving = signal(false);
  readonly error = signal<string | null>(null);
  newDays: boolean[] = [true, true, true, true, true, false, false];

  fmt = minutesToLabel;

  /** Localized short day names (Mon..Sun) for the current locale. */
  readonly dayNames = computed(() =>
    [0, 1, 2, 3, 4, 5, 6].map((i) => this.i18n.t(`schedules.day${i}` as TranslationKey)),
  );

  daysLabel(r: TimeRange): string {
    const names = this.dayNames();
    const on = r.days
      .map((v, i) => (v ? names[i] : null))
      .filter((v) => v !== null);
    if (on.length === 7) return this.i18n.t('schedules.everyDay');
    return on.join(', ') || this.i18n.t('schedules.noDays');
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
      this.error.set(this.i18n.t('schedules.invalidRange'));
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
      this.error.set(err instanceof Error ? err.message : String(err));
    } finally {
      this.saving.set(false);
    }
  }
}
