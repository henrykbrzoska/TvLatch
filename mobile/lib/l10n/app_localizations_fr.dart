// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for French (`fr`).
class AppLocalizationsFr extends AppLocalizations {
  AppLocalizationsFr([String locale = 'fr']) : super(locale);

  @override
  String get navStatus => 'État';

  @override
  String get navApps => 'Applis';

  @override
  String get navSchedules => 'Horaires';

  @override
  String get navLog => 'Journal';

  @override
  String get navSettings => 'Réglages';

  @override
  String get pairingTitle => 'Appairage';

  @override
  String get commonSave => 'Enregistrer';

  @override
  String get commonRetry => 'Réessayer';

  @override
  String get commonRefresh => 'Actualiser';

  @override
  String get commonUse => 'Utiliser';

  @override
  String get commonUnpair => 'Désappairer';

  @override
  String get commonDelete => 'Supprimer';

  @override
  String get commonOk => 'OK';

  @override
  String get commonAdd => 'Ajouter';

  @override
  String commonError(Object message) {
    return 'Erreur : $message';
  }

  @override
  String get commonPairFirst =>
      'Appairez d’abord l’appareil (Réglages → Appairage).';

  @override
  String get commonPaired => 'Appairé';

  @override
  String get commonNotPaired => 'Non appairé';

  @override
  String commonCurrentAddress(Object address) {
    return 'Adresse actuelle de la TV : $address';
  }

  @override
  String get commonTvAddress => 'Adresse de la TV';

  @override
  String get commonTvAddressField => 'Adresse de la TV (http://…:4317)';

  @override
  String get commonEnterTvAddress => 'Saisissez l’adresse de la TV';

  @override
  String get commonAddressSaved => 'Adresse de la TV enregistrée';

  @override
  String get commonLanguage => 'Langue';

  @override
  String get commonSessionExpiredTitle => 'Session expirée';

  @override
  String get commonSessionExpiredBody =>
      'Votre session a expiré. Appairez à nouveau l’appareil.';

  @override
  String get commonScanQr => 'Scanner le QR';

  @override
  String get dayMon => 'Lu';

  @override
  String get dayTue => 'Ma';

  @override
  String get dayWed => 'Me';

  @override
  String get dayThu => 'Je';

  @override
  String get dayFri => 'Ve';

  @override
  String get daySat => 'Sa';

  @override
  String get daySun => 'Di';

  @override
  String get errNetwork =>
      'Impossible de joindre la TV. Vérifiez l’adresse de la TV et le Wi-Fi.';

  @override
  String get errTimeout => 'La TV n’a pas répondu à temps. Réessayez.';

  @override
  String get errBadResponse => 'La TV a envoyé une réponse inattendue.';

  @override
  String get errUnauthorized => 'Non autorisé. Appairez à nouveau l’appareil.';

  @override
  String errHttpStatus(int code) {
    return 'La TV a renvoyé une erreur (HTTP $code).';
  }

  @override
  String get errInvalidCode =>
      'Code invalide. Vérifiez les chiffres affichés sur la TV.';

  @override
  String get errCodeUsed =>
      'Ce code a déjà été utilisé ou a expiré. Un code ne fonctionne qu’une fois et pendant 5 minutes. Appuyez sur Appairage sur la TV pour obtenir un nouveau code et un QR, puis réessayez.';

  @override
  String get errEnterCode => 'Saisissez le code';

  @override
  String get errScanFailed =>
      'Échec de la lecture. Vérifiez la connexion Wi-Fi et réessayez.';

  @override
  String get errInvalidQr =>
      'Ce QR code ne vient pas de TvLatch. Scannez le code affiché sur la TV.';

  @override
  String get errEnterPackage => 'Saisissez un nom de paquet';

  @override
  String get errNoActiveApp => 'Aucune application active sur la TV.';

  @override
  String get errInvalidRange =>
      'Plage horaire invalide. Utilisez HH:MM, la fin doit être après le début.';

  @override
  String get pairCodeTitle => 'Code d’appairage';

  @override
  String get pairCodeHint =>
      'Saisissez le code à 6 chiffres affiché sur l’écran de la TV.';

  @override
  String get pairShowCode => 'Afficher un code (API de test)';

  @override
  String get pairGenerating => 'Génération…';

  @override
  String pairCodeFromTv(Object code) {
    return 'Code de la TV : $code';
  }

  @override
  String get pairButton => 'Appairer';

  @override
  String get pairFindTv => 'Trouver la TV';

  @override
  String get pairSearchNetwork => 'Rechercher sur le réseau';

  @override
  String get pairScanning => 'Recherche…';

  @override
  String pairScanProgress(int percent) {
    return 'Vérifié : $percent %';
  }

  @override
  String pairFoundSubtitle(Object ip, Object version) {
    return '$ip, version $version';
  }

  @override
  String pairFoundCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count téléviseurs trouvés.',
      one: '1 téléviseur trouvé.',
      zero: 'Aucun téléviseur trouvé sur le réseau.',
    );
    return '$_temp0';
  }

  @override
  String get pairNoToken =>
      'Pas encore appairé : les fonctions qui nécessitent la TV sont désactivées.';

  @override
  String get settingsTitle => 'Réglages';

  @override
  String get settingsRecentAddresses => 'Adresses récentes';

  @override
  String get settingsCurrentChip => 'actuelle';

  @override
  String get settingsConnection => 'Connexion';

  @override
  String get settingsTestConnection => 'Tester la connexion';

  @override
  String get settingsTesting => 'Test en cours…';

  @override
  String get settingsConnected => 'Connecté (HTTP 200)';

  @override
  String settingsConnectedWith(Object details) {
    return 'Connecté (HTTP 200) : $details';
  }

  @override
  String get settingsSession => 'Session';

  @override
  String get settingsAbout => 'À propos';

  @override
  String get settingsAboutTagline => 'TvLatch — télécommande pour la TV';

  @override
  String settingsAppVersion(Object version) {
    return 'Version de l’application : $version';
  }

  @override
  String get statusHeader => 'État de la TV';

  @override
  String get statusCard => 'État';

  @override
  String get statusLocked => 'Verrouillée';

  @override
  String get statusActiveApp => 'Appli active';

  @override
  String get statusSince => 'Depuis';

  @override
  String get statusLockedUntil => 'Verrouillée jusqu’à';

  @override
  String get statusHeartbeat => 'Dernier signal';

  @override
  String get statusYes => 'OUI';

  @override
  String get statusNo => 'non';

  @override
  String get statusNoData => 'Aucune donnée d’état.';

  @override
  String get statusNoLiveData => 'Aucune donnée en direct.';

  @override
  String get statusPreview => 'Aperçu de la TV';

  @override
  String statusAutoPreview(int seconds) {
    return 'Auto (toutes les $seconds s)';
  }

  @override
  String get statusRefreshPreview => 'Actualiser l’aperçu';

  @override
  String statusRefreshedAt(Object time) {
    return 'Actualisé : $time';
  }

  @override
  String get statusShotNoConsent =>
      'Aperçu de la TV non autorisé — validez-le avec la télécommande.';

  @override
  String get statusShotWarmingUp =>
      'En attente de la première image… la TV démarre.';

  @override
  String get statusShotError => 'Pas d’image. Vérifiez la connexion à la TV.';

  @override
  String get statusShotNone => 'Pas d’image.';

  @override
  String get captureActive => 'Aperçu actif';

  @override
  String get captureWarmingUp => 'En attente d’une image…';

  @override
  String get captureNoConsent =>
      'Non autorisé sur la TV — validez avec la télécommande';

  @override
  String get captureUnknown => 'État inconnu';

  @override
  String get statusLive => 'État en direct';

  @override
  String get statusGuardUptime => 'Durée de fonctionnement du gardien';

  @override
  String statusGuardUptimeValue(int seconds) {
    return '$seconds s';
  }

  @override
  String get statusAccessibility => 'Accessibilité';

  @override
  String get statusNoDataShort => 'aucune donnée';

  @override
  String get statusLockSection => 'Verrouiller toute la TV';

  @override
  String get statusLockedTitle => 'La TV est verrouillée';

  @override
  String get statusStatusCheck => 'Vérifier l’état';

  @override
  String get statusMinutes => 'Minutes';

  @override
  String get statusLockNow => 'Verrouiller maintenant';

  @override
  String get statusGrantActive => '+15 min (appli active)';

  @override
  String get statusUnlock => 'Déverrouiller';

  @override
  String get appsEmpty =>
      'Aucune appli. Ajoutez une règle avec le formulaire ci-dessous.';

  @override
  String get appsAllow => 'Autoriser';

  @override
  String get appsBlock => 'Bloquer';

  @override
  String get appsLimit => 'Limite';

  @override
  String get appsNoRule => 'Aucune règle';

  @override
  String get appsPlus15 => '+15 min';

  @override
  String appsMinutesPerDay(int minutes) {
    return '$minutes min/jour';
  }

  @override
  String get appsAddRule => 'Ajouter une règle';

  @override
  String get appsPackage => 'Paquet';

  @override
  String get appsPackageHint => 'ex. com.netflix.ninja';

  @override
  String get appsMode => 'Mode';

  @override
  String get appsMinutesPerDayField => 'Minutes par jour';

  @override
  String get schedulesSelect => '— choisir —';

  @override
  String get schedulesNoRanges =>
      'Aucune plage : l’appli n’a pas de restriction horaire.';

  @override
  String get schedulesFrom => 'De';

  @override
  String get schedulesTo => 'À';

  @override
  String get schedulesDays => 'Jours';

  @override
  String get schedulesEveryDay => 'tous les jours';

  @override
  String get schedulesNoDays => 'aucun jour';

  @override
  String get schedulesAddRange => 'Ajouter une plage';

  @override
  String get schedulesDeleteRange => 'Supprimer la plage';

  @override
  String get schedulesSaved => 'Horaire enregistré';

  @override
  String get logLimit => 'Limite';

  @override
  String logEntryCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count entrées',
      one: '1 entrée',
      zero: 'Aucune entrée',
    );
    return '$_temp0';
  }

  @override
  String logError(Object message) {
    return 'Erreur du journal : $message';
  }

  @override
  String get logVerdictAllowed => 'Autorisé';

  @override
  String get logVerdictBlocked => 'Bloqué';

  @override
  String get logReasonGlobalLock => 'Toute la TV est verrouillée';

  @override
  String get logReasonNoPolicy => 'Aucune règle';

  @override
  String get logReasonOk => 'Autorisé';

  @override
  String get logReasonBlocked => 'Bloqué par une règle';

  @override
  String get logReasonDailyLimit => 'Temps quotidien épuisé';

  @override
  String get logReasonOutsideSchedule => 'Hors des heures autorisées';

  @override
  String get logReasonUnknown => 'Inconnu';
}
