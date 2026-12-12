import { Pipe, PipeTransform, inject } from '@angular/core';
import { I18nService } from './i18n.service';

/**
 * Translate a dictionary key: `{{ 'nav.status' | t }}` or with params
 * `{{ 'apps.minPerDay' | t:{n: rule.daily_minutes} }}`.
 * Impure so it re-evaluates when the locale signal changes.
 */
@Pipe({ name: 't', standalone: true, pure: false })
export class TPipe implements PipeTransform {
  private readonly i18n = inject(I18nService);
  transform(key: string, params?: Record<string, string | number | null | undefined>): string {
    const clean: Record<string, string | number> = {};
    if (params) {
      for (const [k, v] of Object.entries(params)) {
        if (v !== null && v !== undefined) clean[k] = v;
      }
    }
    return this.i18n.t(key, clean);
  }
}
