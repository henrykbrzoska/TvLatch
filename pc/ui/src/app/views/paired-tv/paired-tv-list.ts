// scaffolded by striga — safe to edit

import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { PairedTvStore } from './paired-tv.store';
import { Tpipe } from '../../i18n/i18n.service';

@Component({
  selector: 'paired-tv-list',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [Tpipe],
  template: `
    <h2>{{ 'paired_tv.title.plural' | t }}</h2>

    @if (store.pairedTvs.isLoading()) {
      <p>…</p>
    } @else if (store.pairedTvs.error(); as error) {
      <p role="alert">{{ error }}</p>
    } @else {
      <table>
        <thead>
          <tr>
          <th>{{ 'paired_tv.name.label' | t }}</th>
          <th>{{ 'paired_tv.address.label' | t }}</th>
          <th>{{ 'paired_tv.token.label' | t }}</th>
          </tr>
        </thead>
        <tbody>
          @for (row of store.pairedTvs.value(); track row.id) {
            <tr (click)="store.selected.set(row.id)">
          <td>{{ row.name }}</td>
          <td>{{ row.address }}</td>
          <td>{{ row.token }}</td>
            </tr>
          } @empty {
            <tr><td>{{ 'paired_tv.empty' | t }}</td></tr>
          }
        </tbody>
      </table>
    }
  `,
})
export class PairedTvList {
  protected readonly store = inject(PairedTvStore);
}
