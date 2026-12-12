import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { RouterLink, RouterLinkActive, RouterOutlet } from '@angular/router';
import { TvSwitcher } from './views/paired-tv/tv-switcher';
import { TvApiService } from './core/tv-api.service';
import { LanguagePicker } from './i18n/language-picker';
import { Tpipe } from './i18n/i18n.service';

/** PC shell: navigation + TV switcher (PairedTv + /health dot) + language picker. */
@Component({
  selector: 'app-root',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [RouterOutlet, RouterLink, RouterLinkActive, TvSwitcher, LanguagePicker, Tpipe],
  template: `
    <header class="top">
      <h1>{{ 'app.title' | t }}</h1>
      <nav>
        <a routerLink="/status" routerLinkActive="on">{{ 'nav.status' | t }}</a>
        <a routerLink="/apps" routerLinkActive="on">{{ 'nav.apps' | t }}</a>
        <a routerLink="/schedules" routerLinkActive="on">{{ 'nav.schedules' | t }}</a>
        <a routerLink="/journal" routerLinkActive="on">{{ 'nav.journal' | t }}</a>
        <a routerLink="/pair" routerLinkActive="on">{{ 'nav.pair' | t }}</a>
        <a routerLink="/tvs" routerLinkActive="on">{{ 'nav.tvs' | t }}</a>
      </nav>
      <tv-switcher />
      <language-picker />
      @if (tv.isPaired()) {
        <p><button type="button" (click)="tv.setActive(null)">{{ 'shell.unpair' | t }}</button></p>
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
