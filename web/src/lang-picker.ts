import { Component, inject, signal } from '@angular/core';
import { MatButtonModule } from '@angular/material/button';
import { MatIconModule } from '@angular/material/icon';
import { MatMenuModule } from '@angular/material/menu';
import { I18nService } from './i18n/i18n.service';
import { TPipe } from './i18n/t.pipe';
import { LOCALES } from './i18n/locales';

/** Language picker: current label + dropdown of 12 untranslated labels. */
@Component({
  selector: 'lang-picker',
  imports: [MatButtonModule, MatIconModule, MatMenuModule, TPipe],
  template: `
    <button
      mat-button
      type="button"
      [matMenuTriggerFor]="menu"
      [attr.aria-label]="'common.language' | t"
    >
      <mat-icon>language</mat-icon>
      {{ currentLabel() }}
      <mat-icon>arrow_drop_down</mat-icon>
    </button>
    <mat-menu #menu="matMenu">
      @for (l of locales; track l.code) {
        <button mat-menu-item type="button" (click)="pick(l.code)">
          @if (l.code === i18n.locale()) {
            <mat-icon>check</mat-icon>
          } @else {
            <mat-icon class="spacer-icon"></mat-icon>
          }
          <span>{{ l.label }}</span>
        </button>
      }
    </mat-menu>
  `,
  styles: [
    `
      .spacer-icon {
        visibility: hidden;
      }
    `,
  ],
})
export class LangPicker {
  readonly i18n = inject(I18nService);
  readonly locales = LOCALES;
  readonly busy = signal(false);

  currentLabel(): string {
    return LOCALES.find((l) => l.code === this.i18n.locale())?.label ?? 'English';
  }

  pick(code: string): void {
    if (code === this.i18n.locale() || this.busy()) return;
    this.busy.set(true);
    void this.i18n.setLocale(code).finally(() => this.busy.set(false));
  }
}
