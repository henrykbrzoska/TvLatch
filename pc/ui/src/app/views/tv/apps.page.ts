import { ChangeDetectionStrategy, Component, computed, effect, inject, signal } from '@angular/core';
import { form, required, FormField } from '@angular/forms/signals';
import type { AppPolicy, LauncherApp } from '../../core/api-types';
import { packageHue } from '../../core/api-types';
import { TvApiService } from '../../core/tv-api.service';
import { I18nService, Tpipe } from '../../i18n/i18n.service';

/** TV launcher: tile grid (packages + rules) + new rule form. */
@Component({
  selector: 'apps-page',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [FormField, Tpipe],
  template: `
    <h2>{{ 'apps.title' | t }}</h2>
    @if (!tv.isPaired()) {
      <p class="warn"><a href="/pair">{{ 'common.pairFirst' | t }}</a></p>
    }
    <p><button type="button" (click)="refresh()">{{ 'common.refresh' | t }}</button></p>
    @if (tv.rules.isLoading()) {
      <p>{{ 'apps.loading' | t }}</p>
    } @else if (tv.rules.error()) {
      <p class="error">{{ 'apps.rulesError' | t: { message: rulesError() } }}</p>
    } @else {
      <div class="tiles" role="list">
        @for (app of tiles(); track app.package) {
          <article class="tile" role="listitem" tabindex="0" [attr.aria-label]="app.label">
            @if (iconUrl(app.package); as src) {
              <img class="avatar tile-icon" [src]="src" [alt]="app.label" (error)="onIconError(app.package)" />
            } @else {
              <div class="avatar" [style.background]="'hsl(' + hue(app.package) + ' 45% 35%)'">
                {{ app.label.charAt(0).toUpperCase() || '?' }}
              </div>
            }
            <div class="tile-body">
              <strong class="tile-label">{{ app.label }}</strong>
              <code class="tile-pkg">{{ app.package }}</code>
              <p class="tile-meta">
                <span class="badge" [attr.data-mode]="modeOf(app.package)">{{ modeLabel(app.package) }}</span>
                @if (app.tv) {
                  <span class="badge tv">{{ 'apps.tvBadge' | t }}</span>
                }
                @if (isActive(app.package)) {
                  <span class="dot" [title]="'apps.active' | t">{{ 'apps.active' | t }}</span>
                }
              </p>
              <p class="tile-actions">
                <button type="button" (click)="setMode(app.package, 'allow')">{{ 'apps.allow' | t }}</button>
                <button type="button" (click)="setMode(app.package, 'block')">{{ 'apps.block' | t }}</button>
                <button type="button" (click)="grant(app.package)">{{ 'apps.grant15' | t }}</button>
                <button type="button" (click)="remove(app.package)">{{ 'common.delete' | t }}</button>
              </p>
            </div>
          </article>
        } @empty {
          <p>{{ 'apps.empty' | t }}</p>
        }
      </div>
    }
    @if (error()) {
      <p class="error">{{ 'common.error' | t: { message: error()! } }}</p>
    }
    <h3>{{ 'apps.addRule' | t }}</h3>
    <form (submit)="$event.preventDefault(); add()">
      <label>
        {{ 'apps.package' | t }}
        <input type="text" [placeholder]="'apps.packagePlaceholder' | t" [formField]="ruleForm.package" />
      </label>
      <label>
        {{ 'apps.mode' | t }}
        <select [formField]="ruleForm.mode">
          <option value="allow">{{ 'apps.modeAllow' | t }}</option>
          <option value="block">{{ 'apps.modeBlock' | t }}</option>
          <option value="limit">{{ 'apps.modeLimit' | t }}</option>
        </select>
      </label>
      <label>
        {{ 'apps.minutesPerDay' | t }}
        <input type="number" [formField]="ruleForm.minutes" />
      </label>
      <button type="submit">{{ 'apps.add' | t }}</button>
    </form>
  `,
})
export class AppsPage {
  readonly tv = inject(TvApiService);
  private readonly i18n = inject(I18nService);
  readonly error = signal<string | null>(null);

  readonly ruleForm = form(
    signal({ package: '', mode: 'block', minutes: 0 }),
    (schema) => {
      required(schema.package, { message: 'apps.enterPackage' });
    },
  );

  /** Tiles from the service; falls back to the rules alone when packages is empty. */
  readonly tiles = computed<LauncherApp[]>(() => {
    const apps = this.tv.launcherApps();
    if (apps.length > 0) {
      return apps;
    }
    const rules = this.tv.rules.value() ?? [];
    return rules.map((r) => ({
      package: r.package,
      label: r.package.split('.').pop() ?? r.package,
      icon: null,
      tv: false,
    }));
  });

  private readonly rulesByPkg = computed(() => {
    const m = new Map<string, AppPolicy>();
    for (const r of this.tv.rules.value() ?? []) {
      m.set(r.package, r);
    }
    return m;
  });

  /** Packages whose icon failed to load — an initial avatar is shown instead. */
  private readonly iconFailed = signal<ReadonlySet<string>>(new Set());

  constructor() {
    // Loads icons (fetch with Bearer -> objectURL) for apps from GET /api/apps.
    effect(() => {
      for (const app of this.tiles()) {
        if (app.icon && !this.tv.iconBlobCache().has(app.package) && !this.iconFailed().has(app.package)) {
          void this.tv.loadIcon(app.package);
        }
      }
    });
  }

  /** Icon objectURL from the service cache; null -> initial avatar. */
  iconUrl(pkg: string): string | null {
    if (this.iconFailed().has(pkg)) {
      return null;
    }
    return this.tv.iconBlobCache().get(pkg) ?? null;
  }

  onIconError(pkg: string): void {
    this.iconFailed.update((s) => new Set(s).add(pkg));
  }

  refresh(): void {
    this.tv.rules.reload();
    this.tv.appsSrc.reload();
  }

  hue(pkg: string): number {
    return packageHue(pkg);
  }

  modeOf(pkg: string): string {
    return this.rulesByPkg().get(pkg)?.mode ?? '—';
  }

  /** API mode value mapped to translated text; unknown values shown as-is. */
  modeLabel(pkg: string): string {
    const mode = this.modeOf(pkg);
    if (mode === 'allow') return this.i18n.t('apps.modeAllow');
    if (mode === 'block') return this.i18n.t('apps.modeBlock');
    if (mode === 'limit') return this.i18n.t('apps.modeLimit');
    return mode;
  }

  isActive(pkg: string): boolean {
    return this.tv.status.value()?.foreground?.package === pkg;
  }

  rulesError(): string {
    const e = this.tv.rules.error();
    return e instanceof Error ? e.message : String(e);
  }

  async add(): Promise<void> {
    const pkg = this.ruleForm.package().value().trim();
    if (!pkg) {
      return;
    }
    const mode = this.ruleForm.mode().value();
    const rule: AppPolicy = {
      package: pkg,
      mode: mode === 'allow' || mode === 'limit' ? mode : 'block',
      daily_minutes: Number(this.ruleForm.minutes().value()) || 0,
      schedule: [],
    };
    await this.guarded(() => this.tv.saveRule(rule));
  }

  async setMode(pkg: string, mode: 'allow' | 'block'): Promise<void> {
    const existing = this.rulesByPkg().get(pkg);
    const rule: AppPolicy = existing
      ? { ...existing, mode }
      : { package: pkg, mode, daily_minutes: 0, schedule: [] };
    await this.guarded(() =>
      existing ? this.tv.updateRule(rule) : this.tv.saveRule(rule),
    );
  }

  async grant(pkg: string): Promise<void> {
    await this.guarded(() => this.tv.grantMinutes(pkg, 15));
  }

  async remove(pkg: string): Promise<void> {
    await this.guarded(() => this.tv.deleteRule(pkg));
  }

  private async guarded(fn: () => Promise<void>): Promise<void> {
    this.error.set(null);
    try {
      await fn();
    } catch (err) {
      this.error.set(err instanceof Error ? err.message : String(err));
    }
  }
}
