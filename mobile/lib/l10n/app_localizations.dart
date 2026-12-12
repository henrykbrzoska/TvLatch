import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter/widgets.dart';
import 'package:material_ui/material_ui.dart' show GlobalMaterialLocalizations;
import 'package:intl/intl.dart' as intl;

import 'app_localizations_de.dart';
import 'app_localizations_en.dart';
import 'app_localizations_es.dart';
import 'app_localizations_fr.dart';
import 'app_localizations_hi.dart';
import 'app_localizations_it.dart';
import 'app_localizations_ja.dart';
import 'app_localizations_ko.dart';
import 'app_localizations_pl.dart';
import 'app_localizations_pt.dart';
import 'app_localizations_uk.dart';
import 'app_localizations_zh.dart';

// ignore_for_file: type=lint

/// Callers can lookup localized strings with an instance of AppLocalizations
/// returned by `AppLocalizations.of(context)`.
///
/// Applications need to include `AppLocalizations.delegate()` in their app's
/// `localizationDelegates` list, and the locales they support in the app's
/// `supportedLocales` list. For example:
///
/// ```dart
/// import 'l10n/app_localizations.dart';
///
/// return MaterialApp(
///   localizationsDelegates: AppLocalizations.localizationsDelegates,
///   supportedLocales: AppLocalizations.supportedLocales,
///   home: MyApplicationHome(),
/// );
/// ```
///
/// ## Update pubspec.yaml
///
/// Please make sure to update your pubspec.yaml to include the following
/// packages:
///
/// ```yaml
/// dependencies:
///   # Internationalization support.
///   flutter_localizations:
///     sdk: flutter
///   intl: any # Use the pinned version from flutter_localizations
///
///   # Rest of dependencies
/// ```
///
/// ## iOS Applications
///
/// iOS applications define key application metadata, including supported
/// locales, in an Info.plist file that is built into the application bundle.
/// To configure the locales supported by your app, you’ll need to edit this
/// file.
///
/// First, open your project’s ios/Runner.xcworkspace Xcode workspace file.
/// Then, in the Project Navigator, open the Info.plist file under the Runner
/// project’s Runner folder.
///
/// Next, select the Information Property List item, select Add Item from the
/// Editor menu, then select Localizations from the pop-up menu.
///
/// Select and expand the newly-created Localizations item then, for each
/// locale your application supports, add a new item and select the locale
/// you wish to add from the pop-up menu in the Value field. This list should
/// be consistent with the languages listed in the AppLocalizations.supportedLocales
/// property.
abstract class AppLocalizations {
  AppLocalizations(String locale)
    : localeName = intl.Intl.canonicalizedLocale(locale.toString());

  final String localeName;

  static AppLocalizations of(BuildContext context) {
    return Localizations.of<AppLocalizations>(context, AppLocalizations)!;
  }

  static const LocalizationsDelegate<AppLocalizations> delegate =
      _AppLocalizationsDelegate();

  /// A list of this localizations delegate along with the default localizations
  /// delegates.
  ///
  /// Returns a list of localizations delegates containing this delegate along with
  /// GlobalMaterialLocalizations.delegates.
  ///
  /// Additional delegates can be added by appending to this list in
  /// MaterialApp. This list does not have to be used at all if a custom list
  /// of delegates is preferred or required.
  static const List<LocalizationsDelegate<dynamic>> localizationsDelegates =
      <LocalizationsDelegate<dynamic>>[
        delegate,
        ...GlobalMaterialLocalizations.delegates,
      ];

  /// A list of this localizations delegate's supported locales.
  static const List<Locale> supportedLocales = <Locale>[
    Locale('de'),
    Locale('en'),
    Locale('es'),
    Locale('fr'),
    Locale('hi'),
    Locale('it'),
    Locale('ja'),
    Locale('ko'),
    Locale('pl'),
    Locale('pt'),
    Locale('uk'),
    Locale('zh'),
  ];

  /// No description provided for @navStatus.
  ///
  /// In en, this message translates to:
  /// **'Status'**
  String get navStatus;

  /// No description provided for @navApps.
  ///
  /// In en, this message translates to:
  /// **'Apps'**
  String get navApps;

  /// No description provided for @navSchedules.
  ///
  /// In en, this message translates to:
  /// **'Schedules'**
  String get navSchedules;

  /// No description provided for @navLog.
  ///
  /// In en, this message translates to:
  /// **'Log'**
  String get navLog;

  /// No description provided for @navSettings.
  ///
  /// In en, this message translates to:
  /// **'Settings'**
  String get navSettings;

  /// No description provided for @pairingTitle.
  ///
  /// In en, this message translates to:
  /// **'Pairing'**
  String get pairingTitle;

  /// No description provided for @commonSave.
  ///
  /// In en, this message translates to:
  /// **'Save'**
  String get commonSave;

  /// No description provided for @commonRetry.
  ///
  /// In en, this message translates to:
  /// **'Retry'**
  String get commonRetry;

  /// No description provided for @commonRefresh.
  ///
  /// In en, this message translates to:
  /// **'Refresh'**
  String get commonRefresh;

  /// No description provided for @commonUse.
  ///
  /// In en, this message translates to:
  /// **'Use'**
  String get commonUse;

  /// No description provided for @commonUnpair.
  ///
  /// In en, this message translates to:
  /// **'Unpair'**
  String get commonUnpair;

  /// No description provided for @commonDelete.
  ///
  /// In en, this message translates to:
  /// **'Delete'**
  String get commonDelete;

  /// No description provided for @commonOk.
  ///
  /// In en, this message translates to:
  /// **'OK'**
  String get commonOk;

  /// No description provided for @commonAdd.
  ///
  /// In en, this message translates to:
  /// **'Add'**
  String get commonAdd;

  /// No description provided for @commonError.
  ///
  /// In en, this message translates to:
  /// **'Error: {message}'**
  String commonError(Object message);

  /// No description provided for @commonPairFirst.
  ///
  /// In en, this message translates to:
  /// **'Pair the device first (Settings → Pairing).'**
  String get commonPairFirst;

  /// No description provided for @commonPaired.
  ///
  /// In en, this message translates to:
  /// **'Paired'**
  String get commonPaired;

  /// No description provided for @commonNotPaired.
  ///
  /// In en, this message translates to:
  /// **'Not paired'**
  String get commonNotPaired;

  /// No description provided for @commonCurrentAddress.
  ///
  /// In en, this message translates to:
  /// **'Current TV address: {address}'**
  String commonCurrentAddress(Object address);

  /// No description provided for @commonTvAddress.
  ///
  /// In en, this message translates to:
  /// **'TV address'**
  String get commonTvAddress;

  /// No description provided for @commonTvAddressField.
  ///
  /// In en, this message translates to:
  /// **'TV address (http://…:4317)'**
  String get commonTvAddressField;

  /// No description provided for @commonEnterTvAddress.
  ///
  /// In en, this message translates to:
  /// **'Enter the TV address'**
  String get commonEnterTvAddress;

  /// No description provided for @commonAddressSaved.
  ///
  /// In en, this message translates to:
  /// **'TV address saved'**
  String get commonAddressSaved;

  /// No description provided for @commonLanguage.
  ///
  /// In en, this message translates to:
  /// **'Language'**
  String get commonLanguage;

  /// No description provided for @commonSessionExpiredTitle.
  ///
  /// In en, this message translates to:
  /// **'Session expired'**
  String get commonSessionExpiredTitle;

  /// No description provided for @commonSessionExpiredBody.
  ///
  /// In en, this message translates to:
  /// **'Your session has expired — pair again.'**
  String get commonSessionExpiredBody;

  /// No description provided for @commonScanQr.
  ///
  /// In en, this message translates to:
  /// **'Scan QR'**
  String get commonScanQr;

  /// No description provided for @dayMon.
  ///
  /// In en, this message translates to:
  /// **'Mo'**
  String get dayMon;

  /// No description provided for @dayTue.
  ///
  /// In en, this message translates to:
  /// **'Tu'**
  String get dayTue;

  /// No description provided for @dayWed.
  ///
  /// In en, this message translates to:
  /// **'We'**
  String get dayWed;

  /// No description provided for @dayThu.
  ///
  /// In en, this message translates to:
  /// **'Th'**
  String get dayThu;

  /// No description provided for @dayFri.
  ///
  /// In en, this message translates to:
  /// **'Fr'**
  String get dayFri;

  /// No description provided for @daySat.
  ///
  /// In en, this message translates to:
  /// **'Sa'**
  String get daySat;

  /// No description provided for @daySun.
  ///
  /// In en, this message translates to:
  /// **'Su'**
  String get daySun;

  /// No description provided for @errNetwork.
  ///
  /// In en, this message translates to:
  /// **'Cannot reach the TV. Check the TV address and the Wi-Fi network.'**
  String get errNetwork;

  /// No description provided for @errTimeout.
  ///
  /// In en, this message translates to:
  /// **'The TV did not respond in time. Try again.'**
  String get errTimeout;

  /// No description provided for @errBadResponse.
  ///
  /// In en, this message translates to:
  /// **'The TV sent an unexpected answer.'**
  String get errBadResponse;

  /// No description provided for @errUnauthorized.
  ///
  /// In en, this message translates to:
  /// **'Not authorized. Pair the device again.'**
  String get errUnauthorized;

  /// No description provided for @errHttpStatus.
  ///
  /// In en, this message translates to:
  /// **'The TV returned an error (HTTP {code}).'**
  String errHttpStatus(int code);

  /// No description provided for @errInvalidCode.
  ///
  /// In en, this message translates to:
  /// **'Invalid code. Check the digits on the TV screen.'**
  String get errInvalidCode;

  /// No description provided for @errCodeUsed.
  ///
  /// In en, this message translates to:
  /// **'This code was already used or has expired. A code works only once and for 5 minutes. Press pairing on the TV to get a new code and QR, then try again.'**
  String get errCodeUsed;

  /// No description provided for @errEnterCode.
  ///
  /// In en, this message translates to:
  /// **'Enter the code'**
  String get errEnterCode;

  /// No description provided for @errScanFailed.
  ///
  /// In en, this message translates to:
  /// **'Scan failed. Check the Wi-Fi connection and try again.'**
  String get errScanFailed;

  /// No description provided for @errInvalidQr.
  ///
  /// In en, this message translates to:
  /// **'This QR code is not from TvLatch. Scan the code shown on the TV.'**
  String get errInvalidQr;

  /// No description provided for @errEnterPackage.
  ///
  /// In en, this message translates to:
  /// **'Enter a package'**
  String get errEnterPackage;

  /// No description provided for @errNoActiveApp.
  ///
  /// In en, this message translates to:
  /// **'No active app on the TV.'**
  String get errNoActiveApp;

  /// No description provided for @errInvalidRange.
  ///
  /// In en, this message translates to:
  /// **'Invalid time range. Use HH:MM and an end time later than the start.'**
  String get errInvalidRange;

  /// No description provided for @pairCodeTitle.
  ///
  /// In en, this message translates to:
  /// **'Pairing code'**
  String get pairCodeTitle;

  /// No description provided for @pairCodeHint.
  ///
  /// In en, this message translates to:
  /// **'Enter the 6-digit code shown on the TV screen.'**
  String get pairCodeHint;

  /// No description provided for @pairShowCode.
  ///
  /// In en, this message translates to:
  /// **'Show code (test API)'**
  String get pairShowCode;

  /// No description provided for @pairGenerating.
  ///
  /// In en, this message translates to:
  /// **'Generating…'**
  String get pairGenerating;

  /// No description provided for @pairCodeFromTv.
  ///
  /// In en, this message translates to:
  /// **'Code from TV: {code}'**
  String pairCodeFromTv(Object code);

  /// No description provided for @pairButton.
  ///
  /// In en, this message translates to:
  /// **'Pair'**
  String get pairButton;

  /// No description provided for @pairFindTv.
  ///
  /// In en, this message translates to:
  /// **'Find the TV'**
  String get pairFindTv;

  /// No description provided for @pairSearchNetwork.
  ///
  /// In en, this message translates to:
  /// **'Search the network'**
  String get pairSearchNetwork;

  /// No description provided for @pairScanning.
  ///
  /// In en, this message translates to:
  /// **'Scanning…'**
  String get pairScanning;

  /// No description provided for @pairScanProgress.
  ///
  /// In en, this message translates to:
  /// **'Checked {percent} %'**
  String pairScanProgress(int percent);

  /// No description provided for @pairFoundSubtitle.
  ///
  /// In en, this message translates to:
  /// **'{ip}, ver {version}'**
  String pairFoundSubtitle(Object ip, Object version);

  /// No description provided for @pairFoundCount.
  ///
  /// In en, this message translates to:
  /// **'{count, plural, =0{No TV found on the network.} =1{1 TV found.} other{{count} TVs found.}}'**
  String pairFoundCount(int count);

  /// No description provided for @pairNoToken.
  ///
  /// In en, this message translates to:
  /// **'Not paired yet — features that need the TV are turned off.'**
  String get pairNoToken;

  /// No description provided for @settingsTitle.
  ///
  /// In en, this message translates to:
  /// **'Settings'**
  String get settingsTitle;

  /// No description provided for @settingsRecentAddresses.
  ///
  /// In en, this message translates to:
  /// **'Recent addresses'**
  String get settingsRecentAddresses;

  /// No description provided for @settingsCurrentChip.
  ///
  /// In en, this message translates to:
  /// **'current'**
  String get settingsCurrentChip;

  /// No description provided for @settingsConnection.
  ///
  /// In en, this message translates to:
  /// **'Connection'**
  String get settingsConnection;

  /// No description provided for @settingsTestConnection.
  ///
  /// In en, this message translates to:
  /// **'Test connection'**
  String get settingsTestConnection;

  /// No description provided for @settingsTesting.
  ///
  /// In en, this message translates to:
  /// **'Testing…'**
  String get settingsTesting;

  /// No description provided for @settingsConnected.
  ///
  /// In en, this message translates to:
  /// **'Connected (HTTP 200)'**
  String get settingsConnected;

  /// No description provided for @settingsConnectedWith.
  ///
  /// In en, this message translates to:
  /// **'Connected (HTTP 200): {details}'**
  String settingsConnectedWith(Object details);

  /// No description provided for @settingsSession.
  ///
  /// In en, this message translates to:
  /// **'Session'**
  String get settingsSession;

  /// No description provided for @settingsAbout.
  ///
  /// In en, this message translates to:
  /// **'About'**
  String get settingsAbout;

  /// No description provided for @settingsAboutTagline.
  ///
  /// In en, this message translates to:
  /// **'TvLatch — remote for the TV'**
  String get settingsAboutTagline;

  /// No description provided for @settingsAppVersion.
  ///
  /// In en, this message translates to:
  /// **'App version: {version}'**
  String settingsAppVersion(Object version);

  /// No description provided for @statusHeader.
  ///
  /// In en, this message translates to:
  /// **'TV status'**
  String get statusHeader;

  /// No description provided for @statusCard.
  ///
  /// In en, this message translates to:
  /// **'Status'**
  String get statusCard;

  /// No description provided for @statusLocked.
  ///
  /// In en, this message translates to:
  /// **'Locked'**
  String get statusLocked;

  /// No description provided for @statusActiveApp.
  ///
  /// In en, this message translates to:
  /// **'Active app'**
  String get statusActiveApp;

  /// No description provided for @statusSince.
  ///
  /// In en, this message translates to:
  /// **'Since'**
  String get statusSince;

  /// No description provided for @statusLockedUntil.
  ///
  /// In en, this message translates to:
  /// **'Locked until'**
  String get statusLockedUntil;

  /// No description provided for @statusHeartbeat.
  ///
  /// In en, this message translates to:
  /// **'Heartbeat'**
  String get statusHeartbeat;

  /// No description provided for @statusYes.
  ///
  /// In en, this message translates to:
  /// **'YES'**
  String get statusYes;

  /// No description provided for @statusNo.
  ///
  /// In en, this message translates to:
  /// **'no'**
  String get statusNo;

  /// No description provided for @statusNoData.
  ///
  /// In en, this message translates to:
  /// **'No status data.'**
  String get statusNoData;

  /// No description provided for @statusNoLiveData.
  ///
  /// In en, this message translates to:
  /// **'No live data.'**
  String get statusNoLiveData;

  /// No description provided for @statusPreview.
  ///
  /// In en, this message translates to:
  /// **'TV preview'**
  String get statusPreview;

  /// No description provided for @statusAutoPreview.
  ///
  /// In en, this message translates to:
  /// **'Auto (every {seconds} s)'**
  String statusAutoPreview(int seconds);

  /// No description provided for @statusRefreshPreview.
  ///
  /// In en, this message translates to:
  /// **'Refresh preview'**
  String get statusRefreshPreview;

  /// No description provided for @statusRefreshedAt.
  ///
  /// In en, this message translates to:
  /// **'Refreshed: {time}'**
  String statusRefreshedAt(Object time);

  /// No description provided for @statusShotNoConsent.
  ///
  /// In en, this message translates to:
  /// **'No consent for the TV preview — approve the preview with the remote.'**
  String get statusShotNoConsent;

  /// No description provided for @statusShotWarmingUp.
  ///
  /// In en, this message translates to:
  /// **'Waiting for the first frame… the TV is warming up.'**
  String get statusShotWarmingUp;

  /// No description provided for @statusShotError.
  ///
  /// In en, this message translates to:
  /// **'No image. Check the connection to the TV.'**
  String get statusShotError;

  /// No description provided for @statusShotNone.
  ///
  /// In en, this message translates to:
  /// **'No image.'**
  String get statusShotNone;

  /// No description provided for @captureActive.
  ///
  /// In en, this message translates to:
  /// **'Preview active'**
  String get captureActive;

  /// No description provided for @captureWarmingUp.
  ///
  /// In en, this message translates to:
  /// **'Waiting for a frame…'**
  String get captureWarmingUp;

  /// No description provided for @captureNoConsent.
  ///
  /// In en, this message translates to:
  /// **'No consent on the TV — approve the preview with the remote'**
  String get captureNoConsent;

  /// No description provided for @captureUnknown.
  ///
  /// In en, this message translates to:
  /// **'State unknown'**
  String get captureUnknown;

  /// No description provided for @statusLive.
  ///
  /// In en, this message translates to:
  /// **'Live state'**
  String get statusLive;

  /// No description provided for @statusGuardUptime.
  ///
  /// In en, this message translates to:
  /// **'Guard uptime'**
  String get statusGuardUptime;

  /// No description provided for @statusGuardUptimeValue.
  ///
  /// In en, this message translates to:
  /// **'{seconds} s'**
  String statusGuardUptimeValue(int seconds);

  /// No description provided for @statusAccessibility.
  ///
  /// In en, this message translates to:
  /// **'Accessibility'**
  String get statusAccessibility;

  /// No description provided for @statusNoDataShort.
  ///
  /// In en, this message translates to:
  /// **'no data'**
  String get statusNoDataShort;

  /// No description provided for @statusLockSection.
  ///
  /// In en, this message translates to:
  /// **'Lock the whole TV'**
  String get statusLockSection;

  /// No description provided for @statusLockedTitle.
  ///
  /// In en, this message translates to:
  /// **'TV is locked'**
  String get statusLockedTitle;

  /// No description provided for @statusStatusCheck.
  ///
  /// In en, this message translates to:
  /// **'Status check'**
  String get statusStatusCheck;

  /// No description provided for @statusMinutes.
  ///
  /// In en, this message translates to:
  /// **'Minutes'**
  String get statusMinutes;

  /// No description provided for @statusLockNow.
  ///
  /// In en, this message translates to:
  /// **'Lock now'**
  String get statusLockNow;

  /// No description provided for @statusGrantActive.
  ///
  /// In en, this message translates to:
  /// **'+15 min (active app)'**
  String get statusGrantActive;

  /// No description provided for @statusUnlock.
  ///
  /// In en, this message translates to:
  /// **'Unlock'**
  String get statusUnlock;

  /// No description provided for @appsEmpty.
  ///
  /// In en, this message translates to:
  /// **'No apps. Add a rule with the form below.'**
  String get appsEmpty;

  /// No description provided for @appsAllow.
  ///
  /// In en, this message translates to:
  /// **'Allow'**
  String get appsAllow;

  /// No description provided for @appsBlock.
  ///
  /// In en, this message translates to:
  /// **'Block'**
  String get appsBlock;

  /// No description provided for @appsLimit.
  ///
  /// In en, this message translates to:
  /// **'Limit'**
  String get appsLimit;

  /// No description provided for @appsNoRule.
  ///
  /// In en, this message translates to:
  /// **'No rule'**
  String get appsNoRule;

  /// No description provided for @appsPlus15.
  ///
  /// In en, this message translates to:
  /// **'+15 min'**
  String get appsPlus15;

  /// No description provided for @appsMinutesPerDay.
  ///
  /// In en, this message translates to:
  /// **'{minutes} min/day'**
  String appsMinutesPerDay(int minutes);

  /// No description provided for @appsAddRule.
  ///
  /// In en, this message translates to:
  /// **'Add rule'**
  String get appsAddRule;

  /// No description provided for @appsPackage.
  ///
  /// In en, this message translates to:
  /// **'Package'**
  String get appsPackage;

  /// No description provided for @appsPackageHint.
  ///
  /// In en, this message translates to:
  /// **'e.g. com.netflix.ninja'**
  String get appsPackageHint;

  /// No description provided for @appsMode.
  ///
  /// In en, this message translates to:
  /// **'Mode'**
  String get appsMode;

  /// No description provided for @appsMinutesPerDayField.
  ///
  /// In en, this message translates to:
  /// **'Minutes per day'**
  String get appsMinutesPerDayField;

  /// No description provided for @schedulesSelect.
  ///
  /// In en, this message translates to:
  /// **'— select —'**
  String get schedulesSelect;

  /// No description provided for @schedulesNoRanges.
  ///
  /// In en, this message translates to:
  /// **'No ranges — the app has no time restrictions.'**
  String get schedulesNoRanges;

  /// No description provided for @schedulesFrom.
  ///
  /// In en, this message translates to:
  /// **'From'**
  String get schedulesFrom;

  /// No description provided for @schedulesTo.
  ///
  /// In en, this message translates to:
  /// **'To'**
  String get schedulesTo;

  /// No description provided for @schedulesDays.
  ///
  /// In en, this message translates to:
  /// **'Days'**
  String get schedulesDays;

  /// No description provided for @schedulesEveryDay.
  ///
  /// In en, this message translates to:
  /// **'every day'**
  String get schedulesEveryDay;

  /// No description provided for @schedulesNoDays.
  ///
  /// In en, this message translates to:
  /// **'no days'**
  String get schedulesNoDays;

  /// No description provided for @schedulesAddRange.
  ///
  /// In en, this message translates to:
  /// **'Add range'**
  String get schedulesAddRange;

  /// No description provided for @schedulesDeleteRange.
  ///
  /// In en, this message translates to:
  /// **'Delete range'**
  String get schedulesDeleteRange;

  /// No description provided for @schedulesSaved.
  ///
  /// In en, this message translates to:
  /// **'Schedule saved'**
  String get schedulesSaved;

  /// No description provided for @logLimit.
  ///
  /// In en, this message translates to:
  /// **'Limit'**
  String get logLimit;

  /// No description provided for @logEntryCount.
  ///
  /// In en, this message translates to:
  /// **'{count, plural, =0{No entries} =1{1 entry} other{{count} entries}}'**
  String logEntryCount(int count);

  /// No description provided for @logError.
  ///
  /// In en, this message translates to:
  /// **'Log error: {message}'**
  String logError(Object message);

  /// No description provided for @logVerdictAllowed.
  ///
  /// In en, this message translates to:
  /// **'Allowed'**
  String get logVerdictAllowed;

  /// No description provided for @logVerdictBlocked.
  ///
  /// In en, this message translates to:
  /// **'Blocked'**
  String get logVerdictBlocked;

  /// No description provided for @logReasonGlobalLock.
  ///
  /// In en, this message translates to:
  /// **'Whole TV is locked'**
  String get logReasonGlobalLock;

  /// No description provided for @logReasonNoPolicy.
  ///
  /// In en, this message translates to:
  /// **'No rule'**
  String get logReasonNoPolicy;

  /// No description provided for @logReasonOk.
  ///
  /// In en, this message translates to:
  /// **'Allowed'**
  String get logReasonOk;

  /// No description provided for @logReasonBlocked.
  ///
  /// In en, this message translates to:
  /// **'Blocked by rule'**
  String get logReasonBlocked;

  /// No description provided for @logReasonDailyLimit.
  ///
  /// In en, this message translates to:
  /// **'Daily time used up'**
  String get logReasonDailyLimit;

  /// No description provided for @logReasonOutsideSchedule.
  ///
  /// In en, this message translates to:
  /// **'Outside allowed hours'**
  String get logReasonOutsideSchedule;

  /// No description provided for @logReasonUnknown.
  ///
  /// In en, this message translates to:
  /// **'Unknown'**
  String get logReasonUnknown;
}

class _AppLocalizationsDelegate
    extends LocalizationsDelegate<AppLocalizations> {
  const _AppLocalizationsDelegate();

  @override
  Future<AppLocalizations> load(Locale locale) {
    return SynchronousFuture<AppLocalizations>(lookupAppLocalizations(locale));
  }

  @override
  bool isSupported(Locale locale) => <String>[
    'de',
    'en',
    'es',
    'fr',
    'hi',
    'it',
    'ja',
    'ko',
    'pl',
    'pt',
    'uk',
    'zh',
  ].contains(locale.languageCode);

  @override
  bool shouldReload(_AppLocalizationsDelegate old) => false;
}

AppLocalizations lookupAppLocalizations(Locale locale) {
  // Lookup logic when only language code is specified.
  switch (locale.languageCode) {
    case 'de':
      return AppLocalizationsDe();
    case 'en':
      return AppLocalizationsEn();
    case 'es':
      return AppLocalizationsEs();
    case 'fr':
      return AppLocalizationsFr();
    case 'hi':
      return AppLocalizationsHi();
    case 'it':
      return AppLocalizationsIt();
    case 'ja':
      return AppLocalizationsJa();
    case 'ko':
      return AppLocalizationsKo();
    case 'pl':
      return AppLocalizationsPl();
    case 'pt':
      return AppLocalizationsPt();
    case 'uk':
      return AppLocalizationsUk();
    case 'zh':
      return AppLocalizationsZh();
  }

  throw FlutterError(
    'AppLocalizations.delegate failed to load unsupported locale "$locale". This is likely '
    'an issue with the localizations generation tool. Please file an issue '
    'on GitHub with a reproducible sample app and the gen-l10n configuration '
    'that was used.',
  );
}
