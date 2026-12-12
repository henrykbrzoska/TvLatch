// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for English (`en`).
class AppLocalizationsEn extends AppLocalizations {
  AppLocalizationsEn([String locale = 'en']) : super(locale);

  @override
  String get navStatus => 'Status';

  @override
  String get navApps => 'Apps';

  @override
  String get navSchedules => 'Schedules';

  @override
  String get navLog => 'Log';

  @override
  String get navSettings => 'Settings';

  @override
  String get pairingTitle => 'Pairing';

  @override
  String get commonSave => 'Save';

  @override
  String get commonRetry => 'Retry';

  @override
  String get commonRefresh => 'Refresh';

  @override
  String get commonUse => 'Use';

  @override
  String get commonUnpair => 'Unpair';

  @override
  String get commonDelete => 'Delete';

  @override
  String get commonOk => 'OK';

  @override
  String get commonAdd => 'Add';

  @override
  String commonError(Object message) {
    return 'Error: $message';
  }

  @override
  String get commonPairFirst => 'Pair the device first (Settings → Pairing).';

  @override
  String get commonPaired => 'Paired';

  @override
  String get commonNotPaired => 'Not paired';

  @override
  String commonCurrentAddress(Object address) {
    return 'Current TV address: $address';
  }

  @override
  String get commonTvAddress => 'TV address';

  @override
  String get commonTvAddressField => 'TV address (http://…:4317)';

  @override
  String get commonEnterTvAddress => 'Enter the TV address';

  @override
  String get commonAddressSaved => 'TV address saved';

  @override
  String get commonLanguage => 'Language';

  @override
  String get commonSessionExpiredTitle => 'Session expired';

  @override
  String get commonSessionExpiredBody =>
      'Your session has expired — pair again.';

  @override
  String get commonScanQr => 'Scan QR';

  @override
  String get dayMon => 'Mo';

  @override
  String get dayTue => 'Tu';

  @override
  String get dayWed => 'We';

  @override
  String get dayThu => 'Th';

  @override
  String get dayFri => 'Fr';

  @override
  String get daySat => 'Sa';

  @override
  String get daySun => 'Su';

  @override
  String get errNetwork =>
      'Cannot reach the TV. Check the TV address and the Wi-Fi network.';

  @override
  String get errTimeout => 'The TV did not respond in time. Try again.';

  @override
  String get errBadResponse => 'The TV sent an unexpected answer.';

  @override
  String get errUnauthorized => 'Not authorized. Pair the device again.';

  @override
  String errHttpStatus(int code) {
    return 'The TV returned an error (HTTP $code).';
  }

  @override
  String get errInvalidCode =>
      'Invalid code. Check the digits on the TV screen.';

  @override
  String get errCodeUsed =>
      'This code was already used or has expired. A code works only once and for 5 minutes. Press pairing on the TV to get a new code and QR, then try again.';

  @override
  String get errEnterCode => 'Enter the code';

  @override
  String get errScanFailed =>
      'Scan failed. Check the Wi-Fi connection and try again.';

  @override
  String get errInvalidQr =>
      'This QR code is not from TvLatch. Scan the code shown on the TV.';

  @override
  String get errEnterPackage => 'Enter a package';

  @override
  String get errNoActiveApp => 'No active app on the TV.';

  @override
  String get errInvalidRange =>
      'Invalid time range. Use HH:MM and an end time later than the start.';

  @override
  String get pairCodeTitle => 'Pairing code';

  @override
  String get pairCodeHint => 'Enter the 6-digit code shown on the TV screen.';

  @override
  String get pairShowCode => 'Show code (test API)';

  @override
  String get pairGenerating => 'Generating…';

  @override
  String pairCodeFromTv(Object code) {
    return 'Code from TV: $code';
  }

  @override
  String get pairButton => 'Pair';

  @override
  String get pairFindTv => 'Find the TV';

  @override
  String get pairSearchNetwork => 'Search the network';

  @override
  String get pairScanning => 'Scanning…';

  @override
  String pairScanProgress(int percent) {
    return 'Checked $percent %';
  }

  @override
  String pairFoundSubtitle(Object ip, Object version) {
    return '$ip, ver $version';
  }

  @override
  String pairFoundCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count TVs found.',
      one: '1 TV found.',
      zero: 'No TV found on the network.',
    );
    return '$_temp0';
  }

  @override
  String get pairNoToken =>
      'Not paired yet — features that need the TV are turned off.';

  @override
  String get settingsTitle => 'Settings';

  @override
  String get settingsRecentAddresses => 'Recent addresses';

  @override
  String get settingsCurrentChip => 'current';

  @override
  String get settingsConnection => 'Connection';

  @override
  String get settingsTestConnection => 'Test connection';

  @override
  String get settingsTesting => 'Testing…';

  @override
  String get settingsConnected => 'Connected (HTTP 200)';

  @override
  String settingsConnectedWith(Object details) {
    return 'Connected (HTTP 200): $details';
  }

  @override
  String get settingsSession => 'Session';

  @override
  String get settingsAbout => 'About';

  @override
  String get settingsAboutTagline => 'TvLatch — remote for the TV';

  @override
  String settingsAppVersion(Object version) {
    return 'App version: $version';
  }

  @override
  String get statusHeader => 'TV status';

  @override
  String get statusCard => 'Status';

  @override
  String get statusLocked => 'Locked';

  @override
  String get statusActiveApp => 'Active app';

  @override
  String get statusSince => 'Since';

  @override
  String get statusLockedUntil => 'Locked until';

  @override
  String get statusHeartbeat => 'Heartbeat';

  @override
  String get statusYes => 'YES';

  @override
  String get statusNo => 'no';

  @override
  String get statusNoData => 'No status data.';

  @override
  String get statusNoLiveData => 'No live data.';

  @override
  String get statusPreview => 'TV preview';

  @override
  String statusAutoPreview(int seconds) {
    return 'Auto (every $seconds s)';
  }

  @override
  String get statusRefreshPreview => 'Refresh preview';

  @override
  String statusRefreshedAt(Object time) {
    return 'Refreshed: $time';
  }

  @override
  String get statusShotNoConsent =>
      'No consent for the TV preview — approve the preview with the remote.';

  @override
  String get statusShotWarmingUp =>
      'Waiting for the first frame… the TV is warming up.';

  @override
  String get statusShotError => 'No image. Check the connection to the TV.';

  @override
  String get statusShotNone => 'No image.';

  @override
  String get captureActive => 'Preview active';

  @override
  String get captureWarmingUp => 'Waiting for a frame…';

  @override
  String get captureNoConsent =>
      'No consent on the TV — approve the preview with the remote';

  @override
  String get captureUnknown => 'State unknown';

  @override
  String get statusLive => 'Live state';

  @override
  String get statusGuardUptime => 'Guard uptime';

  @override
  String statusGuardUptimeValue(int seconds) {
    return '$seconds s';
  }

  @override
  String get statusAccessibility => 'Accessibility';

  @override
  String get statusNoDataShort => 'no data';

  @override
  String get statusLockSection => 'Lock the whole TV';

  @override
  String get statusLockedTitle => 'TV is locked';

  @override
  String get statusStatusCheck => 'Status check';

  @override
  String get statusMinutes => 'Minutes';

  @override
  String get statusLockNow => 'Lock now';

  @override
  String get statusGrantActive => '+15 min (active app)';

  @override
  String get statusUnlock => 'Unlock';

  @override
  String get appsEmpty => 'No apps. Add a rule with the form below.';

  @override
  String get appsAllow => 'Allow';

  @override
  String get appsBlock => 'Block';

  @override
  String get appsLimit => 'Limit';

  @override
  String get appsNoRule => 'No rule';

  @override
  String get appsPlus15 => '+15 min';

  @override
  String appsMinutesPerDay(int minutes) {
    return '$minutes min/day';
  }

  @override
  String get appsAddRule => 'Add rule';

  @override
  String get appsPackage => 'Package';

  @override
  String get appsPackageHint => 'e.g. com.netflix.ninja';

  @override
  String get appsMode => 'Mode';

  @override
  String get appsMinutesPerDayField => 'Minutes per day';

  @override
  String get schedulesSelect => '— select —';

  @override
  String get schedulesNoRanges =>
      'No ranges — the app has no time restrictions.';

  @override
  String get schedulesFrom => 'From';

  @override
  String get schedulesTo => 'To';

  @override
  String get schedulesDays => 'Days';

  @override
  String get schedulesEveryDay => 'every day';

  @override
  String get schedulesNoDays => 'no days';

  @override
  String get schedulesAddRange => 'Add range';

  @override
  String get schedulesDeleteRange => 'Delete range';

  @override
  String get schedulesSaved => 'Schedule saved';

  @override
  String get logLimit => 'Limit';

  @override
  String logEntryCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count entries',
      one: '1 entry',
      zero: 'No entries',
    );
    return '$_temp0';
  }

  @override
  String logError(Object message) {
    return 'Log error: $message';
  }

  @override
  String get logVerdictAllowed => 'Allowed';

  @override
  String get logVerdictBlocked => 'Blocked';

  @override
  String get logReasonGlobalLock => 'Whole TV is locked';

  @override
  String get logReasonNoPolicy => 'No rule';

  @override
  String get logReasonOk => 'Allowed';

  @override
  String get logReasonBlocked => 'Blocked by rule';

  @override
  String get logReasonDailyLimit => 'Daily time used up';

  @override
  String get logReasonOutsideSchedule => 'Outside allowed hours';

  @override
  String get logReasonUnknown => 'Unknown';
}
