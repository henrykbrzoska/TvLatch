import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { I18nService, LOCALES, LOCALE_LABELS, type LocaleCode } from './i18n.service';
import { Tpipe } from './i18n.service';

/** Language picker: current label + dropdown of all 12 (labels never translated). */
@Component({
  selector: 'language-picker',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [Tpipe],
  template: `
    <label class="picker">
      {{ 'language.label' | t }}:
      <select
        [value]="i18n.locale()"
        (change)="i18n.setLocale($any(sel.value))"
        #sel
        [attr.aria-label]="'language.label' | t"
      >
        @for (code of locales; track code) {
          <option [value]="code">{{ labels[code] }}{{ code === i18n.locale() ? ' ✓' : '' }}</option>
        }
      </select>
    </label>
  `,
  styles: [
    `
      .picker { display: inline-flex; gap: 0.4rem; align-items: center; }
    `,
  ],
})
export class LanguagePicker {
  protected readonly i18n = inject(I18nService);
  protected readonly locales = LOCALES;
  protected readonly labels = LOCALE_LABELS;
}
