import 'dart:async';
import 'dart:convert';
import 'dart:typed_data';

import 'package:http/http.dart' as http;

import 'models.dart';

/// Category of a [TvApiException], used by the UI to pick translated text.
enum TvApiErrorKind { timeout, network, badResponse, http }

/// Communication error with the TV agent.
/// statusCode == 0 means no connection, a timeout or an invalid response.
class TvApiException implements Exception {
  const TvApiException(
    this.statusCode,
    this.message, {
    this.kind = TvApiErrorKind.http,
    this.detail,
  });

  final int statusCode;

  /// Technical (English) message, for logs only — never shown to parents.
  final String message;

  final TvApiErrorKind kind;

  /// Machine value the agent sent in its JSON error (e.g. `no-consent`), if any.
  final String? detail;

  bool get isUnauthorized => statusCode == 401;

  @override
  String toString() => 'TvApiException($statusCode): $message';
}

typedef PairCodeResult = ({String code, DateTime? expiresAt});
typedef LockResult = ({bool locked, DateTime? lockUntil});

/// HTTP client for the TV agent. Every request has the [timeout] limit.
class TvApiClient {
  TvApiClient(String baseUrl, {this.token, http.Client? httpClient})
      : baseUrl = baseUrl.trim().replaceAll(RegExp(r'/+$'), ''),
        _client = httpClient ?? http.Client();

  /// E.g. http://192.168.1.50:4317 (no trailing slash).
  final String baseUrl;

  /// Bearer token; the Authorization header is sent only when != null.
  final String? token;

  final http.Client _client;

  /// Reason of the last 503 response from /api/screenshot:
  /// 'no-consent' | 'warming-up'. Null when the last response succeeded.
  String? lastScreenshotReason;

  static const Duration timeout = Duration(seconds: 8);

  void close() => _client.close();

  // -------------------------------------------------------------------------
  // Transport
  // -------------------------------------------------------------------------

  Uri _uri(String path, [Map<String, String>? query]) {
    final uri = Uri.parse('$baseUrl$path');
    return query == null ? uri : uri.replace(queryParameters: query);
  }

  Map<String, String> _headers({bool withBody = false}) => {
        'Accept': 'application/json',
        if (token != null) 'Authorization': 'Bearer $token',
        if (withBody) 'Content-Type': 'application/json',
      };

  Future<http.Response> _run(Future<http.Response> Function() request) async {
    try {
      return await request().timeout(timeout);
    } on TimeoutException {
      throw const TvApiException(
        0,
        'The TV agent did not respond (timeout)',
        kind: TvApiErrorKind.timeout,
      );
    } catch (e) {
      throw TvApiException(
        0,
        'Cannot connect to the TV agent: $e',
        kind: TvApiErrorKind.network,
      );
    }
  }

  Future<http.Response> _get(String path, {Map<String, String>? query}) =>
      _run(() => _client.get(_uri(path, query), headers: _headers()));

  Future<http.Response> _post(String path, Object? body) => _run(() =>
      _client.post(
        _uri(path),
        headers: _headers(withBody: body != null),
        body: body == null ? null : jsonEncode(body),
      ));

  Future<http.Response> _put(String path, Object? body) => _run(() =>
      _client.put(
        _uri(path),
        headers: _headers(withBody: true),
        body: jsonEncode(body),
      ));

  Future<http.Response> _delete(String path) =>
      _run(() => _client.delete(_uri(path), headers: _headers()));

  /// Checks the status (2xx) and returns the decoded JSON (null for an empty body).
  Object? _ok(http.Response r) {
    if (r.statusCode < 200 || r.statusCode >= 300) {
      final detail = _errorDetail(r);
      throw TvApiException(
        r.statusCode,
        detail ?? 'HTTP ${r.statusCode}',
        detail: detail,
      );
    }
    if (r.bodyBytes.isEmpty) return null;
    try {
      return jsonDecode(utf8.decode(r.bodyBytes));
    } on FormatException {
      throw TvApiException(
        r.statusCode,
        'Invalid JSON from the TV agent',
        kind: TvApiErrorKind.badResponse,
      );
    }
  }

  Map<String, dynamic>? _tryDecodeMap(http.Response r) {
    try {
      final v = jsonDecode(utf8.decode(r.bodyBytes));
      return v is Map ? Map<String, dynamic>.from(v) : null;
    } on FormatException {
      return null;
    }
  }

  String? _errorDetail(http.Response r) {
    final body = _tryDecodeMap(r);
    final msg = body?['error'] ?? body?['message'] ?? body?['reason'];
    return msg?.toString();
  }

  Map<String, dynamic> _expectMap(Object? v) {
    if (v is Map) return Map<String, dynamic>.from(v);
    throw const TvApiException(
      0,
      'Unexpected response format from the agent',
      kind: TvApiErrorKind.badResponse,
    );
  }

  List<dynamic> _expectList(Object? v) => v is List ? v : const <dynamic>[];

  DateTime? _date(Object? v) => v is String ? DateTime.tryParse(v) : null;

  AppPolicy _policyOr(Object? v, AppPolicy fallback) =>
      v is Map ? AppPolicy.fromJson(Map<String, dynamic>.from(v)) : fallback;

  String _enc(String pkg) => Uri.encodeComponent(pkg);

  static void _checkRange(int value, int min, int max) {
    if (value < min || value > max) {
      throw RangeError.range(value, min, max, 'minutes');
    }
  }

  // -------------------------------------------------------------------------
  // Pairing (public)
  // -------------------------------------------------------------------------

  Future<PairCodeResult> pairCode() async {
    final m = _expectMap(
      _ok(await _post('/api/pair/code', <String, dynamic>{})),
    );
    return (
      code: m['code']?.toString() ?? '',
      expiresAt: _date(m['expires_at']),
    );
  }

  /// Exchanges a pairing code for a token. 404 = unknown, 410 = used/expired.
  Future<String> pair(String code) async {
    final m = _expectMap(_ok(await _post('/api/pair', {'code': code})));
    final token = m['token']?.toString();
    if (token == null || token.isEmpty) {
      throw const TvApiException(
        0,
        'No token in the agent response',
        kind: TvApiErrorKind.badResponse,
      );
    }
    return token;
  }

  // -------------------------------------------------------------------------
  // Status and preview
  // -------------------------------------------------------------------------

  Future<StatusInfo> status() async =>
      StatusInfo.fromJson(_expectMap(_ok(await _get('/api/status'))));

  Future<LiveInfo> live() async =>
      LiveInfo.fromJson(_expectMap(_ok(await _get('/api/live'))));

  /// Screenshot JPEG. Returns null on 503; the reason is in [lastScreenshotReason].
  Future<Uint8List?> screenshotBytes() async {
    final r = await _get('/api/screenshot');
    lastScreenshotReason = null;
    if (r.statusCode == 503) {
      lastScreenshotReason =
          _tryDecodeMap(r)?['reason']?.toString() ?? 'warming-up';
      return null;
    }
    _ok(r);
    return r.bodyBytes;
  }

  // -------------------------------------------------------------------------
  // Apps
  // -------------------------------------------------------------------------

  Future<List<String>> packages() async => _expectList(
        _ok(await _get('/api/packages')),
      ).map((e) => e.toString()).toList();

  Future<List<ApiLauncherApp>> apps() async => _expectList(
        _ok(await _get('/api/apps')),
      ).map((e) => ApiLauncherApp.fromJson(_expectMap(e))).toList();

  /// App icon PNG; null when the agent has no icon (404).
  Future<Uint8List?> appIconBytes(String pkg) async {
    final r = await _get('/api/apps/${_enc(pkg)}/icon');
    if (r.statusCode == 404) return null;
    _ok(r);
    return r.bodyBytes;
  }

  // -------------------------------------------------------------------------
  // Rules
  // -------------------------------------------------------------------------

  Future<List<AppPolicy>> rules() async => _expectList(
        _ok(await _get('/api/rules')),
      ).map((e) => AppPolicy.fromJson(_expectMap(e))).toList();

  /// Adds a rule (POST /api/rules). Returns the stored rule.
  Future<AppPolicy> saveRule(AppPolicy policy) async =>
      _policyOr(_ok(await _post('/api/rules', policy.toJson())), policy);

  /// Updates a rule (PUT /api/rules/:package).
  Future<AppPolicy> updateRule(AppPolicy policy) async => _policyOr(
        _ok(await _put('/api/rules/${_enc(policy.package)}', policy.toJson())),
        policy,
      );

  Future<void> deleteRule(String pkg) async {
    _ok(await _delete('/api/rules/${_enc(pkg)}'));
  }

  /// Grants extra daily time (1..1440 min). Returns the granted minutes.
  Future<int> grant(String pkg, int minutes) async {
    _checkRange(minutes, 1, 1440);
    final m = _expectMap(
      _ok(await _post('/api/rules/${_enc(pkg)}/grant', {'minutes': minutes})),
    );
    final granted = m['granted_minutes'];
    return granted is num ? granted.toInt() : minutes;
  }

  // -------------------------------------------------------------------------
  // Lock and events
  // -------------------------------------------------------------------------

  /// Locks the TV for 1..10080 minutes.
  Future<LockResult> lock(int minutes) async {
    _checkRange(minutes, 1, 10080);
    final m = _expectMap(_ok(await _post('/api/lock', {'minutes': minutes})));
    return (locked: m['locked'] == true, lockUntil: _date(m['lock_until']));
  }

  /// Removes the lock (DELETE /api/lock -> 204).
  Future<void> unlock() async {
    _ok(await _delete('/api/lock'));
  }

  /// Newest events, limit 1..500 (default 50).
  Future<List<TvEvent>> events({int limit = 50}) async {
    final n = limit.clamp(1, 500).toInt();
    final r = _ok(await _get('/api/events', query: {'limit': '$n'}));
    return _expectList(r).map((e) => TvEvent.fromJson(_expectMap(e))).toList();
  }
}
