// TV agent API data models.
// JSON keys match tv-agent/rust/src/api.rs (snake_case),
// Dart fields are camelCase. No Flutter dependency.

// ---------------------------------------------------------------------------
// Parsing helpers (tolerant of nulls and wrong types from the API)
// ---------------------------------------------------------------------------

int _asInt(Object? v, [int fallback = 0]) {
  if (v is int) return v;
  if (v is num) return v.toInt();
  return int.tryParse(v?.toString() ?? '') ?? fallback;
}

bool _asBool(Object? v) => v == true;

DateTime? _asDateTime(Object? v) => v is String ? DateTime.tryParse(v) : null;

Map<String, dynamic> _asMap(Object? v) =>
    v is Map ? Map<String, dynamic>.from(v) : <String, dynamic>{};

List<dynamic> _asList(Object? v) => v is List ? v : const <dynamic>[];

// ---------------------------------------------------------------------------
// App mode and schedule
// ---------------------------------------------------------------------------

enum AppMode {
  allow,
  block,
  limit;

  /// Wire value: 'allow' | 'block' | 'limit'.
  String get wire => name;

  static AppMode fromWire(Object? value) => switch (value) {
        'block' => AppMode.block,
        'limit' => AppMode.limit,
        _ => AppMode.allow,
      };
}

/// Screen capture state from /api/live.
enum CaptureState {
  active,
  warmingUp,
  noConsent;

  /// 'active' | 'warming-up' | 'no-consent'; null for a missing/unknown value.
  static CaptureState? fromWire(Object? value) => switch (value) {
        'active' => CaptureState.active,
        'warming-up' => CaptureState.warmingUp,
        'no-consent' => CaptureState.noConsent,
        _ => null,
      };
}

/// Weekday abbreviations; index 0 = Monday (matches TimeRange.days).
// Name per the API spec (upper case, exported constant).
// ignore: constant_identifier_names
const List<String> DAY_NAMES = ['Mo', 'Tu', 'We', 'Th', 'Fr', 'Sa', 'Su'];

class TimeRange {
  const TimeRange({
    required this.startMinutes,
    required this.endMinutes,
    required this.days,
  });

  /// Minutes since midnight, 0..1439.
  final int startMinutes;
  final int endMinutes;

  /// 7 flags: index 0 = Monday … 6 = Sunday.
  final List<bool> days;

  factory TimeRange.fromJson(Map<String, dynamic> json) {
    final raw = _asList(json['days']);
    return TimeRange(
      startMinutes: _asInt(json['start_minutes']),
      endMinutes: _asInt(json['end_minutes']),
      days: List<bool>.generate(7, (i) => i < raw.length && _asBool(raw[i])),
    );
  }

  Map<String, dynamic> toJson() => {
        'start_minutes': startMinutes,
        'end_minutes': endMinutes,
        'days': days,
      };

  TimeRange copyWith({int? startMinutes, int? endMinutes, List<bool>? days}) =>
      TimeRange(
        startMinutes: startMinutes ?? this.startMinutes,
        endMinutes: endMinutes ?? this.endMinutes,
        days: days ?? this.days,
      );
}

class AppPolicy {
  const AppPolicy({
    required this.package,
    this.mode = AppMode.allow,
    this.dailyMinutes = 0,
    this.schedule = const <TimeRange>[],
  });

  final String package;
  final AppMode mode;

  /// Daily time limit (used when mode == limit), in minutes.
  final int dailyMinutes;
  final List<TimeRange> schedule;

  factory AppPolicy.fromJson(Map<String, dynamic> json) => AppPolicy(
        package: json['package']?.toString() ?? '',
        mode: AppMode.fromWire(json['mode']),
        dailyMinutes: _asInt(json['daily_minutes']),
        schedule: _asList(json['schedule'])
            .map((e) => TimeRange.fromJson(_asMap(e)))
            .toList(),
      );

  Map<String, dynamic> toJson() => {
        'package': package,
        'mode': mode.wire,
        'daily_minutes': dailyMinutes,
        'schedule': schedule.map((s) => s.toJson()).toList(),
      };

  AppPolicy copyWith({
    String? package,
    AppMode? mode,
    int? dailyMinutes,
    List<TimeRange>? schedule,
  }) =>
      AppPolicy(
        package: package ?? this.package,
        mode: mode ?? this.mode,
        dailyMinutes: dailyMinutes ?? this.dailyMinutes,
        schedule: schedule ?? this.schedule,
      );
}

// ---------------------------------------------------------------------------
// Status, live, events
// ---------------------------------------------------------------------------

class ForegroundInfo {
  const ForegroundInfo({required this.package, this.since});

  final String package;
  final DateTime? since;

  factory ForegroundInfo.fromJson(Map<String, dynamic> json) => ForegroundInfo(
        package: json['package']?.toString() ?? '',
        since: _asDateTime(json['since']),
      );

  Map<String, dynamic> toJson() => {
        'package': package,
        'since': since?.toIso8601String(),
      };
}

class StatusInfo {
  const StatusInfo({
    required this.locked,
    this.lockUntil,
    this.foreground,
    this.heartbeat,
  });

  final bool locked;

  /// null when the lock is indefinite or there is no lock.
  final DateTime? lockUntil;
  final ForegroundInfo? foreground;
  final DateTime? heartbeat;

  factory StatusInfo.fromJson(Map<String, dynamic> json) {
    final fg = json['foreground'];
    return StatusInfo(
      locked: _asBool(json['locked']),
      lockUntil: _asDateTime(json['lock_until']),
      foreground: fg is Map ? ForegroundInfo.fromJson(_asMap(fg)) : null,
      heartbeat: _asDateTime(json['heartbeat']),
    );
  }

  Map<String, dynamic> toJson() => {
        'locked': locked,
        'lock_until': lockUntil?.toIso8601String(),
        'foreground': foreground?.toJson(),
        'heartbeat': heartbeat?.toIso8601String(),
      };
}

/// GET /api/live response: status plus diagnostic fields.
class LiveInfo {
  const LiveInfo({
    required this.status,
    required this.guardUptime,
    this.a11y,
    this.capture,
  });

  final StatusInfo status;
  final int guardUptime;

  /// Accessibility service state (null when unavailable).
  final Object? a11y;
  final CaptureState? capture;

  factory LiveInfo.fromJson(Map<String, dynamic> json) => LiveInfo(
        status: StatusInfo.fromJson(json),
        guardUptime: _asInt(json['guard_uptime']),
        a11y: json['a11y'],
        capture: CaptureState.fromWire(json['capture']),
      );

  Map<String, dynamic> toJson() => {
        ...status.toJson(),
        'guard_uptime': guardUptime,
        'a11y': a11y,
        'capture': capture?.name,
      };
}

class TvEvent {
  const TvEvent({
    required this.ts,
    required this.package,
    required this.verdict,
    required this.reason,
  });

  final DateTime? ts;
  final String package;
  final String verdict;
  final String reason;

  factory TvEvent.fromJson(Map<String, dynamic> json) => TvEvent(
        ts: _asDateTime(json['ts']),
        package: json['package']?.toString() ?? '',
        verdict: json['verdict']?.toString() ?? '',
        reason: json['reason']?.toString() ?? '',
      );

  Map<String, dynamic> toJson() => {
        'ts': ts?.toIso8601String(),
        'package': package,
        'verdict': verdict,
        'reason': reason,
      };
}

// ---------------------------------------------------------------------------
// Launcher
// ---------------------------------------------------------------------------

/// Raw GET /api/apps item (icon: relative path or null).
class ApiLauncherApp {
  const ApiLauncherApp({
    required this.package,
    required this.label,
    required this.tv,
    this.icon,
  });

  final String package;
  final String label;
  final bool tv;
  final String? icon;

  factory ApiLauncherApp.fromJson(Map<String, dynamic> json) => ApiLauncherApp(
        package: json['package']?.toString() ?? '',
        label: json['label']?.toString() ?? '',
        tv: _asBool(json['tv']),
        icon: json['icon']?.toString(),
      );

  Map<String, dynamic> toJson() => {
        'package': package,
        'label': label,
        'tv': tv,
        'icon': icon,
      };
}

/// An app visible in the launcher. Empty label -> packageToLabel.
class LauncherApp {
  LauncherApp({
    required this.package,
    String? label,
    this.tv = false,
    this.icon,
  }) : label = (label == null || label.isEmpty)
            ? packageToLabel(package)
            : label;

  factory LauncherApp.fromApi(ApiLauncherApp app) => LauncherApp(
        package: app.package,
        label: app.label,
        tv: app.tv,
        icon: app.icon,
      );

  final String package;
  final String label;
  final bool tv;
  final String? icon;

  /// Hue (0..359) for the avatar background.
  int get hue => packageHue(package);

  Map<String, dynamic> toJson() => {
        'package': package,
        'label': label,
        'tv': tv,
        'icon': icon,
      };
}

// ---------------------------------------------------------------------------
// Helper functions
// ---------------------------------------------------------------------------

const Map<String, String> _knownLabels = {
  'ninja': 'Netflix',
  'youtube': 'YouTube',
  'spotify': 'Spotify',
  'twitch': 'Twitch',
  'disneyplus': 'Disney+',
  'primevideo': 'Prime Video',
  'hbomax': 'HBO Max',
  'chrome': 'Chrome',
  'settings': 'Settings',
  'vlc': 'VLC',
  'kodi': 'Kodi',
  'plex': 'Plex',
  'playstore': 'Play Store',
};

/// Package segments that carry no app name (e.g. com.x.y.app).
const Set<String> _genericSegments = {
  'app',
  'android',
  'tv',
  'main',
  'mobile',
  'com',
  'org',
  'net',
};

/// Readable label from a package name: `com.netflix.ninja` -> `Netflix`,
/// `com.google.android.youtube` -> `YouTube`, unknown -> capitalized segment.
String packageToLabel(String pkg) {
  final parts = pkg.split('.').where((p) => p.isNotEmpty).toList();
  if (parts.isEmpty) return pkg;
  var last = parts.last.toLowerCase();
  if (_genericSegments.contains(last) && parts.length > 1) {
    last = parts[parts.length - 2].toLowerCase();
  }
  final known = _knownLabels[last];
  if (known != null) return known;
  if (last.isEmpty) return pkg;
  return '${last[0].toUpperCase()}${last.substring(1)}';
}

/// Stable hue (0..359) from a package name. Same hash function as in web
/// (signed 32-bit djb2, `Math.abs(hash) % 360`).
int packageHue(String pkg) {
  var hash = 5381;
  for (final unit in pkg.codeUnits) {
    hash = ((hash << 5) + hash + unit) & 0xFFFFFFFF;
  }
  final signed = hash >= 0x80000000 ? hash - 0x100000000 : hash;
  return signed.abs() % 360;
}

/// Minutes since midnight -> 'HH:MM'.
String minutesToLabel(int total) {
  final h = total ~/ 60;
  final m = total % 60;
  return '${h.toString().padLeft(2, '0')}:${m.toString().padLeft(2, '0')}';
}

/// 'HH:MM' -> minutes since midnight; null for a bad format or range.
int? labelToMinutes(String label) {
  final m = RegExp(r'^(\d{1,2}):(\d{2})$').firstMatch(label.trim());
  if (m == null) return null;
  final h = int.parse(m.group(1)!);
  final min = int.parse(m.group(2)!);
  if (h > 23 || min > 59) return null;
  return h * 60 + min;
}
