// scaffolded by striga — safe to edit

import { ChangeDetectionStrategy, Component, inject, signal } from '@angular/core';
import { FormField, form, submit } from '@angular/forms/signals';
import { pairedTvSchema } from './generated/paired-tv.form';
import { PairedTvStore } from './paired-tv.store';
import { emptyPairedTv } from '../../core/generated/paired-tv';
import type { PairedTv } from '../../core/generated/paired-tv';
import { I18nService, Tpipe } from '../../i18n/i18n.service';

@Component({
  selector: 'paired-tv-form',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [FormField, Tpipe],
  template: `
    <form (submit)="save($event)">
     <label>
      <span>{{ 'paired_tv.name.label' | t }}</span>
      <input [formField]="form.name" />
      @if (form.name().touched() && form.name().invalid()) {
        <small role="alert">{{ message(form.name().errors()[0]?.message) }}</small>
      }
    </label>

     <label>
      <span>{{ 'paired_tv.address.label' | t }}</span>
      <input [formField]="form.address" />
      @if (form.address().touched() && form.address().invalid()) {
        <small role="alert">{{ message(form.address().errors()[0]?.message) }}</small>
      }
    </label>

     <label>
      <span>{{ 'paired_tv.token.label' | t }}</span>
      <input [formField]="form.token" />
      @if (form.token().touched() && form.token().invalid()) {
        <small role="alert">{{ message(form.token().errors()[0]?.message) }}</small>
      }
    </label>

      <button type="submit" [disabled]="!form().valid()">
        {{ 'paired_tv.action.create' | t }}
      </button>
    </form>
  `,
})
export class PairedTvForm {
  private readonly store = inject(PairedTvStore);
  private readonly i18n = inject(I18nService);

  readonly model = signal<PairedTv>(emptyPairedTv());
  readonly form = form(this.model, pairedTvSchema);

  /** Validation messages from the generated schema are i18n keys — translate them. */
  message(key: string | undefined): string {
    return key ? this.i18n.t(key as never) : '';
  }

  async save(event: Event): Promise<void> {
    event.preventDefault();
    await submit(this.form, async () => {
      // TODO(striga): decide what happens after a save — close the panel,
      // clear the form, or go to the detail view.
      await this.store.create(this.model() as never);
      this.model.set(emptyPairedTv());
    });
  }
}
