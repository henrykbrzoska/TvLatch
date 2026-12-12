import { ChangeDetectionStrategy, Component, DestroyRef, computed, inject, OnInit, signal } from '@angular/core';
import { JsonPipe } from '@angular/common';
import { TvApiService } from '../../core/tv-api.service';
import { I18nService, Tpipe } from '../../i18n/i18n.service';
import type { TranslationKey } from '../../i18n/locales/en';

/**
 * Status / live: heartbeat, foreground app, global lock + actions.
 * Live is polling GET /api/live every 5 s (Cache-Control: no-store),
 * NOT a WebSocket — refreshed by an interval cleared in DestroyRef.
 */
@Component({
  selector: 'status-page',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [JsonPipe, Tpipe],
  template: `
    <h2>{{ 'status.title' | t }}</h2>
    @if (!tv.isPaired()) {
      <p class="warn"><a href="/pair">{{ 'common.pairFirst' | t }}</a></p>
    }
    <p>
      <button type="button" (click)="tv.refreshAll()">{{ 'common.refresh' | t }}</button>
    </p>
    <section class="card">
      <h3>{{ 'status.preview' | t }}</h3>
      <p class="row">
        <button type="button" (click)="refreshShot()" [disabled]="shotBusy() || !tv.isPaired()">
          {{ 'common.refresh' | t }}
        </button>
        <label class="auto">
          <input type="checkbox" [checked]="shotAuto()" (change)="toggleAuto($event)" />
          {{ 'status.auto' | t }}
        </label>
        @if (shotAt()) {
          <span class="hint">{{ shotAt() }}</span>
        }
      </p>
      @if (shotUrl()) {
        <div class="preview">
          <img [src]="shotUrl()!" [alt]="'status.previewAlt' | t" />
        </div>
      } @else {
        <div class="preview preview-empty">
          <p>{{ placeholderText() }}</p>
          @if (tv.status.value()?.foreground?.package) {
            <p class="hint">
              {{ 'status.activeApp' | t }} <code>{{ tv.status.value()!.foreground!.package }}</code>
            </p>
          }
        </div>
      }
      <p class="capture-bar" [attr.data-state]="captureState()">
        <span class="dot" aria-hidden="true"></span>
        {{ captureLabel() }}
        @if (tv.screenshotCapturedAt()) {
          <span class="hint">{{ 'status.frame' | t: { time: i18n.formatDateTime(tv.screenshotCapturedAt()!) } }}</span>
        }
      </p>
    </section>
    @if (tv.status.isLoading()) {
      <p>{{ 'status.loading' | t }}</p>
    } @else if (tv.status.error()) {
      <p class="error">{{ 'status.error' | t: { message: statusError() } }}</p>
    } @else if (tv.status.value()) {
      <dl>
        <dt>{{ 'status.locked' | t }}</dt>
        <dd>{{ tv.status.value()!.locked ? ('common.yes' | t) : ('common.no' | t) }}</dd>
        <dt>{{ 'status.activeAppLabel' | t }}</dt>
        <dd>{{ tv.status.value()!.foreground?.package ?? ('common.none' | t) }}</dd>
        @if (tv.status.value()!.foreground?.since) {
          <dt>{{ 'status.since' | t }}</dt>
          <dd>{{ i18n.formatDateTime(tv.status.value()!.foreground!.since) }}</dd>
        }
        <dt>{{ 'status.lockedUntil' | t }}</dt>
        <dd>{{ tv.status.value()!.lock_until ? i18n.formatDateTime(tv.status.value()!.lock_until!) : ('common.none' | t) }}</dd>
        <dt>{{ 'status.heartbeat' | t }}</dt>
        <dd>{{ i18n.formatDateTime(tv.status.value()!.heartbeat) }}</dd>
      </dl>
    }
    <h3>{{ 'status.liveTitle' | t }}</h3>
    @if (tv.live.isLoading()) {
      <p>{{ 'status.loadingLive' | t }}</p>
    } @else if (tv.live.error()) {
      <p class="error">{{ 'status.liveError' | t: { message: liveError() } }}</p>
      <p><a href="/pair">{{ 'status.checkPairing' | t }}</a></p>
    } @else if (tv.live.value()) {
      <dl>
        <dt>{{ 'status.guardUptime' | t }}</dt>
        <dd>{{ 'common.seconds' | t: { count: tv.live.value()!.guard_uptime } }}</dd>
        <dt>{{ 'status.a11y' | t }}</dt>
        <dd>{{ tv.live.value()!.a11y === null ? ('common.noData' | t) : ('common.ok' | t) }}</dd>
      </dl>
    }
    <h3>{{ (tv.status.value()?.locked ? 'status.lockedTitle' : 'status.lockTitle') | t }}</h3>
    @if (tv.status.value()?.locked) {
      <p>
        {{ 'status.locked' | t }}: {{ 'common.yes' | t }}.
        {{ 'status.lockedUntil' | t }}:
        {{ tv.status.value()!.lock_until ? i18n.formatDateTime(tv.status.value()!.lock_until!) : ('common.none' | t) }}.
        {{ 'status.activeAppLabel' | t }}:
        {{ tv.status.value()!.foreground?.package ?? ('common.none' | t) }}.
      </p>
      <p class="row">
        <button type="button" (click)="checkStatus()" [disabled]="!tv.isPaired()">
          {{ 'status.statusCheck' | t }}
        </button>
        <button type="button" (click)="grant()" [disabled]="busy() || !tv.isPaired()">
          {{ 'status.grant15' | t }}
        </button>
        <button type="button" (click)="unlock()" [disabled]="busy() || !tv.isPaired()">
          {{ 'status.unlock' | t }}
        </button>
      </p>
    } @else {
      <p class="row">
        <label>
          {{ 'status.minutes' | t }}
          <input #lockMin type="number" value="60" min="1" max="10080" />
        </label>
        <button type="button" (click)="lock(lockMin.value)" [disabled]="busy() || !tv.isPaired()">
          {{ 'status.lockNow' | t }}
        </button>
        <button type="button" (click)="grant()" [disabled]="busy() || !tv.isPaired()">
          {{ 'status.grant15' | t }}
        </button>
        <button type="button" (click)="unlock()" [disabled]="busy() || !tv.isPaired()">
          {{ 'status.unlock' | t }}
        </button>
      </p>
    }
    @if (actionError()) {
      <p class="error">{{ 'common.error' | t: { message: actionError()! } }}</p>
    }
    <h3>{{ 'status.rawJson' | t }}</h3>
    <pre>{{ tv.status.value() | json }}</pre>
  `,
})
export class StatusPage implements OnInit {
  readonly tv = inject(TvApiService);
  protected readonly i18n = inject(I18nService);
  readonly busy = signal(false);
  readonly actionError = signal<string | null>(null);

  /** TV preview: screenshot objectURL (null = none). */
  readonly shotUrl = signal<string | null>(null);
  readonly shotAt = signal<string | null>(null);
  readonly shotBusy = signal(false);
  readonly shotAuto = signal(true);

  /** Capture state from GET /api/live (capture field) or null. */
  readonly captureState = computed(() => this.tv.captureState());

  /** Status bar label under the preview frame. */
  readonly captureLabel = computed(() => {
    const state = this.captureState();
    if (state) {
      return this.i18n.t(`api.capture.${state}` as TranslationKey);
    }
    return this.shotUrl()
      ? this.i18n.t('status.captureActive')
      : this.i18n.t('status.captureUnknown');
  });

  /** Placeholder text when there is no frame — the actual reason instead of a generic one. */
  readonly placeholderText = computed(() => {
    if (!this.tv.isPaired()) {
      return this.i18n.t('status.noPreviewPair');
    }
    const reason = this.tv.screenshotReason();
    if (reason) {
      const mapped = this.i18n.t(`api.screenshotReason.${reason}` as TranslationKey);
      const shown = mapped.startsWith('api.screenshotReason.') ? reason : mapped;
      return this.i18n.t('status.noPreviewReason', { reason: shown });
    }
    switch (this.captureState()) {
      case 'warming-up':
        return this.i18n.t('status.noPreviewWarming');
      case 'no-consent':
        return this.i18n.t('status.noPreviewNoConsent');
      case 'active':
        return this.i18n.t('status.noPreviewActive');
      default:
        return this.i18n.t('status.noPreviewUnavailable');
    }
  });

  constructor() {
    const destroy = inject(DestroyRef);
    const liveId = setInterval(() => this.tv.live.reload(), 5000);
    const shotId = setInterval(() => {
      if (this.shotAuto() && this.tv.isPaired()) {
        void this.refreshShot();
      }
    }, 5000);
    destroy.onDestroy(() => {
      clearInterval(liveId);
      clearInterval(shotId);
      this.tv.revokeScreenshot(this.shotUrl());
    });
  }

  ngOnInit(): void {
    this.tv.refreshAll();
    void this.refreshShot();
  }

  async refreshShot(): Promise<void> {
    if (this.shotBusy() || !this.tv.isPaired()) {
      return;
    }
    this.shotBusy.set(true);
    try {
      const url = await this.tv.fetchScreenshotBlob();
      this.tv.revokeScreenshot(this.shotUrl());
      this.shotUrl.set(url);
      this.shotAt.set(url ? this.i18n.formatTime(new Date()) : null);
    } finally {
      this.shotBusy.set(false);
    }
  }

  toggleAuto(ev: Event): void {
    this.shotAuto.set((ev.target as HTMLInputElement).checked);
  }

  statusError(): string {
    const e = this.tv.status.error();
    return e instanceof Error ? e.message : String(e);
  }

  liveError(): string {
    const e = this.tv.live.error();
    return e instanceof Error ? e.message : String(e);
  }

  private async run(fn: () => Promise<void>): Promise<void> {
    this.busy.set(true);
    this.actionError.set(null);
    try {
      await fn();
    } catch (err) {
      this.actionError.set(err instanceof Error ? err.message : String(err));
    } finally {
      this.busy.set(false);
    }
  }

  lock(minutesStr: string): void {
    const minutes = Number(minutesStr) || 60;
    void this.run(() => this.tv.lockNow(minutes));
  }

  checkStatus(): void {
    this.tv.refreshAll();
  }

  unlock(): void {
    void this.run(() => this.tv.unlock());
  }

  grant(): void {
    const pkg = this.tv.status.value()?.foreground?.package;
    if (!pkg) {
      this.actionError.set(this.i18n.t('status.noActiveApp'));
      return;
    }
    void this.run(() => this.tv.grantMinutes(pkg, 15));
  }
}
