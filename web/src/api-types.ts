/**
 * Typy klienta API agenta TV.
 * Kształt zgodny z tv-agent/rust/src/api.rs oraz core/src/model.rs.
 * Endpointy spoza api.rs (lock/grant/events/packages) są wołane
 * defensywnie — agent odpowiada 404, a UI to pokazuje.
 */

export type AppMode = 'allow' | 'block' | 'limit';

export interface TimeRange {
  start_minutes: number;
  end_minutes: number;
  /** 7 flag: 0 = poniedziałek … 6 = niedziela. */
  days: boolean[];
}

export interface AppPolicy {
  package: string;
  mode: AppMode;
  daily_minutes: number;
  schedule: TimeRange[];
}

export interface ForegroundInfo {
  package: string;
  since: string;
}

export interface StatusInfo {
  locked: boolean;
  lock_until: string | null;
  foreground: ForegroundInfo | null;
  heartbeat: string;
}

export interface LiveInfo extends StatusInfo {
  guard_uptime: number;
  a11y: unknown;
}

export interface TvEvent {
  ts: string;
  package: string;
  verdict: string;
  reason: string;
}

export interface LockInfo {
  until: string | null;
}

export const DAY_NAMES = ['Pn', 'Wt', 'Śr', 'Cz', 'Pt', 'Sb', 'Nd'] as const;

export function minutesToLabel(total: number): string {
  const h = Math.floor(total / 60);
  const m = total % 60;
  return `${String(h).padStart(2, '0')}:${String(m).padStart(2, '0')}`;
}

export function labelToMinutes(label: string): number | null {
  const m = /^(\d{1,2}):(\d{2})$/.exec(label.trim());
  if (!m) {
    return null;
  }
  const h = Number(m[1]);
  const min = Number(m[2]);
  if (h > 23 || min > 59) {
    return null;
  }
  return h * 60 + min;
}
