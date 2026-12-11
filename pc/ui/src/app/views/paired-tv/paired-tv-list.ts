// scaffolded by striga — safe to edit

import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { PairedTvStore } from './paired-tv.store';

@Component({
  selector: 'paired-tv-list',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <h2>{{ 'paired_tv.title.plural' }}</h2>

    @if (store.pairedTvs.isLoading()) {
      <p>…</p>
    } @else if (store.pairedTvs.error(); as error) {
      <p role="alert">{{ error }}</p>
    } @else {
      <table>
        <thead>
          <tr>
          <th>{{ 'paired_tv.name.label' }}</th>
          <th>{{ 'paired_tv.address.label' }}</th>
          <th>{{ 'paired_tv.token.label' }}</th>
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
            <tr><td>{{ 'paired_tv.empty' }}</td></tr>
          }
        </tbody>
      </table>
    }
  `,
})
export class PairedTvList {
  protected readonly store = inject(PairedTvStore);
}
