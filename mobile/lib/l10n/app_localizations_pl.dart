// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for Polish (`pl`).
class AppLocalizationsPl extends AppLocalizations {
  AppLocalizationsPl([String locale = 'pl']) : super(locale);

  @override
  String get navStatus => 'Status';

  @override
  String get navApps => 'Aplikacje';

  @override
  String get navSchedules => 'Harmonogramy';

  @override
  String get navLog => 'Dziennik';

  @override
  String get navSettings => 'Ustawienia';

  @override
  String get pairingTitle => 'Parowanie';

  @override
  String get commonSave => 'Zapisz';

  @override
  String get commonRetry => 'Ponów';

  @override
  String get commonRefresh => 'Odśwież';

  @override
  String get commonUse => 'Użyj';

  @override
  String get commonUnpair => 'Odłącz';

  @override
  String get commonDelete => 'Usuń';

  @override
  String get commonOk => 'OK';

  @override
  String get commonAdd => 'Dodaj';

  @override
  String commonError(Object message) {
    return 'Błąd: $message';
  }

  @override
  String get commonPairFirst =>
      'Najpierw sparuj urządzenie (Ustawienia → Parowanie).';

  @override
  String get commonPaired => 'Sparowano';

  @override
  String get commonNotPaired => 'Niesparowano';

  @override
  String commonCurrentAddress(Object address) {
    return 'Aktualny adres TV: $address';
  }

  @override
  String get commonTvAddress => 'Adres TV';

  @override
  String get commonTvAddressField => 'Adres TV (http://…:4317)';

  @override
  String get commonEnterTvAddress => 'Podaj adres TV';

  @override
  String get commonAddressSaved => 'Adres TV zapisany';

  @override
  String get commonLanguage => 'Język';

  @override
  String get commonSessionExpiredTitle => 'Sesja wygasła';

  @override
  String get commonSessionExpiredBody =>
      'Twoja sesja wygasła — sparuj urządzenie ponownie.';

  @override
  String get commonScanQr => 'Skanuj kod QR';

  @override
  String get dayMon => 'Pn';

  @override
  String get dayTue => 'Wt';

  @override
  String get dayWed => 'Śr';

  @override
  String get dayThu => 'Cz';

  @override
  String get dayFri => 'Pt';

  @override
  String get daySat => 'So';

  @override
  String get daySun => 'Nd';

  @override
  String get errNetwork =>
      'Nie można połączyć się z TV. Sprawdź adres TV i sieć Wi-Fi.';

  @override
  String get errTimeout => 'TV nie odpowiedział na czas. Spróbuj ponownie.';

  @override
  String get errBadResponse => 'TV wysłał nieoczekiwaną odpowiedź.';

  @override
  String get errUnauthorized => 'Brak autoryzacji. Sparuj urządzenie ponownie.';

  @override
  String errHttpStatus(int code) {
    return 'TV zwrócił błąd (HTTP $code).';
  }

  @override
  String get errInvalidCode =>
      'Nieprawidłowy kod. Sprawdź cyfry na ekranie TV.';

  @override
  String get errCodeUsed =>
      'Ten kod został już użyty lub wygasł. Kod działa tylko raz i przez 5 minut. Naciśnij parowanie na TV, aby uzyskać nowy kod i QR, a potem spróbuj ponownie.';

  @override
  String get errEnterCode => 'Podaj kod';

  @override
  String get errScanFailed =>
      'Skanowanie nie powiodło się. Sprawdź połączenie Wi-Fi i spróbuj ponownie.';

  @override
  String get errInvalidQr =>
      'Ten kod QR nie pochodzi z TvLatch. Zeskanuj kod pokazany na TV.';

  @override
  String get errEnterPackage => 'Podaj nazwę pakietu';

  @override
  String get errNoActiveApp => 'Brak aktywnej aplikacji na TV.';

  @override
  String get errInvalidRange =>
      'Nieprawidłowy przedział czasu. Użyj formatu GG:MM, a koniec musi być później niż początek.';

  @override
  String get pairCodeTitle => 'Kod parowania';

  @override
  String get pairCodeHint => 'Wpisz 6-cyfrowy kod widoczny na ekranie TV.';

  @override
  String get pairShowCode => 'Pokaż kod (test API)';

  @override
  String get pairGenerating => 'Generowanie…';

  @override
  String pairCodeFromTv(Object code) {
    return 'Kod z TV: $code';
  }

  @override
  String get pairButton => 'Sparuj';

  @override
  String get pairFindTv => 'Znajdź TV';

  @override
  String get pairSearchNetwork => 'Szukaj w sieci';

  @override
  String get pairScanning => 'Skanowanie…';

  @override
  String pairScanProgress(int percent) {
    return 'Sprawdzono $percent %';
  }

  @override
  String pairFoundSubtitle(Object ip, Object version) {
    return '$ip, wersja $version';
  }

  @override
  String pairFoundCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: 'Znaleziono $count TV.',
      one: 'Znaleziono 1 TV.',
      zero: 'Nie znaleziono TV w sieci.',
    );
    return '$_temp0';
  }

  @override
  String get pairNoToken =>
      'Jeszcze niesparowano — funkcje wymagające TV są wyłączone.';

  @override
  String get settingsTitle => 'Ustawienia';

  @override
  String get settingsRecentAddresses => 'Ostatnie adresy';

  @override
  String get settingsCurrentChip => 'aktualny';

  @override
  String get settingsConnection => 'Połączenie';

  @override
  String get settingsTestConnection => 'Testuj połączenie';

  @override
  String get settingsTesting => 'Testowanie…';

  @override
  String get settingsConnected => 'Połączono (HTTP 200)';

  @override
  String settingsConnectedWith(Object details) {
    return 'Połączono (HTTP 200): $details';
  }

  @override
  String get settingsSession => 'Sesja';

  @override
  String get settingsAbout => 'O aplikacji';

  @override
  String get settingsAboutTagline => 'TvLatch — pilot do TV';

  @override
  String settingsAppVersion(Object version) {
    return 'Wersja aplikacji: $version';
  }

  @override
  String get statusHeader => 'Stan TV';

  @override
  String get statusCard => 'Status';

  @override
  String get statusLocked => 'Zablokowany';

  @override
  String get statusActiveApp => 'Aktywna aplikacja';

  @override
  String get statusSince => 'Od';

  @override
  String get statusLockedUntil => 'Zablokowany do';

  @override
  String get statusHeartbeat => 'Ostatni sygnał';

  @override
  String get statusYes => 'TAK';

  @override
  String get statusNo => 'nie';

  @override
  String get statusNoData => 'Brak danych o stanie.';

  @override
  String get statusNoLiveData => 'Brak danych na żywo.';

  @override
  String get statusPreview => 'Podgląd TV';

  @override
  String statusAutoPreview(int seconds) {
    return 'Auto (co $seconds s)';
  }

  @override
  String get statusRefreshPreview => 'Odśwież podgląd';

  @override
  String statusRefreshedAt(Object time) {
    return 'Odświeżono: $time';
  }

  @override
  String get statusShotNoConsent =>
      'Brak zgody na podgląd TV — zatwierdź podgląd pilotem.';

  @override
  String get statusShotWarmingUp =>
      'Czekam na pierwszą klatkę… TV się uruchamia.';

  @override
  String get statusShotError => 'Brak obrazu. Sprawdź połączenie z TV.';

  @override
  String get statusShotNone => 'Brak obrazu.';

  @override
  String get captureActive => 'Podgląd aktywny';

  @override
  String get captureWarmingUp => 'Czekam na klatkę…';

  @override
  String get captureNoConsent => 'Brak zgody na TV — zatwierdź podgląd pilotem';

  @override
  String get captureUnknown => 'Stan nieznany';

  @override
  String get statusLive => 'Stan na żywo';

  @override
  String get statusGuardUptime => 'Czas działania strażnika';

  @override
  String statusGuardUptimeValue(int seconds) {
    return '$seconds s';
  }

  @override
  String get statusAccessibility => 'Dostępność';

  @override
  String get statusNoDataShort => 'brak danych';

  @override
  String get statusLockSection => 'Zablokuj cały TV';

  @override
  String get statusLockedTitle => 'TV jest zablokowany';

  @override
  String get statusStatusCheck => 'Sprawdź status';

  @override
  String get statusMinutes => 'Minuty';

  @override
  String get statusLockNow => 'Zablokuj teraz';

  @override
  String get statusGrantActive => '+15 min (aktywna aplikacja)';

  @override
  String get statusUnlock => 'Odblokuj';

  @override
  String get appsEmpty => 'Brak aplikacji. Dodaj regułę w formularzu poniżej.';

  @override
  String get appsAllow => 'Zezwól';

  @override
  String get appsBlock => 'Blokuj';

  @override
  String get appsLimit => 'Limit';

  @override
  String get appsNoRule => 'Brak reguły';

  @override
  String get appsPlus15 => '+15 min';

  @override
  String appsMinutesPerDay(int minutes) {
    return '$minutes min/dzień';
  }

  @override
  String get appsAddRule => 'Dodaj regułę';

  @override
  String get appsPackage => 'Pakiet';

  @override
  String get appsPackageHint => 'np. com.netflix.ninja';

  @override
  String get appsMode => 'Tryb';

  @override
  String get appsMinutesPerDayField => 'Minuty dziennie';

  @override
  String get schedulesSelect => '— wybierz —';

  @override
  String get schedulesNoRanges =>
      'Brak przedziałów — aplikacja nie ma ograniczeń czasowych.';

  @override
  String get schedulesFrom => 'Od';

  @override
  String get schedulesTo => 'Do';

  @override
  String get schedulesDays => 'Dni';

  @override
  String get schedulesEveryDay => 'codziennie';

  @override
  String get schedulesNoDays => 'brak dni';

  @override
  String get schedulesAddRange => 'Dodaj przedział';

  @override
  String get schedulesDeleteRange => 'Usuń przedział';

  @override
  String get schedulesSaved => 'Harmonogram zapisany';

  @override
  String get logLimit => 'Limit';

  @override
  String logEntryCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count wpisu',
      many: '$count wpisów',
      few: '$count wpisy',
      one: '1 wpis',
      zero: 'Brak wpisów',
    );
    return '$_temp0';
  }

  @override
  String logError(Object message) {
    return 'Błąd dziennika: $message';
  }

  @override
  String get logVerdictAllowed => 'Dozwolone';

  @override
  String get logVerdictBlocked => 'Zablokowane';

  @override
  String get logReasonGlobalLock => 'Cały TV jest zablokowany';

  @override
  String get logReasonNoPolicy => 'Brak reguły';

  @override
  String get logReasonOk => 'Dozwolone';

  @override
  String get logReasonBlocked => 'Zablokowane regułą';

  @override
  String get logReasonDailyLimit => 'Wykorzystano dzienny czas';

  @override
  String get logReasonOutsideSchedule => 'Poza dozwolonymi godzinami';

  @override
  String get logReasonUnknown => 'Nieznane';
}
