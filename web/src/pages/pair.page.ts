import { Component, inject, signal } from '@angular/core';
import { form, required, FormField } from '@angular/forms/signals';
import { TvService } from '../tv.service';

/** Parowanie: kod z ekranu TV → token w localStorage. */
@Component({
  selector: 'pair-page',
  imports: [FormField],
  template: `
    <h2>Parowanie</h2>
    <p>
      Wpisz 6-cyfrowy kod pokazany na ekranie TV.
      Token zapisywany jest w przeglądarce (localStorage).
    </p>
    <p>
      <button type="button" (click)="generate()" [disabled]="busy()">
        {{ busy() ? 'Generowanie…' : 'Pokaż kod (testowe API)' }}
      </button>
      @if (generated()) {
        <span class="code">Kod z TV: <strong>{{ generated() }}</strong></span>
      }
    </p>
    <form (submit)="$event.preventDefault(); submit()">
      <label>
        Kod parowania
        <input type="text" inputmode="numeric" [formField]="pairForm.code" />
      </label>
      <button type="submit" [disabled]="busy()">Paruj</button>
    </form>
    @if (error()) {
      <p class="error">Błąd: {{ error() }}</p>
    }
    @if (tv.isPaired()) {
      <p class="ok">Sparowano. Token zapisany w tym urządzeniu.</p>
      <p><button type="button" (click)="tv.unpair()">Rozparuj</button></p>
    } @else {
      <p>Brak tokenu — funkcje wymagające API są zablokowane.</p>
    }
  `,
  styles: [
    `
      .error { color: #b00020; }
      .ok { color: #0a6b2d; }
      .code { margin-left: 0.75rem; }
      form { display: flex; gap: 0.75rem; align-items: end; margin-top: 1rem; }
      label { display: flex; flex-direction: column; gap: 0.25rem; }
    `,
  ],
})
export class PairPage {
  readonly tv = inject(TvService);
  readonly busy = signal(false);
  readonly error = signal<string | null>(null);
  readonly generated = signal<string | null>(null);

  readonly pairForm = form(signal({ code: '' }), (schema) => {
    required(schema.code, { message: 'Podaj kod' });
  });

  async generate(): Promise<void> {
    this.busy.set(true);
    this.error.set(null);
    try {
      const res = await this.tv.pairCode();
      this.generated.set(res.code);
      this.pairForm.code().value.set(res.code);
    } catch (err) {
      this.error.set(err instanceof Error ? err.message : String(err));
    } finally {
      this.busy.set(false);
    }
  }

  async submit(): Promise<void> {
    this.busy.set(true);
    this.error.set(null);
    try {
      await this.tv.pair(this.pairForm.code().value());
    } catch (err) {
      this.error.set(err instanceof Error ? err.message : String(err));
    } finally {
      this.busy.set(false);
    }
  }
}
