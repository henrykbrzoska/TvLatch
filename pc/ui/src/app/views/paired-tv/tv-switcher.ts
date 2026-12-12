import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { RouterLink } from '@angular/router';
import { TvApiService } from '../../core/tv-api.service';
import { PairedTvStore } from './paired-tv.store';
import { I18nService, Tpipe } from '../../i18n/i18n.service';

/**
 * TV switcher: PairedTv list, /health dot of the active TV,
 * link to management (tvs).
 */
@Component({
  selector: 'tv-switcher',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [RouterLink, Tpipe],
  template: `
    <p class="switcher">
      <label>
        {{ 'switcher.tv' | t }}
        <select
          [value]="tv.activeId() ?? ''"
          (change)="tv.setActive(sel.value || null)"
          #sel
        >
          <option value="">{{ 'common.select' | t }}</option>
          @for (t of store.pairedTvs.value() ?? []; track t.id) {
            <option [value]="t.id">{{ t.name }} ({{ t.address }})</option>
          }
        </select>
      </label>
      <span
        class="dot"
        [class.ok]="healthOk()"
        [title]="healthTitle()"
        [attr.aria-label]="'switcher.state' | t"
      ></span>
      <a routerLink="/tvs">{{ 'switcher.manage' | t }}</a>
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
  private readonly i18n = inject(I18nService);

  healthOk(): boolean {
    return this.tv.health.value() !== undefined && !this.tv.health.error();
  }

  healthTitle(): string {
    if (!this.tv.isPaired()) {
      return this.i18n.t('switcher.noActive');
    }
    if (this.tv.health.isLoading()) {
      return this.i18n.t('switcher.checking');
    }
    return this.i18n.t(this.tv.health.error() ? 'switcher.notResponding' : 'switcher.responding');
  }
}
