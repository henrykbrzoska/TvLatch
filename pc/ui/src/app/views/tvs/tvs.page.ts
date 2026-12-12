import { ChangeDetectionStrategy, Component, inject, signal } from '@angular/core';
import { RouterLink } from '@angular/router';
import { PairedTvStore } from '../paired-tv/paired-tv.store';
import { TvApiService } from '../../core/tv-api.service';
import { I18nService, Tpipe } from '../../i18n/i18n.service';

/**
 * CRUD of the paired TV list (PairedTv): choose the active one,
 * edit name/address, delete. Tokens are not shown directly
 * (plain text in the store — good enough for stage 6).
 */
@Component({
  selector: 'tvs-page',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [RouterLink, Tpipe],
  template: `
    <h2>{{ 'tvs.title' | t }}</h2>
    <p><a routerLink="/pair">{{ 'tvs.pairNew' | t }}</a></p>
    @if (store.pairedTvs.isLoading()) {
      <p>{{ 'common.loading' | t }}</p>
    } @else if (store.pairedTvs.error()) {
      <p class="error">{{ 'common.error' | t: { message: storeError() } }}</p>
    } @else {
      <ul class="tvs">
        @for (t of store.pairedTvs.value() ?? []; track t.id) {
          <li [class.active]="t.id === tv.activeId()">
            <strong>{{ t.name }}</strong>
            <code>{{ t.address }}</code>
            @if (t.id === tv.activeId()) {
              <span class="badge">{{ 'tvs.active' | t }}</span>
            } @else {
              <button type="button" (click)="tv.setActive(t.id)">{{ 'tvs.setActive' | t }}</button>
            }
            <span class="actions">
              <button type="button" (click)="rename(t.id, t.name)">{{ 'tvs.rename' | t }}</button>
              <button type="button" (click)="remove(t.id)">{{ 'common.delete' | t }}</button>
            </span>
          </li>
        } @empty {
          <li>{{ 'tvs.empty' | t }} <a routerLink="/pair">{{ 'tvs.pairFirst' | t }}</a>.</li>
        }
      </ul>
    }
    @if (error()) {
      <p class="error">{{ 'common.error' | t: { message: error()! } }}</p>
    }
  `,
  styles: [
    `
      .error { color: #b00020; }
      .tvs { padding-left: 0; list-style: none; }
      .tvs li { border: 1px solid #ddd; border-radius: 0.5rem; padding: 0.5rem; margin: 0.5rem 0; display: flex; gap: 0.5rem; flex-wrap: wrap; align-items: center; }
      .tvs li.active { border-color: #0a6b2d; }
      .badge { background: #0a6b2d; color: #fff; border-radius: 0.4rem; padding: 0.1rem 0.5rem; font-size: 0.8rem; }
      .actions { display: flex; gap: 0.25rem; margin-left: auto; }
    `,
  ],
})
export class TvsPage {
  protected readonly store = inject(PairedTvStore);
  protected readonly tv = inject(TvApiService);
  private readonly i18n = inject(I18nService);
  protected readonly err = signal<string | null>(null);

  error(): string | null {
    return this.err();
  }

  storeError(): string {
    const e = this.store.pairedTvs.error();
    return e instanceof Error ? e.message : String(e);
  }

  async rename(id: string, current: string): Promise<void> {
    const name = window.prompt(this.i18n.t('tvs.renamePrompt'), current);
    if (!name || name === current) {
      return;
    }
    this.err.set(null);
    try {
      await this.store.update({ id: id as never, name });
    } catch (e) {
      this.err.set(e instanceof Error ? e.message : String(e));
    }
  }

  async remove(id: string): Promise<void> {
    if (this.tv.activeId() === id) {
      this.tv.setActive(null);
    }
    this.err.set(null);
    try {
      await this.store.remove(id as never);
    } catch (e) {
      this.err.set(e instanceof Error ? e.message : String(e));
    }
  }
}
