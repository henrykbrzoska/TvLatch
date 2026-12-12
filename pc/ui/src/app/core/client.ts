import { InjectionToken } from '@angular/core';
import { tauriTransport, type Transport } from '@striga/client';
import { AppClient } from './generated/client';
import type { PairedTv } from './generated/paired-tv';

/** The generated client. Stores inject this; they do not talk to Tauri themselves. */
export const APP_CLIENT = new InjectionToken<AppClient>('APP_CLIENT');

const LS_KEY = 'tvlatch.pc.pairedTvs';

/**
 * Browser fallback (ng serve / `striga dev` without the Tauri runtime):
 * PairedTv CRUD in localStorage. Under Tauri (WebView) tauriTransport()
 * is used instead and this fallback is not involved.
 */
function browserTransport(): Transport {
  const read = (): PairedTv[] => {
    try {
      return JSON.parse(localStorage.getItem(LS_KEY) ?? '[]') as PairedTv[];
    } catch {
      return [];
    }
  };
  const write = (list: PairedTv[]): void => {
    localStorage.setItem(LS_KEY, JSON.stringify(list));
  };
  return {
    async invoke<T>(command: string, args: Record<string, unknown>): Promise<T> {
      const list = read();
      switch (command) {
        case 'list_paired_tvs':
          return list as T;
        case 'create_paired_tv': {
          const created = {
            id: crypto.randomUUID(),
            name: args['name'],
            address: args['address'],
            token: args['token'],
          } as unknown as PairedTv;
          write([...list, created]);
          return created as T;
        }
        case 'get_paired_tv':
          return list.find((t) => t.id === args['id']) as T;
        case 'update_paired_tv': {
          const next = list.map((t) =>
            t.id === args['id'] ? { ...t, ...args } : t,
          );
          write(next);
          return next.find((t) => t.id === args['id']) as T;
        }
        case 'delete_paired_tv':
          write(list.filter((t) => t.id !== args['id']));
          return undefined as T;
        default:
          throw new Error(`browserTransport: nieznana komenda ${command}`);
      }
    },
  };
}

export function appClient(): AppClient {
  const inTauri =
    typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
  return new AppClient(inTauri ? tauriTransport() : browserTransport());
}
