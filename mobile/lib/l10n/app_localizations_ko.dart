// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for Korean (`ko`).
class AppLocalizationsKo extends AppLocalizations {
  AppLocalizationsKo([String locale = 'ko']) : super(locale);

  @override
  String get navStatus => '상태';

  @override
  String get navApps => '앱';

  @override
  String get navSchedules => '일정';

  @override
  String get navLog => '기록';

  @override
  String get navSettings => '설정';

  @override
  String get pairingTitle => '페어링';

  @override
  String get commonSave => '저장';

  @override
  String get commonRetry => '다시 시도';

  @override
  String get commonRefresh => '새로고침';

  @override
  String get commonUse => '사용';

  @override
  String get commonUnpair => '페어링 해제';

  @override
  String get commonDelete => '삭제';

  @override
  String get commonOk => '확인';

  @override
  String get commonAdd => '추가';

  @override
  String commonError(Object message) {
    return '오류: $message';
  }

  @override
  String get commonPairFirst => '먼저 기기를 페어링하세요 (설정 → 페어링).';

  @override
  String get commonPaired => '페어링됨';

  @override
  String get commonNotPaired => '페어링되지 않음';

  @override
  String commonCurrentAddress(Object address) {
    return '현재 TV 주소: $address';
  }

  @override
  String get commonTvAddress => 'TV 주소';

  @override
  String get commonTvAddressField => 'TV 주소 (http://…:4317)';

  @override
  String get commonEnterTvAddress => 'TV 주소를 입력하세요';

  @override
  String get commonAddressSaved => 'TV 주소를 저장했습니다';

  @override
  String get commonLanguage => '언어';

  @override
  String get commonSessionExpiredTitle => '세션이 만료되었습니다';

  @override
  String get commonSessionExpiredBody => '세션이 만료되었습니다. 다시 페어링하세요.';

  @override
  String get commonScanQr => 'QR 스캔';

  @override
  String get dayMon => '월';

  @override
  String get dayTue => '화';

  @override
  String get dayWed => '수';

  @override
  String get dayThu => '목';

  @override
  String get dayFri => '금';

  @override
  String get daySat => '토';

  @override
  String get daySun => '일';

  @override
  String get errNetwork => 'TV에 연결할 수 없습니다. TV 주소와 Wi-Fi 연결을 확인하세요.';

  @override
  String get errTimeout => 'TV가 제때 응답하지 않았습니다. 다시 시도하세요.';

  @override
  String get errBadResponse => 'TV가 예상하지 못한 응답을 보냈습니다.';

  @override
  String get errUnauthorized => '권한이 없습니다. 기기를 다시 페어링하세요.';

  @override
  String errHttpStatus(int code) {
    return 'TV에서 오류가 반환되었습니다 (HTTP $code).';
  }

  @override
  String get errInvalidCode => '잘못된 코드입니다. TV 화면의 숫자를 확인하세요.';

  @override
  String get errCodeUsed =>
      '이 코드는 이미 사용되었거나 만료되었습니다. 코드는 한 번만, 5분 동안만 유효합니다. TV에서 페어링을 눌러 새 코드와 QR을 받은 뒤 다시 시도하세요.';

  @override
  String get errEnterCode => '코드를 입력하세요';

  @override
  String get errScanFailed => '스캔에 실패했습니다. Wi-Fi 연결을 확인하고 다시 시도하세요.';

  @override
  String get errInvalidQr => '이 QR 코드는 TvLatch 코드가 아닙니다. TV에 표시된 코드를 스캔하세요.';

  @override
  String get errEnterPackage => '패키지 이름을 입력하세요';

  @override
  String get errNoActiveApp => 'TV에서 실행 중인 앱이 없습니다.';

  @override
  String get errInvalidRange =>
      '잘못된 시간 범위입니다. HH:MM 형식을 사용하고 종료 시간이 시작 시간보다 늦어야 합니다.';

  @override
  String get pairCodeTitle => '페어링 코드';

  @override
  String get pairCodeHint => 'TV 화면에 표시된 6자리 코드를 입력하세요.';

  @override
  String get pairShowCode => '코드 보기 (테스트 API)';

  @override
  String get pairGenerating => '생성 중…';

  @override
  String pairCodeFromTv(Object code) {
    return 'TV 코드: $code';
  }

  @override
  String get pairButton => '페어링';

  @override
  String get pairFindTv => 'TV 찾기';

  @override
  String get pairSearchNetwork => '네트워크 검색';

  @override
  String get pairScanning => '검색 중…';

  @override
  String pairScanProgress(int percent) {
    return '$percent % 확인함';
  }

  @override
  String pairFoundSubtitle(Object ip, Object version) {
    return '$ip, 버전 $version';
  }

  @override
  String pairFoundCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: 'TV $count대를 찾았습니다.',
      zero: '네트워크에서 TV를 찾지 못했습니다.',
    );
    return '$_temp0';
  }

  @override
  String get pairNoToken => '아직 페어링되지 않았습니다. TV가 필요한 기능이 꺼져 있습니다.';

  @override
  String get settingsTitle => '설정';

  @override
  String get settingsRecentAddresses => '최근 주소';

  @override
  String get settingsCurrentChip => '현재';

  @override
  String get settingsConnection => '연결';

  @override
  String get settingsTestConnection => '연결 테스트';

  @override
  String get settingsTesting => '테스트 중…';

  @override
  String get settingsConnected => '연결됨 (HTTP 200)';

  @override
  String settingsConnectedWith(Object details) {
    return '연결됨 (HTTP 200): $details';
  }

  @override
  String get settingsSession => '세션';

  @override
  String get settingsAbout => '정보';

  @override
  String get settingsAboutTagline => 'TvLatch — TV용 리모컨';

  @override
  String settingsAppVersion(Object version) {
    return '앱 버전: $version';
  }

  @override
  String get statusHeader => 'TV 상태';

  @override
  String get statusCard => '상태';

  @override
  String get statusLocked => '잠김';

  @override
  String get statusActiveApp => '실행 중인 앱';

  @override
  String get statusSince => '시작';

  @override
  String get statusLockedUntil => '잠금 해제 예정';

  @override
  String get statusHeartbeat => '마지막 신호';

  @override
  String get statusYes => '예';

  @override
  String get statusNo => '아니요';

  @override
  String get statusNoData => '상태 데이터가 없습니다.';

  @override
  String get statusNoLiveData => '실시간 데이터가 없습니다.';

  @override
  String get statusPreview => 'TV 미리보기';

  @override
  String statusAutoPreview(int seconds) {
    return '자동 ($seconds초마다)';
  }

  @override
  String get statusRefreshPreview => '미리보기 새로고침';

  @override
  String statusRefreshedAt(Object time) {
    return '새로고침: $time';
  }

  @override
  String get statusShotNoConsent => 'TV 미리보기 권한이 없습니다. 리모컨으로 승인하세요.';

  @override
  String get statusShotWarmingUp => '첫 화면을 기다리는 중… TV가 시작되고 있습니다.';

  @override
  String get statusShotError => '이미지가 없습니다. TV 연결을 확인하세요.';

  @override
  String get statusShotNone => '이미지가 없습니다.';

  @override
  String get captureActive => '미리보기 사용 중';

  @override
  String get captureWarmingUp => '화면을 기다리는 중…';

  @override
  String get captureNoConsent => 'TV에서 권한이 없습니다. 리모컨으로 승인하세요';

  @override
  String get captureUnknown => '상태를 알 수 없음';

  @override
  String get statusLive => '실시간 상태';

  @override
  String get statusGuardUptime => '가디언 실행 시간';

  @override
  String statusGuardUptimeValue(int seconds) {
    return '$seconds초';
  }

  @override
  String get statusAccessibility => '접근성';

  @override
  String get statusNoDataShort => '데이터 없음';

  @override
  String get statusLockSection => 'TV 전체 잠그기';

  @override
  String get statusLockedTitle => 'TV가 잠겨 있습니다';

  @override
  String get statusStatusCheck => '상태 확인';

  @override
  String get statusMinutes => '분';

  @override
  String get statusLockNow => '지금 잠그기';

  @override
  String get statusGrantActive => '+15분 (실행 중인 앱)';

  @override
  String get statusUnlock => '잠금 해제';

  @override
  String get appsEmpty => '앱이 없습니다. 아래 양식으로 규칙을 추가하세요.';

  @override
  String get appsAllow => '허용';

  @override
  String get appsBlock => '차단';

  @override
  String get appsLimit => '제한';

  @override
  String get appsNoRule => '규칙 없음';

  @override
  String get appsPlus15 => '+15분';

  @override
  String appsMinutesPerDay(int minutes) {
    return '하루 $minutes분';
  }

  @override
  String get appsAddRule => '규칙 추가';

  @override
  String get appsPackage => '패키지';

  @override
  String get appsPackageHint => '예: com.netflix.ninja';

  @override
  String get appsMode => '모드';

  @override
  String get appsMinutesPerDayField => '하루 사용 시간(분)';

  @override
  String get schedulesSelect => '— 선택 —';

  @override
  String get schedulesNoRanges => '시간대가 없습니다. 이 앱에는 시간 제한이 없습니다.';

  @override
  String get schedulesFrom => '시작';

  @override
  String get schedulesTo => '종료';

  @override
  String get schedulesDays => '요일';

  @override
  String get schedulesEveryDay => '매일';

  @override
  String get schedulesNoDays => '요일 없음';

  @override
  String get schedulesAddRange => '시간대 추가';

  @override
  String get schedulesDeleteRange => '시간대 삭제';

  @override
  String get schedulesSaved => '일정을 저장했습니다';

  @override
  String get logLimit => '개수';

  @override
  String logEntryCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count개 기록',
      zero: '기록 없음',
    );
    return '$_temp0';
  }

  @override
  String logError(Object message) {
    return '기록 오류: $message';
  }

  @override
  String get logVerdictAllowed => '허용됨';

  @override
  String get logVerdictBlocked => '차단됨';

  @override
  String get logReasonGlobalLock => 'TV 전체가 잠겨 있음';

  @override
  String get logReasonNoPolicy => '규칙 없음';

  @override
  String get logReasonOk => '허용됨';

  @override
  String get logReasonBlocked => '규칙에 의해 차단됨';

  @override
  String get logReasonDailyLimit => '오늘 사용 시간 초과';

  @override
  String get logReasonOutsideSchedule => '허용된 시간 외';

  @override
  String get logReasonUnknown => '알 수 없음';
}
