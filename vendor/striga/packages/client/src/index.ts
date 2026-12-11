import { InjectionToken } from '@angular/core';

/**
 * The bridge every generated client calls. `local` tests pass a fake;
 * the solo template passes Tauri IPC (docs/02-decisions.md D2).
 */
export interface Transport {
  invoke<T>(command: string, args: Record<string, unknown>): Promise<T>;
}

/** Same name the Rust template registers (`striga_transport::IPC_COMMAND`). */
export const IPC_COMMAND = 'striga_invoke';

/**
 * Injection token for the generated `AppClient`. The token is untyped here
 * because the class is generated per app; the solo template binds it in
 * `ui/src/app/core/client.ts`.
 */
export const APP_TRANSPORT = new InjectionToken<Transport>('APP_TRANSPORT');

export function tauriTransport(): Transport {
  return {
    invoke<T>(command: string, args: Record<string, unknown>): Promise<T> {
      return import('@tauri-apps/api/core').then(({ invoke }) =>
        invoke<T>(IPC_COMMAND, { command, args }),
      );
    },
  };
}
