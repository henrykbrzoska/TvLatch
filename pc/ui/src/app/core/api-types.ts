/**
 * TV agent API client types.
 * Shape matches tv-agent/rust/src/api.rs and core/src/model.rs.
 * Endpoints are called defensively — if the agent answers 404,
 * the UI shows it.
 */

export type AppMode = 'allow' | 'block' | 'limit';

export interface TimeRange {
  start_minutes: number;
  end_minutes: number;
  /** 7 flags: 0 = Monday … 6 = Sunday. */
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

/** Screen capture state reported by GET /api/live. */
export type CaptureState = 'active' | 'warming-up' | 'no-consent';

export interface LiveInfo extends StatusInfo {
  guard_uptime: number;
  a11y: unknown;
  /**
   * Screen capture state (GET /api/screenshot):
   * 'active' — a frame is available, 'warming-up' — still warming up,
   * 'no-consent' — capture has not been approved.
   * Optional: older agents do not send this field.
   */
  capture?: CaptureState;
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

/** TV launcher tile: package + label + mode from the rules. */
export interface LauncherApp {
  package: string;
  label: string;
  icon: string | null;
  tv: boolean;
}

/** Raw GET /api/apps response (icon: relative path or null). */
export interface ApiLauncherApp {
  package: string;
  label: string;
  tv: boolean;
  icon: string | null;
}

/** com.netflix.ninja -> "Netflix Ninja" (last segments, capitalized). */
export function packageToLabel(pkg: string): string {
  const parts = pkg.split('.').filter(Boolean);
  // Skip generic prefixes (com, org, net, tv, app, android).
  const generic = new Set(['com', 'org', 'net', 'tv', 'app', 'android', 'io']);
  while (parts.length > 1 && generic.has(parts[0].toLowerCase())) {
    parts.shift();
  }
  return parts
    .map((p) =>
      p
        .split(/[_-]+/)
        .map((w) => (w ? w[0].toUpperCase() + w.slice(1) : w))
        .join(' '),
    )
    .join(' ');
}

/** Stable hue (0-359) from a hash of the package name — tile avatar. */
export function packageHue(pkg: string): number {
  let h = 0;
  for (let i = 0; i < pkg.length; i++) {
    h = (h * 31 + pkg.charCodeAt(i)) >>> 0;
  }
  return h % 360;
}

export const DAY_NAMES = ['Mo', 'Tu', 'We', 'Th', 'Fr', 'Sa', 'Su'] as const;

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
