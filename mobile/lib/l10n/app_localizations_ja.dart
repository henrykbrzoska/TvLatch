// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for Japanese (`ja`).
class AppLocalizationsJa extends AppLocalizations {
  AppLocalizationsJa([String locale = 'ja']) : super(locale);

  @override
  String get navStatus => '状態';

  @override
  String get navApps => 'アプリ';

  @override
  String get navSchedules => 'スケジュール';

  @override
  String get navLog => 'ログ';

  @override
  String get navSettings => '設定';

  @override
  String get pairingTitle => 'ペアリング';

  @override
  String get commonSave => '保存';

  @override
  String get commonRetry => '再試行';

  @override
  String get commonRefresh => '更新';

  @override
  String get commonUse => '使用';

  @override
  String get commonUnpair => 'ペアリング解除';

  @override
  String get commonDelete => '削除';

  @override
  String get commonOk => 'OK';

  @override
  String get commonAdd => '追加';

  @override
  String commonError(Object message) {
    return 'エラー: $message';
  }

  @override
  String get commonPairFirst => '先に端末をペアリングしてください（設定 → ペアリング）。';

  @override
  String get commonPaired => 'ペアリング済み';

  @override
  String get commonNotPaired => '未ペアリング';

  @override
  String commonCurrentAddress(Object address) {
    return '現在のテレビのアドレス: $address';
  }

  @override
  String get commonTvAddress => 'テレビのアドレス';

  @override
  String get commonTvAddressField => 'テレビのアドレス (http://…:4317)';

  @override
  String get commonEnterTvAddress => 'テレビのアドレスを入力してください';

  @override
  String get commonAddressSaved => 'テレビのアドレスを保存しました';

  @override
  String get commonLanguage => '言語';

  @override
  String get commonSessionExpiredTitle => 'セッションの有効期限切れ';

  @override
  String get commonSessionExpiredBody => 'セッションの有効期限が切れました。もう一度ペアリングしてください。';

  @override
  String get commonScanQr => 'QRを読み取る';

  @override
  String get dayMon => '月';

  @override
  String get dayTue => '火';

  @override
  String get dayWed => '水';

  @override
  String get dayThu => '木';

  @override
  String get dayFri => '金';

  @override
  String get daySat => '土';

  @override
  String get daySun => '日';

  @override
  String get errNetwork => 'テレビに接続できません。テレビのアドレスと Wi-Fi を確認してください。';

  @override
  String get errTimeout => 'テレビの応答がありませんでした。もう一度お試しください。';

  @override
  String get errBadResponse => 'テレビから予期しない応答がありました。';

  @override
  String get errUnauthorized => '認証されていません。端末を再度ペアリングしてください。';

  @override
  String errHttpStatus(int code) {
    return 'テレビがエラーを返しました（HTTP $code）。';
  }

  @override
  String get errInvalidCode => 'コードが正しくありません。テレビの画面の数字を確認してください。';

  @override
  String get errCodeUsed =>
      'このコードは使用済みか、有効期限が切れています。コードは1回限り、5分間のみ有効です。テレビでペアリングを押して新しいコードと QR を表示させ、もう一度お試しください。';

  @override
  String get errEnterCode => 'コードを入力してください';

  @override
  String get errScanFailed => '読み取りに失敗しました。Wi-Fi 接続を確認して、もう一度お試しください。';

  @override
  String get errInvalidQr =>
      'この QR コードは TvLatch のものではありません。テレビに表示されたコードを読み取ってください。';

  @override
  String get errEnterPackage => 'パッケージ名を入力してください';

  @override
  String get errNoActiveApp => 'テレビで実行中のアプリがありません。';

  @override
  String get errInvalidRange => '時間の範囲が正しくありません。HH:MM 形式で、終了時刻を開始時刻より後にしてください。';

  @override
  String get pairCodeTitle => 'ペアリングコード';

  @override
  String get pairCodeHint => 'テレビの画面に表示された6桁のコードを入力してください。';

  @override
  String get pairShowCode => 'コードを表示（テスト API）';

  @override
  String get pairGenerating => '生成中…';

  @override
  String pairCodeFromTv(Object code) {
    return 'テレビのコード: $code';
  }

  @override
  String get pairButton => 'ペアリング';

  @override
  String get pairFindTv => 'テレビを探す';

  @override
  String get pairSearchNetwork => 'ネットワークを検索';

  @override
  String get pairScanning => '検索中…';

  @override
  String pairScanProgress(int percent) {
    return '$percent % 確認済み';
  }

  @override
  String pairFoundSubtitle(Object ip, Object version) {
    return '$ip、バージョン $version';
  }

  @override
  String pairFoundCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count 台のテレビが見つかりました。',
      zero: 'ネットワーク上にテレビが見つかりません。',
    );
    return '$_temp0';
  }

  @override
  String get pairNoToken => 'まだペアリングされていません。テレビが必要な機能はオフになっています。';

  @override
  String get settingsTitle => '設定';

  @override
  String get settingsRecentAddresses => '最近のアドレス';

  @override
  String get settingsCurrentChip => '現在';

  @override
  String get settingsConnection => '接続';

  @override
  String get settingsTestConnection => '接続をテスト';

  @override
  String get settingsTesting => 'テスト中…';

  @override
  String get settingsConnected => '接続済み (HTTP 200)';

  @override
  String settingsConnectedWith(Object details) {
    return '接続済み (HTTP 200): $details';
  }

  @override
  String get settingsSession => 'セッション';

  @override
  String get settingsAbout => '情報';

  @override
  String get settingsAboutTagline => 'TvLatch — テレビ用リモコン';

  @override
  String settingsAppVersion(Object version) {
    return 'アプリのバージョン: $version';
  }

  @override
  String get statusHeader => 'テレビの状態';

  @override
  String get statusCard => '状態';

  @override
  String get statusLocked => 'ロック中';

  @override
  String get statusActiveApp => '使用中のアプリ';

  @override
  String get statusSince => '開始';

  @override
  String get statusLockedUntil => 'ロック期限';

  @override
  String get statusHeartbeat => '最終通信';

  @override
  String get statusYes => 'はい';

  @override
  String get statusNo => 'いいえ';

  @override
  String get statusNoData => '状態データがありません。';

  @override
  String get statusNoLiveData => 'リアルタイムデータがありません。';

  @override
  String get statusPreview => 'テレビのプレビュー';

  @override
  String statusAutoPreview(int seconds) {
    return '自動（$seconds 秒ごと）';
  }

  @override
  String get statusRefreshPreview => 'プレビューを更新';

  @override
  String statusRefreshedAt(Object time) {
    return '更新: $time';
  }

  @override
  String get statusShotNoConsent => 'テレビでプレビューが許可されていません。リモコンで承認してください。';

  @override
  String get statusShotWarmingUp => '最初のフレームを待っています…テレビを起動中です。';

  @override
  String get statusShotError => '画像がありません。テレビへの接続を確認してください。';

  @override
  String get statusShotNone => '画像がありません。';

  @override
  String get captureActive => 'プレビュー有効';

  @override
  String get captureWarmingUp => 'フレームを待っています…';

  @override
  String get captureNoConsent => 'テレビで許可されていません。リモコンで承認してください';

  @override
  String get captureUnknown => '状態不明';

  @override
  String get statusLive => 'リアルタイム状態';

  @override
  String get statusGuardUptime => 'ガードの稼働時間';

  @override
  String statusGuardUptimeValue(int seconds) {
    return '$seconds 秒';
  }

  @override
  String get statusAccessibility => 'アクセシビリティ';

  @override
  String get statusNoDataShort => 'データなし';

  @override
  String get statusLockSection => 'テレビ全体をロック';

  @override
  String get statusLockedTitle => 'テレビはロック中';

  @override
  String get statusStatusCheck => '状態を確認';

  @override
  String get statusMinutes => '分';

  @override
  String get statusLockNow => '今すぐロック';

  @override
  String get statusGrantActive => '+15 分（使用中のアプリ）';

  @override
  String get statusUnlock => 'ロック解除';

  @override
  String get appsEmpty => 'アプリがありません。下のフォームからルールを追加してください。';

  @override
  String get appsAllow => '許可';

  @override
  String get appsBlock => 'ブロック';

  @override
  String get appsLimit => '制限';

  @override
  String get appsNoRule => 'ルールなし';

  @override
  String get appsPlus15 => '+15 分';

  @override
  String appsMinutesPerDay(int minutes) {
    return '1日 $minutes 分';
  }

  @override
  String get appsAddRule => 'ルールを追加';

  @override
  String get appsPackage => 'パッケージ';

  @override
  String get appsPackageHint => '例: com.netflix.ninja';

  @override
  String get appsMode => 'モード';

  @override
  String get appsMinutesPerDayField => '1日あたりの分数';

  @override
  String get schedulesSelect => '— 選択 —';

  @override
  String get schedulesNoRanges => '時間帯がありません。このアプリには時間制限はありません。';

  @override
  String get schedulesFrom => '開始';

  @override
  String get schedulesTo => '終了';

  @override
  String get schedulesDays => '曜日';

  @override
  String get schedulesEveryDay => '毎日';

  @override
  String get schedulesNoDays => '曜日なし';

  @override
  String get schedulesAddRange => '時間帯を追加';

  @override
  String get schedulesDeleteRange => '時間帯を削除';

  @override
  String get schedulesSaved => 'スケジュールを保存しました';

  @override
  String get logLimit => '件数';

  @override
  String logEntryCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count 件',
      zero: '記録はありません',
    );
    return '$_temp0';
  }

  @override
  String logError(Object message) {
    return 'ログのエラー: $message';
  }

  @override
  String get logVerdictAllowed => '許可';

  @override
  String get logVerdictBlocked => 'ブロック';

  @override
  String get logReasonGlobalLock => 'テレビ全体がロック中';

  @override
  String get logReasonNoPolicy => 'ルールなし';

  @override
  String get logReasonOk => '許可';

  @override
  String get logReasonBlocked => 'ルールによりブロック';

  @override
  String get logReasonDailyLimit => '本日の利用時間を超過';

  @override
  String get logReasonOutsideSchedule => '許可された時間外';

  @override
  String get logReasonUnknown => '不明';
}
