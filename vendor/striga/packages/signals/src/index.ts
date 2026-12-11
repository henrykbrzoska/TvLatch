import { Signal, WritableSignal, computed, signal } from '@angular/core';

/**
 * `draft` / `savedJson` / `dirty` — the shape from skipjack's store.
 * `commit` records the current draft as saved. `rollback` restores it.
 * Optimistic calls commit before the command returns and rollback if it fails.
 */
export interface DraftStore<T> {
  draft: WritableSignal<T>;
  savedJson: WritableSignal<string>;
  dirty: Signal<boolean>;
  commit(): void;
  rollback(): void;
}

export function draftStore<T>(initial: T): DraftStore<T> {
  const draft = signal(initial);
  const savedJson = signal(JSON.stringify(initial));
  const dirty = computed(() => JSON.stringify(draft()) !== savedJson());
  return {
    draft,
    savedJson,
    dirty,
    commit(): void {
      savedJson.set(JSON.stringify(draft()));
    },
    rollback(): void {
      draft.set(JSON.parse(savedJson()) as T);
    },
  };
}
