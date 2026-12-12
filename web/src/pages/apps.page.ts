import { Component, computed, inject, signal } from '@angular/core';
import { form, required, FormField } from '@angular/forms/signals';
import { MatButton } from '@angular/material/button';
import {
  MatCard,
  MatCardActions,
  MatCardContent,
  MatCardHeader,
  MatCardSubtitle,
  MatCardTitle,
} from '@angular/material/card';
import { MatChip, MatChipSet } from '@angular/material/chips';
import { MatFormField, MatLabel } from '@angular/material/form-field';
import { MatInput } from '@angular/material/input';
import { MatProgressBar } from '@angular/material/progress-bar';
import { MatOption, MatSelect } from '@angular/material/select';
import { AppMode, AppPolicy, LauncherApp, packageHue, packageToLabel } from '../api-types';
import { TvService } from '../tv.service';
import { I18nService } from '../i18n/i18n.service';
import { TPipe } from '../i18n/t.pipe';

/** App grid (TV tiles): block / limit / +15 min / delete. */
@Component({
  selector: 'apps-page',
  imports: [
    FormField,
    MatButton,
    MatCard,
    MatCardHeader,
    MatCardTitle,
    MatCardSubtitle,
    MatCardContent,
    MatCardActions,
    MatChipSet,
    MatChip,
    MatFormField,
    MatLabel,
    MatInput,
    MatSelect,
    MatOption,
    MatProgressBar,
    TPipe,
  ],
  template: `
    <h2>{{ 'apps.title' | t }}</h2>
    @if (!tv.isPaired()) {
      <p class="warn" [innerHTML]="i18n.t('common.pairFirstHtml')"></p>
    }
    <p><button mat-stroked-button type="button" (click)="refresh()">{{ 'apps.refresh' | t }}</button></p>
    @if (tv.rules.isLoading()) {
      <mat-progress-bar mode="indeterminate" />
    } @else if (tv.rules.error()) {
      <p class="error">{{ 'apps.rulesError' | t:{msg: rulesError()} }}</p>
    }

    <div class="tiles">
      @for (app of apps(); track app.package) {
        @let rule = ruleFor(app.package);
        <mat-card
          class="tile"
          tabindex="0"
          [class.active]="isActive(app)"
          [attr.aria-label]="i18n.t('apps.tileAria', {label: app.label, mode: modeLabel(rule?.mode)})"
        >
          <mat-card-header>
            @if (iconFor(app); as icon) {
              <img mat-card-avatar class="avatar-img" [src]="icon" [alt]="app.label" loading="lazy" />
            } @else {
              <div mat-card-avatar class="avatar" [style.background]="avatarBg(app.package)" aria-hidden="true">
                {{ initial(app) }}
              </div>
            }
            <mat-card-title class="name">{{ app.label }}</mat-card-title>
            <mat-card-subtitle class="pkg">{{ app.package }}</mat-card-subtitle>
          </mat-card-header>
          <mat-card-content>
            <mat-chip-set [attr.aria-label]="'apps.mode' | t">
              <mat-chip>{{ modeLabel(rule?.mode) }}</mat-chip>
              @if (rule?.mode === 'limit') {
                <mat-chip>{{ 'apps.minPerDay' | t:{n: rule!.daily_minutes} }}</mat-chip>
              }
              @if (isActive(app)) {
                <mat-chip>{{ 'apps.active' | t }}</mat-chip>
              }
            </mat-chip-set>
          </mat-card-content>
          <mat-card-actions>
            <button mat-button type="button" (click)="setMode(app, 'allow')">{{ 'apps.allow' | t }}</button>
            <button mat-button type="button" (click)="setMode(app, 'block')">{{ 'apps.block' | t }}</button>
            <button
              mat-button
              type="button"
              (click)="grant(app)"
              [disabled]="!rule"
              [title]="'apps.requiresRule' | t"
            >{{ 'apps.grant' | t }}</button>
            <button
              mat-button
              type="button"
              class="danger"
              (click)="remove(app.package)"
              [disabled]="!rule"
            >{{ 'apps.delete' | t }}</button>
          </mat-card-actions>
        </mat-card>
      } @empty {
        <p class="dim">{{ 'apps.noApps' | t }}</p>
      }
    </div>

    @if (error()) {
      <p class="error">{{ 'common.error' | t:{msg: error()} }}</p>
    }

    <mat-card class="add-card">
      <mat-card-header>
        <mat-card-title>{{ 'apps.addRule' | t }}</mat-card-title>
      </mat-card-header>
      <mat-card-content>
        <form class="add-form" (submit)="$event.preventDefault(); add()">
          <mat-form-field>
            <mat-label>{{ 'apps.package' | t }}</mat-label>
            <input matInput type="text" [placeholder]="'apps.packagePh' | t" [formField]="ruleForm.package" />
          </mat-form-field>
          <mat-form-field>
            <mat-label>{{ 'apps.mode' | t }}</mat-label>
            <mat-select [formField]="ruleForm.mode">
              <mat-option value="allow">{{ 'mode.allow' | t }}</mat-option>
              <mat-option value="block">{{ 'mode.block' | t }}</mat-option>
              <mat-option value="limit">{{ 'mode.limit' | t }}</mat-option>
            </mat-select>
          </mat-form-field>
          <mat-form-field>
            <mat-label>{{ 'apps.minutesPerDay' | t }}</mat-label>
            <input matInput type="number" [formField]="ruleForm.minutes" />
          </mat-form-field>
          <button mat-raised-button color="primary" type="submit">{{ 'apps.add' | t }}</button>
        </form>
      </mat-card-content>
    </mat-card>
  `,
  styles: [
    `
      .tiles { display: grid; grid-template-columns: repeat(auto-fill, minmax(17rem, 1fr)); gap: 1rem; }
      .tile.active { outline: 2px solid var(--mat-sys-secondary); }
      .avatar-img { object-fit: cover; }
      .avatar { display: flex; align-items: center; justify-content: center; font-weight: 700; color: #fff; }
      .add-card { margin-top: 1.5rem; }
      .add-form { display: flex; gap: 0.75rem; flex-wrap: wrap; align-items: end; }
      .danger { color: var(--mat-sys-error); }
    `,
  ],
})
export class AppsPage {
  readonly tv = inject(TvService);
  readonly i18n = inject(I18nService);
  readonly error = signal<string | null>(null);

  /** Package -> rule map (quick access to a tile's mode). */
  private readonly rulesByPkg = computed(() => {
    const map = new Map<string, AppPolicy>();
    for (const r of this.tv.rules.value() ?? []) {
      map.set(r.package, r);
    }
    return map;
  });

  /** Launcher apps; when packages is empty, launcherApps still contains the rule packages. */
  readonly apps = computed<LauncherApp[]>(() => this.tv.launcherApps());

  /** Lazily loaded icon objectURLs (package -> URL); no entry = initial avatar. */
  private readonly icons = signal<Record<string, string>>({});
  private readonly iconPending = new Set<string>();

  iconFor(app: LauncherApp): string | null {
    const direct = this.icons()[app.package];
    if (direct) {
      return direct;
    }
    const cached = this.tv.iconBlobCache.get(app.package);
    if (cached) {
      return cached;
    }
    if (app.icon && !this.iconPending.has(app.package)) {
      this.iconPending.add(app.package);
      void this.tv.loadIcon(app.package).then((url) => {
        this.iconPending.delete(app.package);
        if (url) {
          this.icons.update((m) => ({ ...m, [app.package]: url }));
        }
      });
    }
    return null;
  }

  refresh(): void {
    this.tv.rules.reload();
    this.tv.appsSrc.reload();
  }

  readonly ruleForm = form(
    signal({ package: '', mode: 'block', minutes: 0 }),
    (schema) => {
      required(schema.package, { message: 'needPackage' });
    },
  );

  ruleFor(pkg: string): AppPolicy | undefined {
    return this.rulesByPkg().get(pkg);
  }

  isActive(app: LauncherApp): boolean {
    return this.tv.status.value()?.foreground?.package === app.package;
  }

  initial(app: LauncherApp): string {
    const ch = (app.label || packageToLabel(app.package)).trim().charAt(0);
    return ch ? ch.toUpperCase() : '?';
  }

  avatarBg(pkg: string): string {
    return `hsl(${packageHue(pkg)} 55% 38%)`;
  }

  modeLabel(mode: AppMode | undefined): string {
    switch (mode) {
      case 'allow':
        return this.i18n.t('mode.allow');
      case 'block':
        return this.i18n.t('mode.block');
      case 'limit':
        return this.i18n.t('mode.limit');
      default:
        return this.i18n.t('mode.none');
    }
  }

  rulesError(): string {
    return this.i18n.httpError(this.tv.rules.error());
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

  /** Rule upsert: an existing rule keeps its limits/schedule, otherwise a new one. */
  async setMode(app: LauncherApp, mode: 'allow' | 'block'): Promise<void> {
    const existing = this.ruleFor(app.package);
    const rule: AppPolicy = existing
      ? { ...existing, mode }
      : { package: app.package, mode, daily_minutes: 0, schedule: [] };
    await this.guarded(() => this.tv.saveRule(rule));
  }

  async grant(app: LauncherApp): Promise<void> {
    await this.guarded(() => this.tv.grantMinutes(app.package, 15));
  }

  async remove(pkg: string): Promise<void> {
    await this.guarded(() => this.tv.deleteRule(pkg));
  }

  private async guarded(fn: () => Promise<void>): Promise<void> {
    this.error.set(null);
    try {
      await fn();
    } catch (err) {
      this.error.set(this.i18n.httpError(err));
    }
  }
}
