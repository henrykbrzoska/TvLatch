// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for German (`de`).
class AppLocalizationsDe extends AppLocalizations {
  AppLocalizationsDe([String locale = 'de']) : super(locale);

  @override
  String get navStatus => 'Status';

  @override
  String get navApps => 'Apps';

  @override
  String get navSchedules => 'Zeitpläne';

  @override
  String get navLog => 'Protokoll';

  @override
  String get navSettings => 'Einstellungen';

  @override
  String get pairingTitle => 'Kopplung';

  @override
  String get commonSave => 'Speichern';

  @override
  String get commonRetry => 'Erneut versuchen';

  @override
  String get commonRefresh => 'Aktualisieren';

  @override
  String get commonUse => 'Verwenden';

  @override
  String get commonUnpair => 'Entkoppeln';

  @override
  String get commonDelete => 'Löschen';

  @override
  String get commonOk => 'OK';

  @override
  String get commonAdd => 'Hinzufügen';

  @override
  String commonError(Object message) {
    return 'Fehler: $message';
  }

  @override
  String get commonPairFirst =>
      'Koppeln Sie zuerst das Gerät (Einstellungen → Kopplung).';

  @override
  String get commonPaired => 'Gekoppelt';

  @override
  String get commonNotPaired => 'Nicht gekoppelt';

  @override
  String commonCurrentAddress(Object address) {
    return 'Aktuelle TV-Adresse: $address';
  }

  @override
  String get commonTvAddress => 'TV-Adresse';

  @override
  String get commonTvAddressField => 'TV-Adresse (http://…:4317)';

  @override
  String get commonEnterTvAddress => 'TV-Adresse eingeben';

  @override
  String get commonAddressSaved => 'TV-Adresse gespeichert';

  @override
  String get commonLanguage => 'Sprache';

  @override
  String get commonSessionExpiredTitle => 'Sitzung abgelaufen';

  @override
  String get commonSessionExpiredBody =>
      'Ihre Sitzung ist abgelaufen. Bitte koppeln Sie das Gerät erneut.';

  @override
  String get commonScanQr => 'QR scannen';

  @override
  String get dayMon => 'Mo';

  @override
  String get dayTue => 'Di';

  @override
  String get dayWed => 'Mi';

  @override
  String get dayThu => 'Do';

  @override
  String get dayFri => 'Fr';

  @override
  String get daySat => 'Sa';

  @override
  String get daySun => 'So';

  @override
  String get errNetwork =>
      'Der TV ist nicht erreichbar. Prüfen Sie die TV-Adresse und das WLAN.';

  @override
  String get errTimeout =>
      'Der TV hat nicht rechtzeitig geantwortet. Versuchen Sie es erneut.';

  @override
  String get errBadResponse => 'Der TV hat eine unerwartete Antwort gesendet.';

  @override
  String get errUnauthorized =>
      'Nicht autorisiert. Koppeln Sie das Gerät erneut.';

  @override
  String errHttpStatus(int code) {
    return 'Der TV meldet einen Fehler (HTTP $code).';
  }

  @override
  String get errInvalidCode =>
      'Ungültiger Code. Prüfen Sie die Ziffern auf dem TV-Bildschirm.';

  @override
  String get errCodeUsed =>
      'Dieser Code wurde bereits verwendet oder ist abgelaufen. Ein Code funktioniert nur einmal und 5 Minuten lang. Drücken Sie am TV auf Kopplung, um einen neuen Code und QR-Code anzuzeigen, und versuchen Sie es dann erneut.';

  @override
  String get errEnterCode => 'Code eingeben';

  @override
  String get errScanFailed =>
      'Scannen fehlgeschlagen. Prüfen Sie die WLAN-Verbindung und versuchen Sie es erneut.';

  @override
  String get errInvalidQr =>
      'Dieser QR-Code stammt nicht von TvLatch. Scannen Sie den Code auf dem TV.';

  @override
  String get errEnterPackage => 'Paketnamen eingeben';

  @override
  String get errNoActiveApp => 'Auf dem TV läuft keine aktive App.';

  @override
  String get errInvalidRange =>
      'Ungültiger Zeitraum. Verwenden Sie HH:MM, und die Endzeit muss nach der Startzeit liegen.';

  @override
  String get pairCodeTitle => 'Kopplungscode';

  @override
  String get pairCodeHint =>
      'Geben Sie den 6-stelligen Code vom TV-Bildschirm ein.';

  @override
  String get pairShowCode => 'Code anzeigen (Test-API)';

  @override
  String get pairGenerating => 'Wird erstellt…';

  @override
  String pairCodeFromTv(Object code) {
    return 'Code vom TV: $code';
  }

  @override
  String get pairButton => 'Koppeln';

  @override
  String get pairFindTv => 'TV finden';

  @override
  String get pairSearchNetwork => 'Netzwerk durchsuchen';

  @override
  String get pairScanning => 'Suche läuft…';

  @override
  String pairScanProgress(int percent) {
    return 'Geprüft: $percent %';
  }

  @override
  String pairFoundSubtitle(Object ip, Object version) {
    return '$ip, Version $version';
  }

  @override
  String pairFoundCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count TVs gefunden.',
      one: '1 TV gefunden.',
      zero: 'Kein TV im Netzwerk gefunden.',
    );
    return '$_temp0';
  }

  @override
  String get pairNoToken =>
      'Noch nicht gekoppelt – Funktionen, die den TV brauchen, sind deaktiviert.';

  @override
  String get settingsTitle => 'Einstellungen';

  @override
  String get settingsRecentAddresses => 'Letzte Adressen';

  @override
  String get settingsCurrentChip => 'aktuell';

  @override
  String get settingsConnection => 'Verbindung';

  @override
  String get settingsTestConnection => 'Verbindung testen';

  @override
  String get settingsTesting => 'Test läuft…';

  @override
  String get settingsConnected => 'Verbunden (HTTP 200)';

  @override
  String settingsConnectedWith(Object details) {
    return 'Verbunden (HTTP 200): $details';
  }

  @override
  String get settingsSession => 'Sitzung';

  @override
  String get settingsAbout => 'Info';

  @override
  String get settingsAboutTagline => 'TvLatch – Fernbedienung für den TV';

  @override
  String settingsAppVersion(Object version) {
    return 'App-Version: $version';
  }

  @override
  String get statusHeader => 'TV-Status';

  @override
  String get statusCard => 'Status';

  @override
  String get statusLocked => 'Gesperrt';

  @override
  String get statusActiveApp => 'Aktive App';

  @override
  String get statusSince => 'Seit';

  @override
  String get statusLockedUntil => 'Gesperrt bis';

  @override
  String get statusHeartbeat => 'Letzter Kontakt';

  @override
  String get statusYes => 'JA';

  @override
  String get statusNo => 'nein';

  @override
  String get statusNoData => 'Keine Statusdaten.';

  @override
  String get statusNoLiveData => 'Keine Live-Daten.';

  @override
  String get statusPreview => 'TV-Vorschau';

  @override
  String statusAutoPreview(int seconds) {
    return 'Automatisch (alle $seconds s)';
  }

  @override
  String get statusRefreshPreview => 'Vorschau aktualisieren';

  @override
  String statusRefreshedAt(Object time) {
    return 'Aktualisiert: $time';
  }

  @override
  String get statusShotNoConsent =>
      'Keine Zustimmung für die TV-Vorschau – bestätigen Sie sie mit der Fernbedienung.';

  @override
  String get statusShotWarmingUp =>
      'Warte auf das erste Bild… der TV startet noch.';

  @override
  String get statusShotError => 'Kein Bild. Prüfen Sie die Verbindung zum TV.';

  @override
  String get statusShotNone => 'Kein Bild.';

  @override
  String get captureActive => 'Vorschau aktiv';

  @override
  String get captureWarmingUp => 'Warte auf ein Bild…';

  @override
  String get captureNoConsent =>
      'Keine Zustimmung am TV – mit der Fernbedienung bestätigen';

  @override
  String get captureUnknown => 'Status unbekannt';

  @override
  String get statusLive => 'Live-Status';

  @override
  String get statusGuardUptime => 'Laufzeit des Wächters';

  @override
  String statusGuardUptimeValue(int seconds) {
    return '$seconds s';
  }

  @override
  String get statusAccessibility => 'Bedienungshilfen';

  @override
  String get statusNoDataShort => 'keine Daten';

  @override
  String get statusLockSection => 'Gesamten TV sperren';

  @override
  String get statusLockedTitle => 'TV ist gesperrt';

  @override
  String get statusStatusCheck => 'Status prüfen';

  @override
  String get statusMinutes => 'Minuten';

  @override
  String get statusLockNow => 'Jetzt sperren';

  @override
  String get statusGrantActive => '+15 Min (aktive App)';

  @override
  String get statusUnlock => 'Entsperren';

  @override
  String get appsEmpty =>
      'Keine Apps. Fügen Sie unten mit dem Formular eine Regel hinzu.';

  @override
  String get appsAllow => 'Erlauben';

  @override
  String get appsBlock => 'Blockieren';

  @override
  String get appsLimit => 'Limit';

  @override
  String get appsNoRule => 'Keine Regel';

  @override
  String get appsPlus15 => '+15 Min';

  @override
  String appsMinutesPerDay(int minutes) {
    return '$minutes Min./Tag';
  }

  @override
  String get appsAddRule => 'Regel hinzufügen';

  @override
  String get appsPackage => 'Paket';

  @override
  String get appsPackageHint => 'z. B. com.netflix.ninja';

  @override
  String get appsMode => 'Modus';

  @override
  String get appsMinutesPerDayField => 'Minuten pro Tag';

  @override
  String get schedulesSelect => '— auswählen —';

  @override
  String get schedulesNoRanges =>
      'Keine Zeiträume – die App hat keine Zeitbeschränkungen.';

  @override
  String get schedulesFrom => 'Von';

  @override
  String get schedulesTo => 'Bis';

  @override
  String get schedulesDays => 'Tage';

  @override
  String get schedulesEveryDay => 'jeden Tag';

  @override
  String get schedulesNoDays => 'keine Tage';

  @override
  String get schedulesAddRange => 'Zeitraum hinzufügen';

  @override
  String get schedulesDeleteRange => 'Zeitraum löschen';

  @override
  String get schedulesSaved => 'Zeitplan gespeichert';

  @override
  String get logLimit => 'Limit';

  @override
  String logEntryCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count Einträge',
      one: '1 Eintrag',
      zero: 'Keine Einträge',
    );
    return '$_temp0';
  }

  @override
  String logError(Object message) {
    return 'Protokollfehler: $message';
  }

  @override
  String get logVerdictAllowed => 'Erlaubt';

  @override
  String get logVerdictBlocked => 'Blockiert';

  @override
  String get logReasonGlobalLock => 'Gesamter TV ist gesperrt';

  @override
  String get logReasonNoPolicy => 'Keine Regel';

  @override
  String get logReasonOk => 'Erlaubt';

  @override
  String get logReasonBlocked => 'Durch Regel blockiert';

  @override
  String get logReasonDailyLimit => 'Tageszeit aufgebraucht';

  @override
  String get logReasonOutsideSchedule => 'Außerhalb der erlaubten Zeit';

  @override
  String get logReasonUnknown => 'Unbekannt';
}
