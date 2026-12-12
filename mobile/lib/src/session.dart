import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_secure_storage/flutter_secure_storage.dart';
import 'package:shared_preferences/shared_preferences.dart';

import 'api_client.dart';

const String kPrefApiBase = 'tvlatch.apiBase';
const String kPrefHistory = 'tvlatch.history';
const String kSecureToken = 'tvlatch.token';
const int kMaxHistory = 5;

class SessionState {
  const SessionState({
    this.loaded = false,
    this.baseUrl = '',
    this.token,
    this.history = const <String>[],
  });

  /// true once loaded from persistent storage.
  final bool loaded;

  /// Agent base URL, e.g. http://192.168.1.50:4317. Empty = not set.
  final String baseUrl;
  final String? token;

  /// Recently used base URLs, newest first, max [kMaxHistory].
  final List<String> history;

  bool get paired => (token ?? '').isNotEmpty;

  SessionState copyWith({
    bool? loaded,
    String? baseUrl,
    String? token,
    bool clearToken = false,
    List<String>? history,
  }) =>
      SessionState(
        loaded: loaded ?? this.loaded,
        baseUrl: baseUrl ?? this.baseUrl,
        token: clearToken ? null : (token ?? this.token),
        history: history ?? this.history,
      );
}

final secureStorageProvider = Provider<FlutterSecureStorage>(
  (ref) => const FlutterSecureStorage(),
);

final sessionProvider = NotifierProvider<SessionNotifier, SessionState>(
  SessionNotifier.new,
);

/// Set to true by the UI when the agent answers 401 (invalid token).
final unauthorizedProvider = StateProvider<bool>((ref) => false);

/// API client built from the current session.
final apiClientProvider = Provider<TvApiClient>((ref) {
  final session = ref.watch(sessionProvider);
  final client = TvApiClient(session.baseUrl, token: session.token);
  ref.onDispose(client.close);
  return client;
});

class SessionNotifier extends Notifier<SessionState> {
  @override
  SessionState build() {
    Future<void>.microtask(_load);
    return const SessionState();
  }

  FlutterSecureStorage get _secure => ref.read(secureStorageProvider);

  Future<void> _load() async {
    final prefs = await SharedPreferences.getInstance();
    final token = await _secure.read(key: kSecureToken);
    state = state.copyWith(
      loaded: true,
      baseUrl: prefs.getString(kPrefApiBase) ?? '',
      history: prefs.getStringList(kPrefHistory) ?? const <String>[],
      token: token,
    );
  }

  static String _normalize(String url) =>
      url.trim().replaceAll(RegExp(r'/+$'), '');

  static List<String> _pushHistory(List<String> list, String url) =>
      [url, ...list.where((e) => e != url)].take(kMaxHistory).toList();

  /// Sets the base URL and adds it to the history.
  Future<void> setBaseUrl(String url) async {
    final clean = _normalize(url);
    final history = _pushHistory(state.history, clean);
    final prefs = await SharedPreferences.getInstance();
    await prefs.setString(kPrefApiBase, clean);
    await prefs.setStringList(kPrefHistory, history);
    state = state.copyWith(baseUrl: clean, history: history);
  }

  /// Picks a URL from the history (moves it to the front of the list).
  Future<void> useHistory(String url) => setBaseUrl(url);

  /// Stores the token in secure storage. Null/empty = delete.
  Future<void> setToken(String? token) async {
    final value = token?.trim();
    if (value == null || value.isEmpty) {
      await _secure.delete(key: kSecureToken);
      state = state.copyWith(clearToken: true);
    } else {
      await _secure.write(key: kSecureToken, value: value);
      state = state.copyWith(token: value);
    }
  }

  /// Unpairs from the agent: deletes the token and clears the 401 flag.
  Future<void> unpair() async {
    await _secure.delete(key: kSecureToken);
    state = state.copyWith(clearToken: true);
    ref.read(unauthorizedProvider.notifier).state = false;
  }
}
