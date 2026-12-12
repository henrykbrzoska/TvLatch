// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for Italian (`it`).
class AppLocalizationsIt extends AppLocalizations {
  AppLocalizationsIt([String locale = 'it']) : super(locale);

  @override
  String get navStatus => 'Stato';

  @override
  String get navApps => 'App';

  @override
  String get navSchedules => 'Orari';

  @override
  String get navLog => 'Registro';

  @override
  String get navSettings => 'Impostazioni';

  @override
  String get pairingTitle => 'Associazione';

  @override
  String get commonSave => 'Salva';

  @override
  String get commonRetry => 'Riprova';

  @override
  String get commonRefresh => 'Aggiorna';

  @override
  String get commonUse => 'Usa';

  @override
  String get commonUnpair => 'Annulla associazione';

  @override
  String get commonDelete => 'Elimina';

  @override
  String get commonOk => 'OK';

  @override
  String get commonAdd => 'Aggiungi';

  @override
  String commonError(Object message) {
    return 'Errore: $message';
  }

  @override
  String get commonPairFirst =>
      'Associa prima il dispositivo (Impostazioni → Associazione).';

  @override
  String get commonPaired => 'Associato';

  @override
  String get commonNotPaired => 'Non associato';

  @override
  String commonCurrentAddress(Object address) {
    return 'Indirizzo attuale della TV: $address';
  }

  @override
  String get commonTvAddress => 'Indirizzo della TV';

  @override
  String get commonTvAddressField => 'Indirizzo della TV (http://…:4317)';

  @override
  String get commonEnterTvAddress => 'Inserisci l’indirizzo della TV';

  @override
  String get commonAddressSaved => 'Indirizzo della TV salvato';

  @override
  String get commonLanguage => 'Lingua';

  @override
  String get commonSessionExpiredTitle => 'Sessione scaduta';

  @override
  String get commonSessionExpiredBody =>
      'La sessione è scaduta. Associa di nuovo il dispositivo.';

  @override
  String get commonScanQr => 'Scansiona QR';

  @override
  String get dayMon => 'Lu';

  @override
  String get dayTue => 'Ma';

  @override
  String get dayWed => 'Me';

  @override
  String get dayThu => 'Gi';

  @override
  String get dayFri => 'Ve';

  @override
  String get daySat => 'Sa';

  @override
  String get daySun => 'Do';

  @override
  String get errNetwork =>
      'Impossibile raggiungere la TV. Controlla l’indirizzo della TV e il Wi-Fi.';

  @override
  String get errTimeout => 'La TV non ha risposto in tempo. Riprova.';

  @override
  String get errBadResponse => 'La TV ha inviato una risposta imprevista.';

  @override
  String get errUnauthorized =>
      'Non autorizzato. Associa di nuovo il dispositivo.';

  @override
  String errHttpStatus(int code) {
    return 'La TV ha restituito un errore (HTTP $code).';
  }

  @override
  String get errInvalidCode =>
      'Codice non valido. Controlla le cifre sullo schermo della TV.';

  @override
  String get errCodeUsed =>
      'Questo codice è già stato usato o è scaduto. Un codice funziona una sola volta e per 5 minuti. Premi associa sulla TV per ottenere un nuovo codice e QR, poi riprova.';

  @override
  String get errEnterCode => 'Inserisci il codice';

  @override
  String get errScanFailed =>
      'Scansione non riuscita. Controlla la connessione Wi-Fi e riprova.';

  @override
  String get errInvalidQr =>
      'Questo codice QR non è di TvLatch. Scansiona il codice mostrato sulla TV.';

  @override
  String get errEnterPackage => 'Inserisci un pacchetto';

  @override
  String get errNoActiveApp => 'Nessuna app attiva sulla TV.';

  @override
  String get errInvalidRange =>
      'Intervallo orario non valido. Usa HH:MM e un orario di fine successivo a quello di inizio.';

  @override
  String get pairCodeTitle => 'Codice di associazione';

  @override
  String get pairCodeHint =>
      'Inserisci il codice a 6 cifre mostrato sullo schermo della TV.';

  @override
  String get pairShowCode => 'Mostra codice (API di test)';

  @override
  String get pairGenerating => 'Generazione…';

  @override
  String pairCodeFromTv(Object code) {
    return 'Codice dalla TV: $code';
  }

  @override
  String get pairButton => 'Associa';

  @override
  String get pairFindTv => 'Trova la TV';

  @override
  String get pairSearchNetwork => 'Cerca in rete';

  @override
  String get pairScanning => 'Ricerca in corso…';

  @override
  String pairScanProgress(int percent) {
    return 'Verificato $percent %';
  }

  @override
  String pairFoundSubtitle(Object ip, Object version) {
    return '$ip, versione $version';
  }

  @override
  String pairFoundCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count TV trovate.',
      one: '1 TV trovata.',
      zero: 'Nessuna TV trovata in rete.',
    );
    return '$_temp0';
  }

  @override
  String get pairNoToken =>
      'Non ancora associato: le funzioni che richiedono la TV sono disattivate.';

  @override
  String get settingsTitle => 'Impostazioni';

  @override
  String get settingsRecentAddresses => 'Indirizzi recenti';

  @override
  String get settingsCurrentChip => 'attuale';

  @override
  String get settingsConnection => 'Connessione';

  @override
  String get settingsTestConnection => 'Prova connessione';

  @override
  String get settingsTesting => 'Prova in corso…';

  @override
  String get settingsConnected => 'Connesso (HTTP 200)';

  @override
  String settingsConnectedWith(Object details) {
    return 'Connesso (HTTP 200): $details';
  }

  @override
  String get settingsSession => 'Sessione';

  @override
  String get settingsAbout => 'Info';

  @override
  String get settingsAboutTagline => 'TvLatch — telecomando per la TV';

  @override
  String settingsAppVersion(Object version) {
    return 'Versione app: $version';
  }

  @override
  String get statusHeader => 'Stato della TV';

  @override
  String get statusCard => 'Stato';

  @override
  String get statusLocked => 'Bloccata';

  @override
  String get statusActiveApp => 'App attiva';

  @override
  String get statusSince => 'Dal';

  @override
  String get statusLockedUntil => 'Bloccata fino alle';

  @override
  String get statusHeartbeat => 'Ultimo segnale';

  @override
  String get statusYes => 'SÌ';

  @override
  String get statusNo => 'no';

  @override
  String get statusNoData => 'Nessun dato di stato.';

  @override
  String get statusNoLiveData => 'Nessun dato in tempo reale.';

  @override
  String get statusPreview => 'Anteprima TV';

  @override
  String statusAutoPreview(int seconds) {
    return 'Auto (ogni $seconds s)';
  }

  @override
  String get statusRefreshPreview => 'Aggiorna anteprima';

  @override
  String statusRefreshedAt(Object time) {
    return 'Aggiornato: $time';
  }

  @override
  String get statusShotNoConsent =>
      'Nessun consenso per l’anteprima sulla TV — approvala con il telecomando.';

  @override
  String get statusShotWarmingUp =>
      'In attesa del primo fotogramma… la TV si sta avviando.';

  @override
  String get statusShotError =>
      'Nessuna immagine. Controlla la connessione alla TV.';

  @override
  String get statusShotNone => 'Nessuna immagine.';

  @override
  String get captureActive => 'Anteprima attiva';

  @override
  String get captureWarmingUp => 'In attesa di un fotogramma…';

  @override
  String get captureNoConsent =>
      'Nessun consenso sulla TV — approva con il telecomando';

  @override
  String get captureUnknown => 'Stato sconosciuto';

  @override
  String get statusLive => 'Stato in tempo reale';

  @override
  String get statusGuardUptime => 'Tempo di attività del guardiano';

  @override
  String statusGuardUptimeValue(int seconds) {
    return '$seconds s';
  }

  @override
  String get statusAccessibility => 'Accessibilità';

  @override
  String get statusNoDataShort => 'nessun dato';

  @override
  String get statusLockSection => 'Blocca tutta la TV';

  @override
  String get statusLockedTitle => 'La TV è bloccata';

  @override
  String get statusStatusCheck => 'Controlla stato';

  @override
  String get statusMinutes => 'Minuti';

  @override
  String get statusLockNow => 'Blocca ora';

  @override
  String get statusGrantActive => '+15 min (app attiva)';

  @override
  String get statusUnlock => 'Sblocca';

  @override
  String get appsEmpty =>
      'Nessuna app. Aggiungi una regola con il modulo qui sotto.';

  @override
  String get appsAllow => 'Consenti';

  @override
  String get appsBlock => 'Blocca';

  @override
  String get appsLimit => 'Limite';

  @override
  String get appsNoRule => 'Nessuna regola';

  @override
  String get appsPlus15 => '+15 min';

  @override
  String appsMinutesPerDay(int minutes) {
    return '$minutes min/giorno';
  }

  @override
  String get appsAddRule => 'Aggiungi regola';

  @override
  String get appsPackage => 'Pacchetto';

  @override
  String get appsPackageHint => 'es. com.netflix.ninja';

  @override
  String get appsMode => 'Modalità';

  @override
  String get appsMinutesPerDayField => 'Minuti al giorno';

  @override
  String get schedulesSelect => '— seleziona —';

  @override
  String get schedulesNoRanges =>
      'Nessun intervallo: l’app non ha restrizioni orarie.';

  @override
  String get schedulesFrom => 'Da';

  @override
  String get schedulesTo => 'A';

  @override
  String get schedulesDays => 'Giorni';

  @override
  String get schedulesEveryDay => 'ogni giorno';

  @override
  String get schedulesNoDays => 'nessun giorno';

  @override
  String get schedulesAddRange => 'Aggiungi intervallo';

  @override
  String get schedulesDeleteRange => 'Elimina intervallo';

  @override
  String get schedulesSaved => 'Orario salvato';

  @override
  String get logLimit => 'Limite';

  @override
  String logEntryCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count voci',
      one: '1 voce',
      zero: 'Nessuna voce',
    );
    return '$_temp0';
  }

  @override
  String logError(Object message) {
    return 'Errore del registro: $message';
  }

  @override
  String get logVerdictAllowed => 'Consentito';

  @override
  String get logVerdictBlocked => 'Bloccato';

  @override
  String get logReasonGlobalLock => 'Tutta la TV è bloccata';

  @override
  String get logReasonNoPolicy => 'Nessuna regola';

  @override
  String get logReasonOk => 'Consentito';

  @override
  String get logReasonBlocked => 'Bloccato da una regola';

  @override
  String get logReasonDailyLimit => 'Tempo giornaliero esaurito';

  @override
  String get logReasonOutsideSchedule => 'Fuori dagli orari consentiti';

  @override
  String get logReasonUnknown => 'Sconosciuto';
}
