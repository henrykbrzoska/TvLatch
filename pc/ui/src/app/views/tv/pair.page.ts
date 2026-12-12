import { ChangeDetectionStrategy, Component, inject, signal } from '@angular/core';
import { form, required, FormField } from '@angular/forms/signals';
import { TvApiService } from '../../core/tv-api.service';
import { TvDiscoveryService } from '../../core/tv-discovery.service';
import { I18nService, Tpipe } from '../../i18n/i18n.service';

/**
 * Pairing: TV address + code from the TV screen → PairedTv.create + set active.
 * The token is kept in plain text in PairedTv (like localStorage in the PWA).
 */
@Component({
  selector: 'pair-page',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [FormField, Tpipe],
  template: `
    <h2>{{ 'pair.title' | t }}</h2>
    <p>{{ 'pair.intro' | t }}</p>
    <form (submit)="$event.preventDefault(); submit()">
      <label>
        {{ 'pair.address' | t }}
        <input type="text" placeholder="http://127.0.0.1:4317" [formField]="pairForm.address" />
      </label>
      <label>
        {{ 'pair.name' | t }}
        <input type="text" [placeholder]="'pair.namePlaceholder' | t" [formField]="pairForm.name" />
      </label>
      <label>
        {{ 'pair.code' | t }}
        <input type="text" inputmode="numeric" [formField]="pairForm.code" />
      </label>
      <button type="submit" [disabled]="busy()">{{ 'pair.submit' | t }}</button>
    </form>
    <p>
      <button type="button" (click)="discovery.discover()" [disabled]="discovery.searching()">
        {{ discovery.searching() ? ('pair.searching' | t) : ('pair.find' | t) }}
      </button>
      @if (discovery.found().length > 0) {
        <span class="found">{{ 'common.foundCount' | t: { count: discovery.found().length } }}</span>
      } @else if (discovery.error()) {
        <span class="error">{{ 'pair.discoveryError' | t: { message: discovery.error()! } }}</span>
      }
    </p>
    @if (discovery.found().length > 0) {
      <ul class="found-list">
        @for (d of discovery.found(); track d.name) {
          <li>
            <button type="button" (click)="useFound(d.address)" [title]="'pair.useAddress' | t">
              {{ d.name }} — {{ d.address }}
            </button>
            @if (d.txt['ver'] || d.txt['api']) {
              <small>{{ 'pair.apiVer' | t: { api: d.txt['api'] ?? '?', ver: d.txt['ver'] ?? '?' } }}</small>
            }
          </li>
        }
      </ul>
    }
    <p>
      <button type="button" (click)="generate()" [disabled]="busy()">
        {{ busy() ? ('pair.generating' | t) : ('pair.showCode' | t) }}
      </button>
      @if (generated()) {
        <span class="code">{{ 'pair.codeFromTv' | t }} <strong>{{ generated() }}</strong></span>
      }
    </p>
    @if (error()) {
      <p class="error">{{ 'common.error' | t: { message: error()! } }}</p>
    }
    @if (tv.isPaired()) {
      <p class="ok">{{ 'pair.pairedWith' | t: { name: tv.activeTv()?.name ?? '' } }}</p>
    } @else {
      <p>{{ 'pair.noActive' | t }}</p>
    }
  `,
  styles: [
    `
      .error { color: #b00020; }
      .ok { color: #0a6b2d; }
      .code { margin-left: 0.75rem; }
      .found { margin-left: 0.75rem; color: #0a6b2d; }
      .found-list { margin: 0.5rem 0; padding-left: 1.25rem; }
      .found-list small { margin-left: 0.5rem; color: #555; }
      form { display: flex; gap: 0.75rem; align-items: end; flex-wrap: wrap; margin-top: 1rem; }
      label { display: flex; flex-direction: column; gap: 0.25rem; }
    `,
  ],
})
export class PairPage {
  readonly tv = inject(TvApiService);
  readonly discovery = inject(TvDiscoveryService);
  private readonly i18n = inject(I18nService);
  readonly busy = signal(false);
  readonly error = signal<string | null>(null);
  readonly generated = signal<string | null>(null);

  readonly pairForm = form(
    signal({ address: 'http://127.0.0.1:4318', name: '', code: '' }),
    (schema) => {
      required(schema.address, { message: this.i18n.t('pair.enterAddress') });
      required(schema.code, { message: this.i18n.t('pair.enterCode') });
    },
  );

  /** Clicking a found TV fills its address into the field (manual entry still works). */
  useFound(address: string): void {
    this.pairForm.address().value.set(address);
  }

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
