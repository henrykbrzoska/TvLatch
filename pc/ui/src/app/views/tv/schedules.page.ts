import { ChangeDetectionStrategy, Component, inject, signal } from '@angular/core';
import { DAY_NAMES, labelToMinutes, minutesToLabel } from '../../core/api-types';
import type { TimeRange } from '../../core/api-types';
import { TvApiService } from '../../core/tv-api.service';

/**
 * Harmonogramy: edycja przedziałów (schedule) wybranej reguły.
 * Zapis przez PUT /api/rules/:package (pole schedule z core TimeRange).
 */
@Component({
  selector: 'schedules-page',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <h2>Harmonogramy</h2>
    @if (!tv.isPaired()) {
      <p class="warn">Najpierw <a href="/pair">sparuj urządzenie</a>.</p>
    }
    <p>
      <label>
        Pakiet
        <select #pkgBox (change)="select(pkgBox.value)">
          <option value="">— wybierz —</option>
          @for (rule of tv.rules.value() ?? []; track rule.package) {
            <option [value]="rule.package">{{ rule.package }}</option>
          }
        </select>
      </label>
      <button type="button" (click)="tv.rules.reload()">Odśwież</button>
    </p>
    @if (selected()) {
      <h3>{{ selected() }}</h3>
      <ul>
        @for (r of ranges(); track $index) {
          <li>
            {{ fmt(r.start_minutes) }}–{{ fmt(r.end_minutes) }}
            ({{ daysLabel(r) }})
            <button type="button" (click)="removeRange($index)">Usuń</button>
          </li>
        } @empty {
          <li>Brak przedziałów — apka bez ograniczeń czasowych.</li>
        }
      </ul>
      <form (submit)="$event.preventDefault(); addRange(startBox.value, endBox.value)">
        <label>Od <input #startBox type="text" value="20:00" size="5" /></label>
        <label>Do <input #endBox type="text" value="22:00" size="5" /></label>
        <fieldset>
          <legend>Dni</legend>
          @for (d of dayNames; track $index) {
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
        <button type="submit">Dodaj przedział</button>
      </form>
      <p>
        <button type="button" (click)="save()" [disabled]="saving()">Zapisz</button>
      </p>
    }
    @if (error()) {
      <p class="error">Błąd: {{ error() }}</p>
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
  readonly selected = signal<string | null>(null);
  readonly ranges = signal<TimeRange[]>([]);
  readonly saving = signal(false);
  readonly error = signal<string | null>(null);
  readonly dayNames = DAY_NAMES;
  newDays: boolean[] = [true, true, true, true, true, false, false];

  fmt = minutesToLabel;

  daysLabel(r: TimeRange): string {
    const on = r.days
      .map((v, i) => (v ? DAY_NAMES[i] : null))
      .filter((v) => v !== null);
    return on.length === 7 ? 'codziennie' : on.join(', ') || 'brak dni';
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
      this.error.set('Zły przedział (format HH:MM, koniec po początku).');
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
