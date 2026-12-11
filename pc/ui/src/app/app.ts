import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { RouterLink, RouterLinkActive, RouterOutlet } from '@angular/router';
import { TvSwitcher } from './views/paired-tv/tv-switcher';
import { TvApiService } from './core/tv-api.service';

/** Powłoka PC: nawigacja + przełącznik TV (PairedTv + kropka /health). */
@Component({
  selector: 'app-root',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [RouterOutlet, RouterLink, RouterLinkActive, TvSwitcher],
  template: `
    <header class="top">
      <h1>TvLatch PC</h1>
      <nav>
        <a routerLink="/status" routerLinkActive="on">Status</a>
        <a routerLink="/apps" routerLinkActive="on">Apki</a>
        <a routerLink="/schedules" routerLinkActive="on">Harmonogramy</a>
        <a routerLink="/journal" routerLinkActive="on">Dziennik</a>
        <a routerLink="/pair" routerLinkActive="on">Parowanie</a>
        <a routerLink="/tvs" routerLinkActive="on">Telewizory</a>
      </nav>
      <tv-switcher />
      @if (tv.isPaired()) {
        <p><button type="button" (click)="tv.setActive(null)">Rozparuj (odznacz aktywny)</button></p>
      }
    </header>
    <main class="shell">
      <router-outlet />
    </main>
  `,
  styles: [
    `
      .top { background: #1a2b4a; color: #fff; padding: 0.75rem 1rem; }
      .top h1 { font-size: 1.2rem; margin: 0 0 0.5rem; }
      nav { display: flex; gap: 0.25rem; flex-wrap: wrap; }
      nav a { color: #cfe0ff; padding: 0.4rem 0.7rem; border-radius: 0.4rem; text-decoration: none; }
      nav a.on { background: #ffffff2e; color: #fff; }
      .shell { font-family: system-ui, sans-serif; margin: 0 auto; max-width: 46rem; padding: 1rem; }
    `,
  ],
})
export class App {
  readonly tv = inject(TvApiService);
}
