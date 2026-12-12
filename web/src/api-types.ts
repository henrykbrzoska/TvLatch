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

export interface LiveInfo extends StatusInfo {
  guard_uptime: number;
  a11y: unknown;
  capture?: 'active' | 'warming-up' | 'no-consent';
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

/**
 * An app visible in the TV launcher. From GET /api/apps; when that is
 * empty, built in the UI from packages + rules + foreground.
 */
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

/** Known packages -> readable name (key: last package segment). */
const KNOWN_LABELS: Record<string, string> = {
  ninja: 'Netflix',
  youtube: 'YouTube',
  spotify: 'Spotify',
  twitch: 'Twitch',
  disneyplus: 'Disney+',
  primevideo: 'Prime Video',
  hbomax: 'HBO Max',
  chrome: 'Chrome',
  settings: 'Settings',
  vlc: 'VLC',
  kodi: 'Kodi',
  plex: 'Plex',
  playstore: 'Play Store',
};

/** Package segments that say nothing about the app (e.g. com.x.y.app). */
const GENERIC_SEGMENTS = new Set(['app', 'android', 'tv', 'main', 'mobile', 'com', 'org', 'net']);

/**
 * Readable label from a package name, e.g. `com.netflix.ninja` -> `Netflix`,
 * `com.google.android.youtube` -> `YouTube`, unknown -> capitalized last segment.
 */
export function packageToLabel(pkg: string): string {
  const parts = pkg.split('.').filter((p) => p.length > 0);
  if (parts.length === 0) {
    return pkg;
  }
  let last = parts[parts.length - 1].toLowerCase();
  if (GENERIC_SEGMENTS.has(last) && parts.length > 1) {
    last = parts[parts.length - 2].toLowerCase();
  }
  const known = KNOWN_LABELS[last];
  if (known) {
    return known;
  }
  return last.charAt(0).toUpperCase() + last.slice(1);
}

/** Stable hue (0..359) from a package name — for the avatar background. */
export function packageHue(pkg: string): number {
  let hash = 5381;
  for (let i = 0; i < pkg.length; i++) {
    hash = ((hash << 5) + hash + pkg.charCodeAt(i)) | 0;
  }
  return Math.abs(hash) % 360;
}
