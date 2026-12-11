// scaffolded by striga — safe to edit

import { inject, resource, Service, signal } from '@angular/core';
import { APP_CLIENT } from '../../core/client';
import type { PairedTv } from '../../core/generated/paired-tv';
import type { Id } from '../../core/generated/ids';

/**
 * Store for the PairedTv resource.
 *
 * Data through `resource()`, not through manual `isLoading` flags
 * (docs/03-architecture.md §6). Mutations call commands,
 * because every mutation goes through a command — there is no fast
 * path beside it (docs/03-architecture.md §4).
 */
@Service()
export class PairedTvStore {
  private readonly client = inject(APP_CLIENT);

  /** The list; `reload()` after every mutation. */
  readonly pairedTvs = resource({
    // TODO(striga): pass `abortSignal` to the transport once
    // `@striga/client` exposes request cancellation.
    loader: () => this.client.listPairedTvs(),
  });

  /** The selected item — the source for the detail view. */
  readonly selected = signal<Id<'PairedTv'> | null>(null);

  async create(draft: Parameters<typeof this.client.createPairedTv>[0]): Promise<PairedTv> {
    const created = await this.client.createPairedTv(draft);
    this.pairedTvs.reload();
    return created;
  }

  async update(
    patch: Parameters<typeof this.client.updatePairedTv>[0],
  ): Promise<PairedTv> {
    const updated = await this.client.updatePairedTv(patch);
    this.pairedTvs.reload();
    return updated;
  }

  async remove(id: Id<'PairedTv'>): Promise<void> {
    await this.client.deletePairedTv({ id });
    this.pairedTvs.reload();
  }
}
