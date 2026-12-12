import { Service, signal } from '@angular/core';

/** A TV found via mDNS (shape from discovery.rs: DiscoveredTv). */
export interface DiscoveredTv {
  name: string;
  host: string;
  ip: string;
  port: number;
  txt: Record<string, string>;
  address: string;
}

/**
 * TV discovery via mDNS (`_tvlatch._tcp.local.`, Tauri command `discover_tvs`).
 * Outside Tauri (ng serve in a browser) it returns an empty list — manual
 * address entry remains as the fallback.
 */
@Service()
export class TvDiscoveryService {
  readonly found = signal<DiscoveredTv[]>([]);
  readonly searching = signal(false);
  readonly error = signal<string | null>(null);

  async discover(timeoutSecs = 3): Promise<DiscoveredTv[]> {
    this.searching.set(true);
    this.error.set(null);
    try {
      const { invoke } = await import('@tauri-apps/api/core');
      const list = await invoke<DiscoveredTv[]>('discover_tvs_cmd', {
        timeout_secs: timeoutSecs,
      });
      const sorted = [...list].sort((a, b) =>
        a.name.toLowerCase().localeCompare(b.name.toLowerCase()),
      );
      this.found.set(sorted);
      return sorted;
    } catch (err) {
      // Browser without the Tauri runtime, or no multicast: empty list + log.
      console.warn('[discovery]', err);
      this.error.set(err instanceof Error ? err.message : String(err));
      this.found.set([]);
      return [];
    } finally {
      this.searching.set(false);
    }
  }
}
