import { Component, ElementRef, inject, signal, viewChild } from '@angular/core';
import { form, required, FormField } from '@angular/forms/signals';
import { MatButtonModule } from '@angular/material/button';
import { MatCardModule } from '@angular/material/card';
import { MatChipsModule } from '@angular/material/chips';
import { MatExpansionModule } from '@angular/material/expansion';
import { MatFormFieldModule } from '@angular/material/form-field';
import { MatIconModule } from '@angular/material/icon';
import { MatInputModule } from '@angular/material/input';
import { MatListModule } from '@angular/material/list';
import { MatProgressBarModule } from '@angular/material/progress-bar';
import { TvService } from '../tv.service';
import { I18nService } from '../i18n/i18n.service';
import { TPipe } from '../i18n/t.pipe';

/** QR payload from the TV screen: {"v":1,"url":"http://<IP_TV>:4317","code":"123456"} */
interface QrPayload {
  v: number;
  url: string;
  code: string;
}

interface FoundTv {
  ip: string;
  url: string;
  ver?: string;
}

const SCAN_TIMEOUT_MS = 800;
const SCAN_BATCH = 32;
const EXTRA_SUBNETS = ['192.168.0', '192.168.1', '192.168.2', '10.0.0'];

/** Pairing: code from the TV screen → token in localStorage, plus finding the TV (QR / network scan). */
@Component({
  selector: 'pair-page',
  imports: [
    FormField,
    MatExpansionModule,
    MatCardModule,
    MatButtonModule,
    MatIconModule,
    MatFormFieldModule,
    MatInputModule,
    MatProgressBarModule,
    MatListModule,
    MatChipsModule,
    TPipe,
  ],
  template: `
    <h2>{{ 'pair.title' | t }}</h2>

    <mat-card appearance="outlined" class="section">
      <mat-card-header>
        <mat-card-title>{{ 'pair.codeTitle' | t }}</mat-card-title>
        <mat-card-subtitle>
          {{ 'pair.codeSub' | t }}
        </mat-card-subtitle>
      </mat-card-header>
      <mat-card-content>
        <p>
          {{ 'pair.currentAddress' | t }} <code>{{ tv.apiBase() }}</code>
        </p>

        <div class="row">
          <button
            mat-stroked-button
            type="button"
            (click)="generate()"
            [disabled]="busy()"
          >
            <mat-icon>key</mat-icon>
            {{ busy() ? ('pair.generating' | t) : ('pair.showCode' | t) }}
          </button>
          @if (generated()) {
            <span class="code">{{ 'pair.codeFromTv' | t }} <strong>{{ generated() }}</strong></span>
          }
        </div>

        <form class="pair-form" (submit)="$event.preventDefault(); submit()">
          <mat-form-field appearance="outline" subscriptSizing="dynamic">
            <mat-label>{{ 'pair.codeLabel' | t }}</mat-label>
            <input matInput type="text" inputmode="numeric" [formField]="pairForm.code" />
          </mat-form-field>
          <button mat-raised-button color="primary" type="submit" [disabled]="busy()">
            <mat-icon>link</mat-icon>
            {{ 'pair.pairBtn' | t }}
          </button>
        </form>
      </mat-card-content>
    </mat-card>

    <mat-card appearance="outlined" class="section">
      <mat-card-header>
        <mat-card-title>{{ 'pair.findTitle' | t }}</mat-card-title>
      </mat-card-header>
      <mat-card-content>
        <mat-accordion multi>
          <mat-expansion-panel [expanded]="true">
            <mat-expansion-panel-header>
              <mat-panel-title>{{ 'pair.scanQr' | t }}</mat-panel-title>
            </mat-expansion-panel-header>

            <div class="row">
              <button
                mat-raised-button
                color="primary"
                type="button"
                (click)="startCameraScan()"
                [disabled]="camActive()"
              >
                <mat-icon>qr_code_scanner</mat-icon>
                {{ camActive() ? ('pair.scanning' | t) : ('pair.scanBtn' | t) }}
              </button>
              @if (camActive()) {
                <button mat-stroked-button type="button" (click)="stopCameraScan()">
                  <mat-icon>stop</mat-icon>
                  {{ 'pair.stop' | t }}
                </button>
              }
              @if (hasDetector()) {
                <span class="hint">{{ 'pair.hasDetector' | t }}</span>
              } @else {
                <span class="hint">{{ 'pair.noDetector' | t }}</span>
              }
            </div>

            @if (camActive()) {
              <video #camVideo autoplay playsinline muted class="cam"></video>
            }

            <div class="field-block">
              <label>
                {{ 'pair.loadPhoto' | t }}
                <input type="file" accept="image/*" (change)="onQrFile($event)" />
              </label>
            </div>

            <div class="field-block">
              <mat-form-field appearance="outline" class="wide">
                <mat-label>{{ 'pair.pasteJson' | t }}</mat-label>
                <textarea
                  matInput
                  #qrBox
                  rows="2"
                  placeholder='{"v":1,"url":"http://192.168.1.50:4317","code":"123456"}'
                ></textarea>
              </mat-form-field>
              <button mat-stroked-button type="button" (click)="applyQrJson(qrBox.value)">
                <mat-icon>link</mat-icon>
                {{ 'pair.useJson' | t }}
              </button>
            </div>
          </mat-expansion-panel>

          <mat-expansion-panel>
            <mat-expansion-panel-header>
              <mat-panel-title>{{ 'pair.searchNet' | t }}</mat-panel-title>
            </mat-expansion-panel-header>

            @if (mixedContentBlocked()) {
              <p class="error">
                {{ 'pair.mixedContent' | t }}
              </p>
            }

            <div class="row">
              <button
                mat-raised-button
                color="primary"
                type="button"
                (click)="scanSubnet()"
                [disabled]="scanning()"
              >
                <mat-icon>search</mat-icon>
                {{ scanning() ? ('pair.scanning' | t) : ('pair.searchBtn' | t) }}
              </button>
            </div>

            @if (scanning()) {
              <div class="progress">
                <span>{{ 'pair.checked' | t:{done: scanned(), total: total()} }}</span>
                <mat-progress-bar
                  mode="determinate"
                  [value]="scanPercent()"
                ></mat-progress-bar>
              </div>
            }

            @if (scanError()) {
              <p class="error">{{ 'common.error' | t:{msg: scanError()} }}</p>
            }

            @if (found().length > 0) {
              <mat-list>
                @for (f of found(); track f.url) {
                  <mat-list-item>
                    <span matListItemTitle>{{ f.url }}</span>
                    <span matListItemLine class="hint">
                      {{ f.ip }}@if (f.ver) {, ver {{ f.ver }}}
                    </span>
                    <button
                      mat-stroked-button
                      matListItemMeta
                      type="button"
                      (click)="useFound(f)"
                    >
                      <mat-icon>link</mat-icon>
                      {{ 'pair.use' | t }}
                    </button>
                  </mat-list-item>
                }
              </mat-list>
            } @else if (scanDone()) {
              <p class="hint">{{ 'pair.noTv' | t }}</p>
            }
          </mat-expansion-panel>
        </mat-accordion>
      </mat-card-content>
    </mat-card>

    @if (error()) {
      <p class="error">{{ 'common.error' | t:{msg: error()} }}</p>
    }

    <mat-card appearance="outlined" class="section">
      <mat-card-content>
        <div class="row">
          @if (tv.isPaired()) {
            <mat-chip-set [attr.aria-label]="i18n.t('pair.statusAria')">
              <mat-chip>
                <mat-icon matChipAvatar>check_circle</mat-icon>
                {{ 'pair.paired' | t }}
              </mat-chip>
            </mat-chip-set>
            <span class="hint">{{ 'pair.tokenStored' | t }}</span>
            <button mat-stroked-button type="button" (click)="tv.unpair()">
              <mat-icon>link_off</mat-icon>
              {{ 'common.unpair' | t }}
            </button>
          } @else {
            <mat-chip-set [attr.aria-label]="i18n.t('pair.statusAria')">
              <mat-chip>
                <mat-icon matChipAvatar>link_off</mat-icon>
                {{ 'pair.notPaired' | t }}
              </mat-chip>
            </mat-chip-set>
            <span class="hint">{{ 'pair.noToken' | t }}</span>
          }
        </div>
      </mat-card-content>
    </mat-card>
  `,
  styles: [
    `
      :host { display: block; }
      .section { margin-top: 1rem; }
      .row { display: flex; flex-wrap: wrap; gap: 0.75rem; align-items: center; margin: 0.5rem 0; }
      .pair-form { display: flex; gap: 0.75rem; align-items: center; margin-top: 1rem; flex-wrap: wrap; }
      .pair-form mat-form-field { min-width: 14rem; }
      .field-block { display: flex; flex-wrap: wrap; gap: 0.75rem; align-items: center; margin: 0.75rem 0; }
      .field-block label { display: flex; flex-direction: column; gap: 0.25rem; }
      .wide { width: 100%; max-width: 32rem; }
      .code { margin-left: 0.25rem; }
      .error { color: var(--mat-sys-error); }
      .hint { color: var(--mat-sys-on-surface-variant); font-size: 0.85rem; }
      .cam { width: 100%; max-width: 24rem; border: 1px solid var(--mat-sys-outline-variant); border-radius: 0.4rem; margin: 0.5rem 0; }
      .progress { display: flex; flex-direction: column; gap: 0.25rem; max-width: 24rem; margin: 0.5rem 0; }
      textarea { font-family: monospace; }
      mat-icon { vertical-align: middle; }
    `,
  ],
})
export class PairPage {
  readonly tv = inject(TvService);
  readonly i18n = inject(I18nService);
  readonly busy = signal(false);
  readonly error = signal<string | null>(null);
  readonly generated = signal<string | null>(null);

  readonly pairForm = form(signal({ code: '' }), (schema) => {
    required(schema.code, { message: 'Enter the code' });
  });

  // --- QR ---
  readonly camActive = signal(false);
  readonly hasDetector = signal(
    typeof window !== 'undefined' && 'BarcodeDetector' in window,
  );
  private readonly camVideo =
    viewChild<ElementRef<HTMLVideoElement>>('camVideo');
  private camStream: MediaStream | null = null;
  private camRaf = 0;
  private camStopTimer = 0;

  // --- subnet scan ---
  readonly scanning = signal(false);
  readonly scanned = signal(0);
  readonly total = signal(0);
  readonly scanPercent = () => (this.total() > 0 ? (this.scanned() / this.total()) * 100 : 0);
  readonly found = signal<FoundTv[]>([]);
  readonly scanDone = signal(false);
  readonly scanError = signal<string | null>(null);
  readonly mixedContentBlocked = signal(
    typeof location !== 'undefined' && location.protocol === 'https:',
  );

  async generate(): Promise<void> {
    this.busy.set(true);
    this.error.set(null);
    try {
      const res = await this.tv.pairCode();
      this.generated.set(res.code);
      this.pairForm.code().value.set(res.code);
    } catch (err) {
      this.error.set(this.i18n.httpError(err));
    } finally {
      this.busy.set(false);
    }
  }

  async submit(): Promise<void> {
    this.busy.set(true);
    this.error.set(null);
    try {
      await this.tv.pair(this.pairForm.code().value());
    } catch (err) {
      this.error.set(this.i18n.httpError(err));
    } finally {
      this.busy.set(false);
    }
  }

  // ---------- QR ----------

  private parseQr(text: string): QrPayload {
    const obj = JSON.parse(text) as Partial<QrPayload>;
    if (obj.v !== 1 || typeof obj.url !== 'string' || typeof obj.code !== 'string') {
      throw new Error(this.i18n.t('pair.qrFormat'));
    }
    if (!/^https?:\/\/.+/.test(obj.url)) {
      throw new Error(this.i18n.t('pair.qrUrl'));
    }
    return { v: 1, url: obj.url.replace(/\/+$/, ''), code: obj.code };
  }

  /** Sets apiBase + the code from the QR and pairs right away (one click after the scan). */
  async applyQrJson(text: string): Promise<void> {
    this.error.set(null);
    try {
      const qr = this.parseQr(text.trim());
      this.tv.setApiBase(qr.url);
      this.pairForm.code().value.set(qr.code);
      this.busy.set(true);
      try {
        await this.tv.pair(qr.code);
      } finally {
        this.busy.set(false);
      }
    } catch (err) {
      this.error.set(this.i18n.httpError(err));
    }
  }

  async onQrFile(ev: Event): Promise<void> {
    const input = ev.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) {
      return;
    }
    this.error.set(null);
    try {
      if (this.hasDetector()) {
        const bmp = await createImageBitmap(file);
        const Detector = (window as unknown as { BarcodeDetector: new (o: object) => { detect(i: ImageBitmap): Promise<{ rawValue: string }[]> } }).BarcodeDetector;
        const det = new Detector({ formats: ['qr_code'] });
        const found = await det.detect(bmp);
        bmp.close();
        if (!found.length) {
          throw new Error(this.i18n.t('pair.noQrInPhoto'));
        }
        await this.applyQrJson(found[0].rawValue);
      } else {
        // No BarcodeDetector: the photo cannot be read — try it as text (JSON).
        await this.applyQrJson(await file.text());
      }
    } catch (err) {
      this.error.set(this.i18n.httpError(err));
    } finally {
      input.value = '';
    }
  }

  async startCameraScan(): Promise<void> {
    this.error.set(null);
    if (!this.hasDetector()) {
      this.error.set(this.i18n.t('pair.noCamera'));
      return;
    }
    try {
      this.camStream = await navigator.mediaDevices.getUserMedia({
        video: { facingMode: 'environment' },
      });
      this.camActive.set(true);
      // Wait for <video> after the signal change.
      await new Promise((r) => setTimeout(r, 0));
      const video = this.camVideo()?.nativeElement;
      if (!video) {
        throw new Error(this.i18n.t('pair.noCamPreview'));
      }
      video.srcObject = this.camStream;
      await video.play();
      const Detector = (window as unknown as { BarcodeDetector: new (o: object) => { detect(i: HTMLVideoElement): Promise<{ rawValue: string }[]> } }).BarcodeDetector;
      const det = new Detector({ formats: ['qr_code'] });
      const loop = async (): Promise<void> => {
        if (!this.camActive()) {
          return;
        }
        try {
          const found = await det.detect(video);
          if (found.length) {
            const text = found[0].rawValue;
            this.stopCameraScan();
            await this.applyQrJson(text);
            return;
          }
        } catch {
          /* unreadable frame — keep trying */
        }
        this.camRaf = requestAnimationFrame(() => void loop());
      };
      void loop();
      // Auto-stop after 60 s.
      this.camStopTimer = window.setTimeout(() => {
        if (this.camActive()) {
          this.stopCameraScan();
          this.error.set(this.i18n.t('pair.scanStopped'));
        }
      }, 60_000);
    } catch (err) {
      this.stopCameraScan();
      this.error.set(this.i18n.httpError(err));
    }
  }

  stopCameraScan(): void {
    this.camActive.set(false);
    cancelAnimationFrame(this.camRaf);
    window.clearTimeout(this.camStopTimer);
    this.camStream?.getTracks().forEach((t) => t.stop());
    this.camStream = null;
  }

  // ---------- subnet scan ----------

  /** Prefix from the current apiBase (e.g. 192.168.1.x) + common subnets. */
  private prefixes(): string[] {
    const out: string[] = [];
    const m = /https?:\/\/(\d{1,3}\.\d{1,3}\.\d{1,3})\.\d{1,3}/.exec(this.tv.apiBase());
    if (m) {
      out.push(m[1]);
    }
    for (const p of EXTRA_SUBNETS) {
      if (!out.includes(p)) {
        out.push(p);
      }
    }
    return out;
  }

  private async probe(ip: string): Promise<FoundTv | null> {
    const url = `http://${ip}:4317`;
    const ctrl = new AbortController();
    const timer = setTimeout(() => ctrl.abort(), SCAN_TIMEOUT_MS);
    try {
      const res = await fetch(`${url}/health`, { signal: ctrl.signal });
      if (!res.ok) {
        return null;
      }
      const body = (await res.json()) as { service?: string; ver?: string };
      return body.service === 'tvlatch' ? { ip, url, ver: body.ver } : null;
    } catch {
      return null;
    } finally {
      clearTimeout(timer);
    }
  }

  async scanSubnet(): Promise<void> {
    if (this.scanning()) {
      return;
    }
    this.scanError.set(null);
    this.found.set([]);
    this.scanDone.set(false);
    if (this.mixedContentBlocked()) {
      this.scanError.set(this.i18n.t('pair.httpsScan'));
      return;
    }
    this.scanning.set(true);
    try {
      const ips: string[] = [];
      for (const p of this.prefixes()) {
        for (let i = 1; i <= 254; i++) {
          ips.push(`${p}.${i}`);
        }
      }
      this.total.set(ips.length);
      this.scanned.set(0);
      const hits: FoundTv[] = [];
      for (let i = 0; i < ips.length; i += SCAN_BATCH) {
        const batch = ips.slice(i, i + SCAN_BATCH);
        const results = await Promise.all(batch.map((ip) => this.probe(ip)));
        for (const r of results) {
          if (r) {
            hits.push(r);
          }
        }
        this.found.set([...hits]);
        this.scanned.set(Math.min(i + SCAN_BATCH, ips.length));
      }
      this.scanDone.set(true);
    } finally {
      this.scanning.set(false);
    }
  }

  useFound(f: FoundTv): void {
    this.tv.setApiBase(f.url);
    this.error.set(null);
  }
}
