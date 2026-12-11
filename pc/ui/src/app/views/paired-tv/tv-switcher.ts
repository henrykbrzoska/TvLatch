import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { RouterLink } from '@angular/router';
import { TvApiService } from '../../core/tv-api.service';
import { PairedTvStore } from './paired-tv.store';

/**
 * Przełącznik TV: lista PairedTv, kropka /health aktywnego,
 * link do zarządzania (tvs).
 */
@Component({
  selector: 'tv-switcher',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [RouterLink],
  template: `
    <p class="switcher">
      <label>
        TV:
        <select
          [value]="tv.activeId() ?? ''"
          (change)="tv.setActive(sel.value || null)"
          #sel
        >
          <option value="">— wybierz —</option>
          @for (t of store.pairedTvs.value() ?? []; track t.id) {
            <option [value]="t.id">{{ t.name }} ({{ t.address }})</option>
          }
        </select>
      </label>
      <span
        class="dot"
        [class.ok]="healthOk()"
        [title]="healthTitle()"
        aria-label="stan TV"
      ></span>
      <a routerLink="/tvs">Zarządzaj</a>
    </p>
  `,
  styles: [
    `
      .switcher { display: flex; gap: 0.5rem; align-items: center; flex-wrap: wrap; }
      .dot {
        width: 0.7rem; height: 0.7rem; border-radius: 50%;
        background: #c00; display: inline-block;
      }
      .dot.ok { background: #0a6b2d; }
    `,
  ],
})
export class TvSwitcher {
  protected readonly tv = inject(TvApiService);
  protected readonly store = inject(PairedTvStore);

  healthOk(): boolean {
    return this.tv.health.value() !== undefined && !this.tv.health.error();
  }

  healthTitle(): string {
    if (!this.tv.isPaired()) {
      return 'brak aktywnego TV';
    }
    if (this.tv.health.isLoading()) {
      return 'sprawdzanie…';
    }
    return this.tv.health.error() ? 'TV nie odpowiada' : 'TV odpowiada';
  }
}
