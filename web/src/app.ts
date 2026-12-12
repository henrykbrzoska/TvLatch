import { Component, inject } from '@angular/core';
import { RouterLink, RouterLinkActive, RouterOutlet } from '@angular/router';
import { MatToolbarModule } from '@angular/material/toolbar';
import { MatButtonModule } from '@angular/material/button';
import { MatIconModule } from '@angular/material/icon';
import { MatFormFieldModule } from '@angular/material/form-field';
import { MatInputModule } from '@angular/material/input';
import { MatTabsModule } from '@angular/material/tabs';
import { TvService } from './tv.service';
import { I18nService } from './i18n/i18n.service';
import { TPipe } from './i18n/t.pipe';
import { LangPicker } from './lang-picker';

/** PWA shell: toolbar + navigation tabs + TV address switcher. */
@Component({
  selector: 'app-root',
  imports: [
    RouterOutlet,
    RouterLink,
    RouterLinkActive,
    MatToolbarModule,
    MatButtonModule,
    MatIconModule,
    MatFormFieldModule,
    MatInputModule,
    MatTabsModule,
    TPipe,
    LangPicker,
  ],
  template: `
    <mat-toolbar color="primary" class="top">
      <mat-icon aria-hidden="true">tv</mat-icon>
      <span class="brand">TvLatch</span>
      <span class="spacer"></span>
      <lang-picker />
      <mat-form-field class="tv-field" subscriptSizing="dynamic">
        <mat-label>{{ 'common.tvAddress' | t }}</mat-label>
        <input
          matInput
          #baseBox
          type="url"
          [value]="tv.apiBase()"
          (change)="tv.setApiBase(baseBox.value)"
        />
      </mat-form-field>
      @if (tv.isPaired()) {
        <button mat-stroked-button type="button" (click)="tv.unpair()">
          <mat-icon>link_off</mat-icon>
          {{ 'common.unpair' | t }}
        </button>
      }
    </mat-toolbar>
    <nav mat-tab-nav-bar [tabPanel]="panel" class="tabs">
      <a
        mat-tab-link
        routerLink="/status"
        routerLinkActive
        #rlaStatus="routerLinkActive"
        [active]="rlaStatus.isActive"
      >
        <mat-icon>monitor</mat-icon> {{ 'nav.status' | t }}
      </a>
      <a
        mat-tab-link
        routerLink="/apps"
        routerLinkActive
        #rlaApps="routerLinkActive"
        [active]="rlaApps.isActive"
      >
        <mat-icon>apps</mat-icon> {{ 'nav.apps' | t }}
      </a>
      <a
        mat-tab-link
        routerLink="/schedules"
        routerLinkActive
        #rlaSched="routerLinkActive"
        [active]="rlaSched.isActive"
      >
        <mat-icon>schedule</mat-icon> {{ 'nav.schedules' | t }}
      </a>
      <a
        mat-tab-link
        routerLink="/journal"
        routerLinkActive
        #rlaJournal="routerLinkActive"
        [active]="rlaJournal.isActive"
      >
        <mat-icon>history</mat-icon> {{ 'nav.log' | t }}
      </a>
      <a
        mat-tab-link
        routerLink="/pair"
        routerLinkActive
        #rlaPair="routerLinkActive"
        [active]="rlaPair.isActive"
      >
        <mat-icon>qr_code</mat-icon> {{ 'nav.pairing' | t }}
      </a>
    </nav>
    <mat-tab-nav-panel #panel>
      <main class="shell">
        <router-outlet />
      </main>
    </mat-tab-nav-panel>
  `,
  styles: [
    `
      .top {
        position: sticky;
        top: 0;
        z-index: 10;
      }
      .brand {
        font-weight: 700;
        letter-spacing: 0.02em;
        margin-left: 0.5rem;
      }
      .spacer {
        flex: 1 1 auto;
      }
      .tv-field {
        width: min(22rem, 40vw);
        margin-right: 0.5rem;
      }
      .tabs {
        position: sticky;
        top: var(--mat-toolbar-standard-height, 64px);
        z-index: 9;
        background: var(--mat-sys-surface);
      }
      .tabs mat-icon {
        margin-right: 0.4rem;
      }
      .shell {
        margin: 0 auto;
        max-width: 72rem;
        padding: 1rem 1.25rem 2rem;
      }
      @media (max-width: 560px) {
        .shell {
          padding: 0.75rem;
        }
        .tv-field {
          width: 10rem;
        }
      }
    `,
  ],
})
export class App {
  readonly tv = inject(TvService);
  readonly i18n = inject(I18nService);
}
