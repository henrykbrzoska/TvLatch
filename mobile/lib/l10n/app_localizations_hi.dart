// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for Hindi (`hi`).
class AppLocalizationsHi extends AppLocalizations {
  AppLocalizationsHi([String locale = 'hi']) : super(locale);

  @override
  String get navStatus => 'स्थिति';

  @override
  String get navApps => 'ऐप्स';

  @override
  String get navSchedules => 'समय-सारणी';

  @override
  String get navLog => 'लॉग';

  @override
  String get navSettings => 'सेटिंग्स';

  @override
  String get pairingTitle => 'पेयरिंग';

  @override
  String get commonSave => 'सहेजें';

  @override
  String get commonRetry => 'फिर से कोशिश करें';

  @override
  String get commonRefresh => 'ताज़ा करें';

  @override
  String get commonUse => 'उपयोग करें';

  @override
  String get commonUnpair => 'पेयरिंग हटाएँ';

  @override
  String get commonDelete => 'हटाएँ';

  @override
  String get commonOk => 'ठीक है';

  @override
  String get commonAdd => 'जोड़ें';

  @override
  String commonError(Object message) {
    return 'त्रुटि: $message';
  }

  @override
  String get commonPairFirst => 'पहले डिवाइस पेयर करें (सेटिंग्स → पेयरिंग)।';

  @override
  String get commonPaired => 'पेयर किया गया';

  @override
  String get commonNotPaired => 'पेयर नहीं किया गया';

  @override
  String commonCurrentAddress(Object address) {
    return 'वर्तमान TV पता: $address';
  }

  @override
  String get commonTvAddress => 'TV पता';

  @override
  String get commonTvAddressField => 'TV पता (http://…:4317)';

  @override
  String get commonEnterTvAddress => 'TV का पता दर्ज करें';

  @override
  String get commonAddressSaved => 'TV का पता सहेजा गया';

  @override
  String get commonLanguage => 'भाषा';

  @override
  String get commonSessionExpiredTitle => 'सेशन समाप्त हो गया';

  @override
  String get commonSessionExpiredBody =>
      'आपका सेशन समाप्त हो गया है। कृपया फिर से पेयर करें।';

  @override
  String get commonScanQr => 'QR स्कैन करें';

  @override
  String get dayMon => 'सोम';

  @override
  String get dayTue => 'मंग';

  @override
  String get dayWed => 'बुध';

  @override
  String get dayThu => 'गुरु';

  @override
  String get dayFri => 'शुक्र';

  @override
  String get daySat => 'शनि';

  @override
  String get daySun => 'रवि';

  @override
  String get errNetwork =>
      'TV तक पहुँचा नहीं जा सका। TV का पता और Wi-Fi जाँचें।';

  @override
  String get errTimeout => 'TV ने समय पर जवाब नहीं दिया। फिर से कोशिश करें।';

  @override
  String get errBadResponse => 'TV ने अप्रत्याशित जवाब भेजा।';

  @override
  String get errUnauthorized => 'अनुमति नहीं है। डिवाइस फिर से पेयर करें।';

  @override
  String errHttpStatus(int code) {
    return 'TV ने त्रुटि लौटाई (HTTP $code)।';
  }

  @override
  String get errInvalidCode => 'गलत कोड। TV स्क्रीन पर दिखे अंक जाँचें।';

  @override
  String get errCodeUsed =>
      'यह कोड पहले ही इस्तेमाल हो चुका है या समाप्त हो गया है। कोड केवल एक बार और 5 मिनट के लिए काम करता है। TV पर पेयरिंग दबाकर नया कोड और QR लें, फिर से कोशिश करें।';

  @override
  String get errEnterCode => 'कोड दर्ज करें';

  @override
  String get errScanFailed =>
      'स्कैन विफल रहा। Wi-Fi कनेक्शन जाँचें और फिर से कोशिश करें।';

  @override
  String get errInvalidQr =>
      'यह QR कोड TvLatch का नहीं है। TV पर दिखाया गया कोड स्कैन करें।';

  @override
  String get errEnterPackage => 'पैकेज का नाम दर्ज करें';

  @override
  String get errNoActiveApp => 'TV पर कोई सक्रिय ऐप नहीं है।';

  @override
  String get errInvalidRange =>
      'गलत समय सीमा। HH:MM प्रारूप का उपयोग करें और समाप्ति समय शुरुआत से बाद का हो।';

  @override
  String get pairCodeTitle => 'पेयरिंग कोड';

  @override
  String get pairCodeHint =>
      'TV स्क्रीन पर दिखाया गया 6 अंकों का कोड दर्ज करें।';

  @override
  String get pairShowCode => 'कोड दिखाएँ (टेस्ट API)';

  @override
  String get pairGenerating => 'बनाया जा रहा है…';

  @override
  String pairCodeFromTv(Object code) {
    return 'TV से कोड: $code';
  }

  @override
  String get pairButton => 'पेयर करें';

  @override
  String get pairFindTv => 'TV खोजें';

  @override
  String get pairSearchNetwork => 'नेटवर्क में खोजें';

  @override
  String get pairScanning => 'खोज जारी है…';

  @override
  String pairScanProgress(int percent) {
    return '$percent % जाँचा गया';
  }

  @override
  String pairFoundSubtitle(Object ip, Object version) {
    return '$ip, संस्करण $version';
  }

  @override
  String pairFoundCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count TV मिले।',
      one: '$count TV मिला।',
      zero: 'नेटवर्क पर कोई TV नहीं मिला।',
    );
    return '$_temp0';
  }

  @override
  String get pairNoToken =>
      'अभी पेयर नहीं किया गया है। TV की ज़रूरत वाली सुविधाएँ बंद हैं।';

  @override
  String get settingsTitle => 'सेटिंग्स';

  @override
  String get settingsRecentAddresses => 'हाल के पते';

  @override
  String get settingsCurrentChip => 'वर्तमान';

  @override
  String get settingsConnection => 'कनेक्शन';

  @override
  String get settingsTestConnection => 'कनेक्शन जाँचें';

  @override
  String get settingsTesting => 'जाँच हो रही है…';

  @override
  String get settingsConnected => 'जुड़ा हुआ (HTTP 200)';

  @override
  String settingsConnectedWith(Object details) {
    return 'जुड़ा हुआ (HTTP 200): $details';
  }

  @override
  String get settingsSession => 'सेशन';

  @override
  String get settingsAbout => 'जानकारी';

  @override
  String get settingsAboutTagline => 'TvLatch — TV के लिए रिमोट';

  @override
  String settingsAppVersion(Object version) {
    return 'ऐप संस्करण: $version';
  }

  @override
  String get statusHeader => 'TV की स्थिति';

  @override
  String get statusCard => 'स्थिति';

  @override
  String get statusLocked => 'लॉक';

  @override
  String get statusActiveApp => 'सक्रिय ऐप';

  @override
  String get statusSince => 'से';

  @override
  String get statusLockedUntil => 'लॉक रहेगा तक';

  @override
  String get statusHeartbeat => 'अंतिम संकेत';

  @override
  String get statusYes => 'हाँ';

  @override
  String get statusNo => 'नहीं';

  @override
  String get statusNoData => 'स्थिति का डेटा नहीं है।';

  @override
  String get statusNoLiveData => 'लाइव डेटा नहीं है।';

  @override
  String get statusPreview => 'TV पूर्वावलोकन';

  @override
  String statusAutoPreview(int seconds) {
    return 'स्वचालित (हर $seconds सेकंड)';
  }

  @override
  String get statusRefreshPreview => 'पूर्वावलोकन ताज़ा करें';

  @override
  String statusRefreshedAt(Object time) {
    return 'ताज़ा किया गया: $time';
  }

  @override
  String get statusShotNoConsent =>
      'TV पूर्वावलोकन की अनुमति नहीं है। रिमोट से स्वीकृति दें।';

  @override
  String get statusShotWarmingUp =>
      'पहले फ़्रेम की प्रतीक्षा… TV शुरू हो रहा है।';

  @override
  String get statusShotError => 'कोई छवि नहीं। TV से कनेक्शन जाँचें।';

  @override
  String get statusShotNone => 'कोई छवि नहीं।';

  @override
  String get captureActive => 'पूर्वावलोकन चालू है';

  @override
  String get captureWarmingUp => 'फ़्रेम की प्रतीक्षा…';

  @override
  String get captureNoConsent => 'TV पर अनुमति नहीं है — रिमोट से स्वीकृति दें';

  @override
  String get captureUnknown => 'स्थिति अज्ञात';

  @override
  String get statusLive => 'लाइव स्थिति';

  @override
  String get statusGuardUptime => 'गार्ड का चलने का समय';

  @override
  String statusGuardUptimeValue(int seconds) {
    return '$seconds सेकंड';
  }

  @override
  String get statusAccessibility => 'एक्सेसिबिलिटी';

  @override
  String get statusNoDataShort => 'डेटा नहीं';

  @override
  String get statusLockSection => 'पूरा TV लॉक करें';

  @override
  String get statusLockedTitle => 'TV लॉक है';

  @override
  String get statusStatusCheck => 'स्थिति जाँचें';

  @override
  String get statusMinutes => 'मिनट';

  @override
  String get statusLockNow => 'अभी लॉक करें';

  @override
  String get statusGrantActive => '+15 मिनट (सक्रिय ऐप)';

  @override
  String get statusUnlock => 'अनलॉक करें';

  @override
  String get appsEmpty => 'कोई ऐप नहीं है। नीचे के फ़ॉर्म से नियम जोड़ें।';

  @override
  String get appsAllow => 'अनुमति दें';

  @override
  String get appsBlock => 'ब्लॉक करें';

  @override
  String get appsLimit => 'सीमा';

  @override
  String get appsNoRule => 'कोई नियम नहीं';

  @override
  String get appsPlus15 => '+15 मिनट';

  @override
  String appsMinutesPerDay(int minutes) {
    return '$minutes मिनट/दिन';
  }

  @override
  String get appsAddRule => 'नियम जोड़ें';

  @override
  String get appsPackage => 'पैकेज';

  @override
  String get appsPackageHint => 'जैसे com.netflix.ninja';

  @override
  String get appsMode => 'मोड';

  @override
  String get appsMinutesPerDayField => 'प्रति दिन मिनट';

  @override
  String get schedulesSelect => '— चुनें —';

  @override
  String get schedulesNoRanges =>
      'कोई समय-सीमा नहीं है — इस ऐप पर समय का कोई प्रतिबंध नहीं है।';

  @override
  String get schedulesFrom => 'से';

  @override
  String get schedulesTo => 'तक';

  @override
  String get schedulesDays => 'दिन';

  @override
  String get schedulesEveryDay => 'हर दिन';

  @override
  String get schedulesNoDays => 'कोई दिन नहीं';

  @override
  String get schedulesAddRange => 'समय-सीमा जोड़ें';

  @override
  String get schedulesDeleteRange => 'समय-सीमा हटाएँ';

  @override
  String get schedulesSaved => 'समय-सारणी सहेजी गई';

  @override
  String get logLimit => 'सीमा';

  @override
  String logEntryCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count प्रविष्टियाँ',
      one: '$count प्रविष्टि',
      zero: 'कोई प्रविष्टि नहीं',
    );
    return '$_temp0';
  }

  @override
  String logError(Object message) {
    return 'लॉग त्रुटि: $message';
  }

  @override
  String get logVerdictAllowed => 'अनुमति';

  @override
  String get logVerdictBlocked => 'ब्लॉक';

  @override
  String get logReasonGlobalLock => 'पूरा TV लॉक है';

  @override
  String get logReasonNoPolicy => 'कोई नियम नहीं';

  @override
  String get logReasonOk => 'अनुमति';

  @override
  String get logReasonBlocked => 'नियम से ब्लॉक';

  @override
  String get logReasonDailyLimit => 'आज का समय समाप्त';

  @override
  String get logReasonOutsideSchedule => 'अनुमत समय के बाहर';

  @override
  String get logReasonUnknown => 'अज्ञात';
}
