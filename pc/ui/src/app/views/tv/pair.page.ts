import { ChangeDetectionStrategy, Component, inject, signal } from '@angular/core';
import { form, required, FormField } from '@angular/forms/signals';
import { TvApiService } from '../../core/tv-api.service';

/**
 * Parowanie: adres TV + kod z ekranu TV → PairedTv.create + aktywny.
 * Token trzymany jawnym tekstem w PairedTv (jak localStorage w PWA).
 */
@Component({
  selector: 'pair-page',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [FormField],
  template: `
    <h2>Parowanie</h2>
    <p>
      Wpisz adres TV i 6-cyfrowy kod pokazany na ekranie TV.
      Token zapisywany jest jako PairedTv (jawnym tekstem, jak localStorage w PWA).
    </p>
    <form (submit)="$event.preventDefault(); submit()">
      <label>
        Adres TV
        <input type="text" placeholder="http://127.0.0.1:4317" [formField]="pairForm.address" />
      </label>
      <label>
        Nazwa
        <input type="text" placeholder="np. Salon" [formField]="pairForm.name" />
      </label>
      <label>
        Kod parowania
        <input type="text" inputmode="numeric" [formField]="pairForm.code" />
      </label>
      <button type="submit" [disabled]="busy()">Paruj</button>
    </form>
    <p>
      <button type="button" (click)="generate()" [disabled]="busy()">
        {{ busy() ? 'Generowanie…' : 'Pokaż kod (testowe API)' }}
      </button>
      @if (generated()) {
        <span class="code">Kod z TV: <strong>{{ generated() }}</strong></span>
      }
    </p>
    @if (error()) {
      <p class="error">Błąd: {{ error() }}</p>
    }
    @if (tv.isPaired()) {
      <p class="ok">Sparowano z {{ tv.activeTv()?.name }}. Token zapisany.</p>
    } @else {
      <p>Brak aktywnego TV — funkcje wymagające API są zablokowane.</p>
    }
  `,
  styles: [
    `
      .error { color: #b00020; }
      .ok { color: #0a6b2d; }
      .code { margin-left: 0.75rem; }
      form { display: flex; gap: 0.75rem; align-items: end; flex-wrap: wrap; margin-top: 1rem; }
      label { display: flex; flex-direction: column; gap: 0.25rem; }
    `,
  ],
})
export class PairPage {
  readonly tv = inject(TvApiService);
  readonly busy = signal(false);
  readonly error = signal<string | null>(null);
  readonly generated = signal<string | null>(null);

  readonly pairForm = form(
    signal({ address: 'http://127.0.0.1:4318', name: '', code: '' }),
    (schema) => {
      required(schema.address, { message: 'Podaj adres' });
      required(schema.code, { message: 'Podaj kod' });
    },
  );

  async generate(): Promise<void> {
    this.busy.set(true);
    this.error.set(null);
    try {
      const res = await this.tv.pairCode(this.pairForm.address().value());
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
      await this.tv.pair(
        this.pairForm.address().value(),
        this.pairForm.name().value(),
        this.pairForm.code().value(),
      );
    } catch (err) {
      this.error.set(err instanceof Error ? err.message : String(err));
    } finally {
      this.busy.set(false);
    }
  }
}
