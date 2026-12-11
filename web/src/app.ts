import { Component, inject } from '@angular/core';
import { RouterLink, RouterLinkActive, RouterOutlet } from '@angular/router';
import { TvService } from './tv.service';

/** Powłoka PWA: nawigacja + przełącznik adresu TV. */
@Component({
  selector: 'app-root',
  imports: [RouterOutlet, RouterLink, RouterLinkActive],
  template: `
    <header class="top">
      <h1>TvLatch</h1>
      <nav>
        <a routerLink="/status" routerLinkActive="on">Status</a>
        <a routerLink="/apps" routerLinkActive="on">Apki</a>
        <a routerLink="/schedules" routerLinkActive="on">Harmonogramy</a>
        <a routerLink="/journal" routerLinkActive="on">Dziennik</a>
        <a routerLink="/pair" routerLinkActive="on">Parowanie</a>
      </nav>
      <p class="tv">
        <label>
          TV:
          <input
            #baseBox
            type="url"
            [value]="tv.apiBase()"
            (change)="tv.setApiBase(baseBox.value)"
          />
        </label>
        @if (tv.isPaired()) {
          <button type="button" (click)="tv.unpair()">Rozparuj</button>
        }
      </p>
    </header>
    <main class="shell">
      <router-outlet />
    </main>
  `,
  styles: [
    `
      .top {
        background: #1a2b4a;
        color: #fff;
        padding: 0.75rem 1rem;
      }
      .top h1 {
        font-size: 1.2rem;
        margin: 0 0 0.5rem;
      }
      nav {
        display: flex;
        gap: 0.25rem;
        flex-wrap: wrap;
      }
      nav a {
        color: #cfe0ff;
        padding: 0.4rem 0.7rem;
        border-radius: 0.4rem;
        text-decoration: none;
      }
      nav a.on {
        background: #ffffff2e;
        color: #fff;
      }
      .tv {
        display: flex;
        gap: 0.5rem;
        align-items: end;
        margin: 0.5rem 0 0;
      }
      .tv label {
        display: flex;
        flex-direction: column;
        font-size: 0.8rem;
        flex: 1;
      }
      .tv input {
        min-width: 12rem;
      }
      .shell {
        font-family: system-ui, sans-serif;
        margin: 0 auto;
        max-width: 46rem;
        padding: 1rem;
      }
    `,
  ],
})
export class App {
  readonly tv = inject(TvService);
}
