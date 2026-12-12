import 'dart:ui' show PlatformDispatcher;

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:shared_preferences/shared_preferences.dart';

const String kPrefLocale = 'tvlatch.locale';

/// One selectable app language. [label] is always shown in its own language
/// (endonym), so it is never translated.
class AppLanguage {
  const AppLanguage(this.code, this.label);

  /// Language code used for Locale and the ARB file name (app_<code>.arb).
  final String code;
  final String label;
}

/// Languages in picker order. English is the source and the fallback.
const List<AppLanguage> kLanguages = [
  AppLanguage('en', 'English'),
  AppLanguage('pl', 'Polski'),
  AppLanguage('es', 'Español'),
  AppLanguage('de', 'Deutsch'),
  AppLanguage('fr', 'Français'),
  AppLanguage('pt', 'Português'),
  AppLanguage('it', 'Italiano'),
  AppLanguage('uk', 'Українська'),
  AppLanguage('zh', '中文'),
  AppLanguage('ja', '日本語'),
  AppLanguage('ko', '한국어'),
  AppLanguage('hi', 'हिन्दी'),
];

bool isSupportedLanguage(String code) =>
    kLanguages.any((language) => language.code == code);

/// Maps a device locale to one of [kLanguages]; anything else becomes English.
/// Traditional Chinese (Hant, TW/HK/MO) is not in the list, so it maps to English.
String resolveLanguageCode(Locale locale) {
  if (locale.languageCode == 'zh') {
    final traditional = locale.scriptCode == 'Hant' ||
        const {'TW', 'HK', 'MO'}.contains(locale.countryCode);
    return traditional ? 'en' : 'zh';
  }
  return isSupportedLanguage(locale.languageCode) ? locale.languageCode : 'en';
}

String _systemLanguageCode() =>
    resolveLanguageCode(PlatformDispatcher.instance.locale);

/// Current app language. Starts from the system locale at once, then the
/// saved choice (tvlatch.locale) is loaded. On first launch the resolved
/// system language is saved, so later changes of the phone language do not
/// silently switch the app.
final localeProvider = NotifierProvider<LocaleNotifier, Locale>(
  LocaleNotifier.new,
);

class LocaleNotifier extends Notifier<Locale> {
  @override
  Locale build() {
    Future<void>.microtask(_load);
    return Locale(_systemLanguageCode());
  }

  Future<void> _load() async {
    final prefs = await SharedPreferences.getInstance();
    final saved = prefs.getString(kPrefLocale);
    if (saved != null && isSupportedLanguage(saved)) {
      state = Locale(saved);
      return;
    }
    final code = _systemLanguageCode();
    await prefs.setString(kPrefLocale, code);
    state = Locale(code);
  }

  /// Switches the language immediately (no restart) and persists it.
  Future<void> setLanguage(String code) async {
    if (!isSupportedLanguage(code)) return;
    state = Locale(code);
    final prefs = await SharedPreferences.getInstance();
    await prefs.setString(kPrefLocale, code);
  }
}
