import { ChangeDetectionStrategy, Component, inject, signal } from '@angular/core';
import { form, required, FormField } from '@angular/forms/signals';
import type { AppPolicy } from '../../core/api-types';
import { TvApiService } from '../../core/tv-api.service';

/** Lista apek: blokada / limit dzienny / +15 min / usuwanie. */
@Component({
  selector: 'apps-page',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [FormField],
  template: `
    <h2>Apki</h2>
    @if (!tv.isPaired()) {
      <p class="warn">Najpierw <a href="/pair">sparuj urządzenie</a>.</p>
    }
    <p><button type="button" (click)="tv.rules.reload()">Odśwież</button></p>
    @if (tv.rules.isLoading()) {
      <p>Ładowanie reguł…</p>
    } @else if (tv.rules.error()) {
      <p class="error">Błąd reguł: {{ rulesError() }}</p>
    } @else {
      <ul class="rules">
        @for (rule of tv.rules.value() ?? []; track rule.package) {
          <li>
            <code>{{ rule.package }}</code>
            <span class="mode">{{ rule.mode }}</span>
            @if (rule.mode === 'limit') {
              <span>{{ rule.daily_minutes }} min/dzień</span>
            }
            <span class="actions">
              <button type="button" (click)="setMode(rule, 'allow')">Zezwól</button>
              <button type="button" (click)="setMode(rule, 'block')">Blokuj</button>
              <button type="button" (click)="grant(rule)">+15 min</button>
              <button type="button" (click)="remove(rule.package)">Usuń</button>
            </span>
          </li>
        } @empty {
          <li>Brak reguł. Dodaj pierwszą formularzem poniżej.</li>
        }
      </ul>
    }
    @if (error()) {
      <p class="error">Błąd: {{ error() }}</p>
    }
    <h3>Dodaj regułę</h3>
    <form (submit)="$event.preventDefault(); add()">
      <label>
        Pakiet
        <input type="text" placeholder="np. com.netflix.ninja" [formField]="ruleForm.package" />
      </label>
      <label>
        Tryb
        <select [formField]="ruleForm.mode">
          <option value="allow">allow</option>
          <option value="block">block</option>
          <option value="limit">limit</option>
        </select>
      </label>
      <label>
        Minut dziennie
        <input type="number" [formField]="ruleForm.minutes" />
      </label>
      <button type="submit">Dodaj</button>
    </form>
  `,
  styles: [
    `
      .error { color: #b00020; }
      .warn { background: #fff4d6; padding: 0.5rem; }
      .rules { padding-left: 0; list-style: none; }
      .rules li { border: 1px solid #ddd; border-radius: 0.5rem; padding: 0.5rem; margin: 0.5rem 0; display: flex; gap: 0.5rem; flex-wrap: wrap; align-items: center; }
      .mode { font-weight: bold; }
      .actions { display: flex; gap: 0.25rem; flex-wrap: wrap; margin-left: auto; }
      form { display: flex; gap: 0.75rem; flex-wrap: wrap; align-items: end; }
      label { display: flex; flex-direction: column; gap: 0.25rem; }
    `,
  ],
})
export class AppsPage {
  readonly tv = inject(TvApiService);
  readonly error = signal<string | null>(null);

  readonly ruleForm = form(
    signal({ package: '', mode: 'block', minutes: 0 }),
    (schema) => {
      required(schema.package, { message: 'Podaj pakiet' });
    },
  );

  rulesError(): string {
    const e = this.tv.rules.error();
    return e instanceof Error ? e.message : String(e);
  }

  async add(): Promise<void> {
    const pkg = this.ruleForm.package().value().trim();
    if (!pkg) {
      return;
    }
    const mode = this.ruleForm.mode().value();
    const rule: AppPolicy = {
      package: pkg,
      mode: mode === 'allow' || mode === 'limit' ? mode : 'block',
      daily_minutes: Number(this.ruleForm.minutes().value()) || 0,
      schedule: [],
    };
    await this.guarded(() => this.tv.saveRule(rule));
  }

  async setMode(rule: AppPolicy, mode: 'allow' | 'block'): Promise<void> {
    await this.guarded(() => this.tv.updateRule({ ...rule, mode }));
  }

  async grant(rule: AppPolicy): Promise<void> {
    await this.guarded(() => this.tv.grantMinutes(rule.package, 15));
  }

  async remove(pkg: string): Promise<void> {
    await this.guarded(() => this.tv.deleteRule(pkg));
  }

  private async guarded(fn: () => Promise<void>): Promise<void> {
    this.error.set(null);
    try {
      await fn();
    } catch (err) {
      this.error.set(err instanceof Error ? err.message : String(err));
    }
  }
}
