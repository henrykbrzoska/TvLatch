import { Component, DestroyRef, inject, signal } from '@angular/core';
import { JsonPipe } from '@angular/common';
import { MatButtonModule } from '@angular/material/button';
import { MatCardModule } from '@angular/material/card';
import { MatChipsModule } from '@angular/material/chips';
import { MatDividerModule } from '@angular/material/divider';
import { MatFormFieldModule } from '@angular/material/form-field';
import { MatInputModule } from '@angular/material/input';
import { MatProgressBarModule } from '@angular/material/progress-bar';
import { MatSlideToggleModule } from '@angular/material/slide-toggle';
import { TvService } from '../tv.service';
import { I18nService } from '../i18n/i18n.service';
import { TPipe } from '../i18n/t.pipe';

const PREVIEW_INTERVAL_MS = 5000;
const LIVE_INTERVAL_MS = 5000;

/** Status / live: heartbeat, foreground app, screen preview, global lock + actions. */
@Component({
  selector: 'status-page',
  imports: [
    JsonPipe,
    MatButtonModule,
    MatCardModule,
    MatChipsModule,
    MatDividerModule,
    MatFormFieldModule,
    MatInputModule,
    MatProgressBarModule,
    MatSlideToggleModule,
    TPipe,
  ],
  template: `
    <h2>{{ 'status.title' | t }}</h2>
    @if (!tv.isPaired()) {
      <p class="warn" [innerHTML]="i18n.t('common.pairFirstHtml')"></p>
    }
    <div class="toolbar">
      <button mat-raised-button type="button" (click)="tv.refreshAll()">{{ 'common.refresh' | t }}</button>
    </div>

    <mat-card appearance="outlined" class="section">
      <mat-card-header>
        <mat-card-title>{{ 'status.section' | t }}</mat-card-title>
      </mat-card-header>
      <mat-card-content>
        @if (tv.status.isLoading()) {
          <mat-progress-bar mode="indeterminate" />
          <p>{{ 'status.loading' | t }}</p>
        } @else if (tv.status.error()) {
          <p class="error">{{ 'status.loadError' | t:{msg: statusError()} }}</p>
        } @else if (tv.status.value()) {
          <dl>
            <dt>{{ 'status.locked' | t }}</dt>
            <dd>
              <mat-chip-set [attr.aria-label]="'status.locked' | t">
                <mat-chip [highlighted]="tv.status.value()!.locked">
                  {{ tv.status.value()!.locked ? ('common.yes' | t) : ('common.no' | t) }}
                </mat-chip>
              </mat-chip-set>
            </dd>
            <dt>{{ 'status.activeApp' | t }}</dt>
            <dd>
              @if (tv.status.value()!.foreground?.package; as pkg) {
                <mat-chip-set [attr.aria-label]="'status.activeApp' | t">
                  <mat-chip>{{ pkg }}</mat-chip>
                </mat-chip-set>
              } @else {
                {{ 'common.none' | t }}
              }
            </dd>
            @if (tv.status.value()!.foreground?.since) {
              <dt>{{ 'status.since' | t }}</dt>
              <dd>{{ fmtTs(tv.status.value()!.foreground!.since) }}</dd>
            }
            <dt>{{ 'status.lockUntil' | t }}</dt>
            <dd>{{ tv.status.value()!.lock_until ? fmtTs(tv.status.value()!.lock_until!) : ('common.none' | t) }}</dd>
            <dt>{{ 'status.heartbeat' | t }}</dt>
            <dd>{{ fmtTs(tv.status.value()!.heartbeat) }}</dd>
          </dl>
        }
      </mat-card-content>
    </mat-card>

    <mat-divider />

    <mat-card appearance="outlined" class="section">
      <mat-card-header>
        <mat-card-title>{{ 'status.preview' | t }}</mat-card-title>
      </mat-card-header>
      <mat-card-content>
        <div class="preview-bar">
          <mat-slide-toggle [checked]="autoPreview()" (change)="autoPreview.set($event.checked)">
            {{ 'status.auto' | t }}
          </mat-slide-toggle>
          <button
            mat-stroked-button
            type="button"
            (click)="refreshPreview()"
            [disabled]="previewBusy() || !tv.isPaired()"
          >
            {{ 'status.refreshPreview' | t }}
          </button>
          @if (previewAt()) {
            <span class="dim">{{ 'status.refreshedAt' | t:{time: previewAt()} }}</span>
          }
        </div>
        @if (previewBusy()) {
          <mat-progress-bar mode="indeterminate" />
        }
        <div class="preview">
          @if (previewUrl(); as url) {
            <img [src]="url" [alt]="'status.previewAlt' | t" />
          } @else {
            <div class="preview-placeholder">
              <svg viewBox="0 0 24 24" width="48" height="48" aria-hidden="true">
                <rect x="2" y="4" width="20" height="13" rx="2" fill="none" stroke="currentColor" stroke-width="1.6" />
                <path d="M8 21h8M12 17v4" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" />
              </svg>
              @switch (tv.captureState()) {
                @case ('no-consent') {
                  <p>{{ 'status.noConsent' | t }}</p>
                }
                @case ('warming-up') {
                  <p>{{ 'status.warmingUp' | t }}</p>
                }
                @default {
                  <p>{{ noImageText() }}</p>
                }
              }
              <p class="dim">
                {{ 'status.activeAppLabel' | t:{pkg: tv.status.value()?.foreground?.package ?? '—'} }}
              </p>
            </div>
          }
        </div>
        <div class="capture-bar">
          <span class="dot" [class]="captureClass()"></span>
          <span>{{ captureText() }}</span>
        </div>
      </mat-card-content>
    </mat-card>

    <mat-divider />

    <mat-card appearance="outlined" class="section">
      <mat-card-header>
        <mat-card-title>{{ 'status.live' | t }}</mat-card-title>
      </mat-card-header>
      <mat-card-content>
        @if (tv.live.isLoading()) {
          <mat-progress-bar mode="indeterminate" />
          <p>{{ 'status.liveLoading' | t }}</p>
        } @else if (tv.live.error()) {
          <p class="error">{{ 'status.liveError' | t:{msg: liveError()} }}</p>
        } @else if (tv.live.value()) {
          <dl>
            <dt>{{ 'status.uptime' | t }}</dt>
            <dd>{{ 'status.uptimeVal' | t:{n: tv.live.value()!.guard_uptime} }}</dd>
            <dt>{{ 'status.a11y' | t }}</dt>
            <dd>{{ tv.live.value()!.a11y === null ? ('status.noData' | t) : ('status.ok' | t) }}</dd>
          </dl>
        }
      </mat-card-content>
    </mat-card>

    <mat-divider />

    <mat-card appearance="outlined" class="section">
      <mat-card-header>
        <mat-card-title>{{ 'status.lockTitle' | t }}</mat-card-title>
      </mat-card-header>
      <mat-card-content>
        <div class="row">
          <mat-form-field appearance="outline" subscriptSizing="dynamic">
            <mat-label>{{ 'status.minutes' | t }}</mat-label>
            <input matInput #lockMin type="number" value="60" min="1" max="10080" />
          </mat-form-field>
          <button
            mat-raised-button
            type="button"
            (click)="lock(lockMin.value)"
            [disabled]="busy() || !tv.isPaired()"
          >
            {{ 'status.lockNow' | t }}
          </button>
          <button
            mat-stroked-button
            type="button"
            (click)="grant()"
            [disabled]="busy() || !tv.isPaired()"
          >
            {{ 'status.grantActive' | t }}
          </button>
          <button
            mat-stroked-button
            type="button"
            (click)="unlock()"
            [disabled]="busy() || !tv.isPaired()"
          >
            {{ 'status.unlock' | t }}
          </button>
        </div>
        @if (busy()) {
          <mat-progress-bar mode="indeterminate" />
        }
        @if (actionError()) {
          <p class="error">{{ 'common.error' | t:{msg: actionError()} }}</p>
        }
      </mat-card-content>
    </mat-card>

    <mat-divider />

    <mat-card appearance="outlined" class="section">
      <mat-card-header>
        <mat-card-title>{{ 'status.rawJson' | t }}</mat-card-title>
      </mat-card-header>
      <mat-card-content>
        <pre>{{ tv.status.value() | json }}</pre>
      </mat-card-content>
    </mat-card>
  `,
  styles: [
    `
      .toolbar,
      .preview-bar,
      .capture-bar {
        display: flex;
        gap: 0.75rem;
        align-items: center;
        flex-wrap: wrap;
        margin-bottom: 0.5rem;
      }
      .row {
        display: flex;
        gap: 0.75rem;
        flex-wrap: wrap;
        align-items: center;
        margin-top: 0.5rem;
      }
      .section {
        margin-block: 0.75rem;
      }
      mat-divider {
        margin-block: 0.5rem;
      }
      mat-chip-set {
        display: inline-flex;
      }
      dl {
        display: grid;
        grid-template-columns: auto 1fr;
        gap: 0.4rem 1.25rem;
        margin: 0;
      }
      dt {
        font-weight: 600;
        color: var(--mat-sys-on-surface-variant);
      }
      dd {
        margin: 0;
      }
      .preview {
        display: flex;
        align-items: center;
        justify-content: center;
        min-height: 12rem;
        margin-top: 0.5rem;
        border-radius: 0.75rem;
        background: var(--mat-sys-surface-container-high);
        overflow: hidden;
      }
      .preview img {
        display: block;
        max-width: 100%;
        height: auto;
      }
      .preview-placeholder {
        display: flex;
        flex-direction: column;
        align-items: center;
        justify-content: center;
        gap: 0.5rem;
        text-align: center;
        color: var(--mat-sys-on-surface-variant);
        padding: 1rem;
      }
      .preview-placeholder p {
        margin: 0;
      }
      .capture-bar {
        margin-top: 0.5rem;
        margin-bottom: 0;
      }
      .dim {
        color: var(--mat-sys-on-surface-variant);
      }
      .warn {
        color: var(--mat-sys-tertiary);
      }
      .error {
        color: var(--mat-sys-error);
      }
    `,
  ],
})
export class StatusPage {
  readonly tv = inject(TvService);
  readonly i18n = inject(I18nService);
  private readonly destroyRef = inject(DestroyRef);

  readonly busy = signal(false);
  readonly actionError = signal<string | null>(null);

  /** objectURL of the current preview (released on replacement and in DestroyRef). */
  readonly previewUrl = signal<string | null>(null);
  /** null = not checked yet; false = the agent returned no image. */
  readonly previewAvailable = signal<boolean | null>(null);
  readonly previewAt = signal<string | null>(null);
  readonly previewBusy = signal(false);
  readonly autoPreview = signal(true);

  private previewGen = 0;

  constructor() {
    void this.refreshPreview();

    const previewTimer = setInterval(() => {
      if (this.autoPreview() && !this.previewBusy()) {
        void this.refreshPreview();
      }
    }, PREVIEW_INTERVAL_MS);

    // /api/live polling — refreshed every 5 s.
    const liveTimer = setInterval(() => this.tv.live.reload(), LIVE_INTERVAL_MS);

    this.destroyRef.onDestroy(() => {
      clearInterval(previewTimer);
      clearInterval(liveTimer);
      this.previewGen++;
      this.tv.revokeScreenshot(this.previewUrl());
      this.previewUrl.set(null);
    });
  }

  async refreshPreview(): Promise<void> {
    if (this.previewBusy()) {
      return;
    }
    const gen = ++this.previewGen;
    this.previewBusy.set(true);
    try {
      const url = await this.tv.fetchScreenshotBlob();
      if (gen !== this.previewGen) {
        // Component destroyed or a newer request — release the unused URL.
        this.tv.revokeScreenshot(url);
        return;
      }
      const old = this.previewUrl();
      this.previewUrl.set(url);
      this.previewAvailable.set(url !== null);
      this.previewAt.set(this.i18n.time(new Date()));
      if (old !== url) {
        this.tv.revokeScreenshot(old);
      }
    } finally {
      this.previewBusy.set(false);
    }
  }

  toggleAuto(event: Event): void {
    this.autoPreview.set((event.target as HTMLInputElement).checked);
  }

  noImageText(): string {
    const suffix = this.previewAvailable() === false ? this.i18n.t('status.noImageSuffix') : '';
    return this.i18n.t('status.noImage', { path: '/api/screenshot', suffix });
  }

  /** Preview status bar text based on captureState from GET /api/live. */
  captureText(): string {
    return this.i18n.map('capture', this.tv.captureState() ?? 'unknown');
  }

  /** Status dot class: ok / wait / no / '' (unknown). */
  captureClass(): string {
    switch (this.tv.captureState()) {
      case 'active':
        return 'ok';
      case 'warming-up':
        return 'wait';
      case 'no-consent':
        return 'no';
      default:
        return '';
    }
  }

  fmtTs(ts: string): string {
    const d = new Date(ts);
    return isNaN(d.getTime()) ? ts : this.i18n.fmtDate(d, { dateStyle: 'medium', timeStyle: 'medium' });
  }

  statusError(): string {
    return this.i18n.httpError(this.tv.status.error());
  }

  liveError(): string {
    return this.i18n.httpError(this.tv.live.error());
  }

  private async run(fn: () => Promise<void>): Promise<void> {
    this.busy.set(true);
    this.actionError.set(null);
    try {
      await fn();
    } catch (err) {
      this.actionError.set(this.i18n.httpError(err));
    } finally {
      this.busy.set(false);
    }
  }

  lock(minutesStr: string): void {
    const minutes = Number(minutesStr) || 60;
    void this.run(() => this.tv.lockNow(minutes));
  }

  unlock(): void {
    void this.run(() => this.tv.unlock());
  }

  grant(): void {
    const pkg = this.tv.status.value()?.foreground?.package;
    if (!pkg) {
      this.actionError.set(this.i18n.t('status.noForeground'));
      return;
    }
    void this.run(() => this.tv.grantMinutes(pkg, 15));
  }
}
