import 'package:intl/intl.dart';

import '../l10n/app_localizations.dart';
import 'api_client.dart';
import 'models.dart';

/// Parent-friendly, translated text for any error raised by the API client.
/// Raw exceptions and English technical messages are never shown.
String apiErrorMessage(AppLocalizations l10n, Object error) {
  if (error is TvApiException) {
    switch (error.kind) {
      case TvApiErrorKind.timeout:
        return l10n.errTimeout;
      case TvApiErrorKind.network:
        return l10n.errNetwork;
      case TvApiErrorKind.badResponse:
        return l10n.errBadResponse;
      case TvApiErrorKind.http:
        break;
    }
    if (error.statusCode == 401) return l10n.errUnauthorized;
    if (error.statusCode > 0) return l10n.errHttpStatus(error.statusCode);
  }
  return l10n.errNetwork;
}

/// Error text for the Pairing screen: 404 (unknown code) and 410 (used or
/// expired code) get their own wording, everything else uses [apiErrorMessage].
String pairErrorText(AppLocalizations l10n, Object error) {
  if (error is TvApiException) {
    if (error.statusCode == 404) return l10n.errInvalidCode;
    if (error.statusCode == 410) return l10n.errCodeUsed;
  }
  return apiErrorMessage(l10n, error);
}

/// Translates a verdict machine value from the agent (`allowed`, `blocked`).
/// Unknown values are returned unchanged.
String verdictLabel(AppLocalizations l10n, String verdict) {
  return switch (verdict) {
    'allowed' => l10n.logVerdictAllowed,
    'blocked' => l10n.logVerdictBlocked,
    _ => verdict,
  };
}

/// Translates a reason machine value from the event log. Unknown values are
/// returned unchanged.
String reasonLabel(AppLocalizations l10n, String reason) {
  return switch (reason) {
    'global-lock' => l10n.logReasonGlobalLock,
    'no-policy' => l10n.logReasonNoPolicy,
    'ok' => l10n.logReasonOk,
    'blocked' => l10n.logReasonBlocked,
    'daily-limit' => l10n.logReasonDailyLimit,
    'outside-schedule' => l10n.logReasonOutsideSchedule,
    'unknown' => l10n.logReasonUnknown,
    _ => reason,
  };
}

/// Translated label for a rule mode.
String modeLabel(AppLocalizations l10n, AppMode mode) {
  return switch (mode) {
    AppMode.allow => l10n.appsAllow,
    AppMode.block => l10n.appsBlock,
    AppMode.limit => l10n.appsLimit,
  };
}

/// Short weekday names, Monday first (matches the schedule day flags).
List<String> localizedDayNames(AppLocalizations l10n) => [
      l10n.dayMon,
      l10n.dayTue,
      l10n.dayWed,
      l10n.dayThu,
      l10n.dayFri,
      l10n.daySat,
      l10n.daySun,
    ];

/// Locale-aware date and time. [value] may be a DateTime, an ISO-8601 string
/// (raw value is returned if it cannot be parsed) or null (-> an em dash).
/// [tag] is the BCP-47 language tag, e.g. `pl` or `pt`.
String formatTimestamp(Object? value, String tag) {
  if (value == null) return '—';
  final dt = switch (value) {
    DateTime d => d,
    String s => DateTime.tryParse(s),
    _ => null,
  };
  if (dt == null) return value.toString();
  return DateFormat.yMd(tag).add_Hms().format(dt.toLocal());
}
