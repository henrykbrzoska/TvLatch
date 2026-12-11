import { ChangeDetectionStrategy, Component, inject, signal } from '@angular/core';
import { RouterLink } from '@angular/router';
import { PairedTvStore } from '../paired-tv/paired-tv.store';
import { TvApiService } from '../../core/tv-api.service';

/**
 * CRUD listy sparowanych TV (PairedTv): wybór aktywnego,
 * edycja nazwy/adresu, usuwanie. Tokenów nie pokazujemy wprost
 * (jawny tekst w store — wystarczy na etap 6).
 */
@Component({
  selector: 'tvs-page',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [RouterLink],
  template: `
    <h2>Telewizory</h2>
    <p><a routerLink="/pair">Sparuj nowy TV</a></p>
    @if (store.pairedTvs.isLoading()) {
      <p>Ładowanie…</p>
    } @else if (store.pairedTvs.error()) {
      <p class="error">Błąd: {{ store.pairedTvs.error() }}</p>
    } @else {
      <ul class="tvs">
        @for (t of store.pairedTvs.value() ?? []; track t.id) {
          <li [class.active]="t.id === tv.activeId()">
            <strong>{{ t.name }}</strong>
            <code>{{ t.address }}</code>
            @if (t.id === tv.activeId()) {
              <span class="badge">aktywny</span>
            } @else {
              <button type="button" (click)="tv.setActive(t.id)">Ustaw aktywny</button>
            }
            <span class="actions">
              <button type="button" (click)="rename(t.id, t.name)">Zmień nazwę</button>
              <button type="button" (click)="remove(t.id)">Usuń</button>
            </span>
          </li>
        } @empty {
          <li>Brak sparowanych TV. <a routerLink="/pair">Sparuj pierwszy</a>.</li>
        }
      </ul>
    }
    @if (error()) {
      <p class="error">Błąd: {{ error() }}</p>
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
  protected readonly err = signal<string | null>(null);

  error(): string | null {
    return this.err();
  }

  async rename(id: string, current: string): Promise<void> {
    const name = window.prompt('Nazwa TV', current);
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
