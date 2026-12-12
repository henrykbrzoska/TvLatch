// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for Chinese (`zh`).
class AppLocalizationsZh extends AppLocalizations {
  AppLocalizationsZh([String locale = 'zh']) : super(locale);

  @override
  String get navStatus => '状态';

  @override
  String get navApps => '应用';

  @override
  String get navSchedules => '时间表';

  @override
  String get navLog => '日志';

  @override
  String get navSettings => '设置';

  @override
  String get pairingTitle => '配对';

  @override
  String get commonSave => '保存';

  @override
  String get commonRetry => '重试';

  @override
  String get commonRefresh => '刷新';

  @override
  String get commonUse => '使用';

  @override
  String get commonUnpair => '取消配对';

  @override
  String get commonDelete => '删除';

  @override
  String get commonOk => '确定';

  @override
  String get commonAdd => '添加';

  @override
  String commonError(Object message) {
    return '错误：$message';
  }

  @override
  String get commonPairFirst => '请先配对设备（设置 → 配对）。';

  @override
  String get commonPaired => '已配对';

  @override
  String get commonNotPaired => '未配对';

  @override
  String commonCurrentAddress(Object address) {
    return '电视当前地址：$address';
  }

  @override
  String get commonTvAddress => '电视地址';

  @override
  String get commonTvAddressField => '电视地址 (http://…:4317)';

  @override
  String get commonEnterTvAddress => '请输入电视地址';

  @override
  String get commonAddressSaved => '电视地址已保存';

  @override
  String get commonLanguage => '语言';

  @override
  String get commonSessionExpiredTitle => '会话已过期';

  @override
  String get commonSessionExpiredBody => '您的会话已过期，请重新配对。';

  @override
  String get commonScanQr => '扫描二维码';

  @override
  String get dayMon => '周一';

  @override
  String get dayTue => '周二';

  @override
  String get dayWed => '周三';

  @override
  String get dayThu => '周四';

  @override
  String get dayFri => '周五';

  @override
  String get daySat => '周六';

  @override
  String get daySun => '周日';

  @override
  String get errNetwork => '无法连接电视。请检查电视地址和 Wi-Fi 网络。';

  @override
  String get errTimeout => '电视没有及时响应，请重试。';

  @override
  String get errBadResponse => '电视返回了异常的响应。';

  @override
  String get errUnauthorized => '未授权。请重新配对设备。';

  @override
  String errHttpStatus(int code) {
    return '电视返回了错误（HTTP $code）。';
  }

  @override
  String get errInvalidCode => '代码无效。请核对电视屏幕上的数字。';

  @override
  String get errCodeUsed =>
      '此代码已被使用或已过期。代码只能使用一次，有效期为 5 分钟。请在电视上按下配对以获取新的代码和二维码，然后重试。';

  @override
  String get errEnterCode => '请输入代码';

  @override
  String get errScanFailed => '扫描失败。请检查 Wi-Fi 连接后重试。';

  @override
  String get errInvalidQr => '此二维码不是 TvLatch 的二维码。请扫描电视上显示的代码。';

  @override
  String get errEnterPackage => '请输入应用包名';

  @override
  String get errNoActiveApp => '电视上没有正在运行的应用。';

  @override
  String get errInvalidRange => '时间范围无效。请使用 HH:MM 格式，且结束时间要晚于开始时间。';

  @override
  String get pairCodeTitle => '配对代码';

  @override
  String get pairCodeHint => '请输入电视屏幕上显示的 6 位代码。';

  @override
  String get pairShowCode => '显示代码（测试 API）';

  @override
  String get pairGenerating => '生成中…';

  @override
  String pairCodeFromTv(Object code) {
    return '电视代码：$code';
  }

  @override
  String get pairButton => '配对';

  @override
  String get pairFindTv => '查找电视';

  @override
  String get pairSearchNetwork => '搜索网络';

  @override
  String get pairScanning => '搜索中…';

  @override
  String pairScanProgress(int percent) {
    return '已检查 $percent %';
  }

  @override
  String pairFoundSubtitle(Object ip, Object version) {
    return '$ip，版本 $version';
  }

  @override
  String pairFoundCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '已找到 $count 台电视。',
      zero: '网络中未找到电视。',
    );
    return '$_temp0';
  }

  @override
  String get pairNoToken => '尚未配对：需要电视的功能已关闭。';

  @override
  String get settingsTitle => '设置';

  @override
  String get settingsRecentAddresses => '最近使用的地址';

  @override
  String get settingsCurrentChip => '当前';

  @override
  String get settingsConnection => '连接';

  @override
  String get settingsTestConnection => '测试连接';

  @override
  String get settingsTesting => '测试中…';

  @override
  String get settingsConnected => '已连接（HTTP 200）';

  @override
  String settingsConnectedWith(Object details) {
    return '已连接（HTTP 200）：$details';
  }

  @override
  String get settingsSession => '会话';

  @override
  String get settingsAbout => '关于';

  @override
  String get settingsAboutTagline => 'TvLatch — 电视遥控器';

  @override
  String settingsAppVersion(Object version) {
    return '应用版本：$version';
  }

  @override
  String get statusHeader => '电视状态';

  @override
  String get statusCard => '状态';

  @override
  String get statusLocked => '已锁定';

  @override
  String get statusActiveApp => '当前应用';

  @override
  String get statusSince => '开始于';

  @override
  String get statusLockedUntil => '锁定至';

  @override
  String get statusHeartbeat => '最后心跳';

  @override
  String get statusYes => '是';

  @override
  String get statusNo => '否';

  @override
  String get statusNoData => '没有状态数据。';

  @override
  String get statusNoLiveData => '没有实时数据。';

  @override
  String get statusPreview => '电视预览';

  @override
  String statusAutoPreview(int seconds) {
    return '自动（每 $seconds 秒）';
  }

  @override
  String get statusRefreshPreview => '刷新预览';

  @override
  String statusRefreshedAt(Object time) {
    return '刷新时间：$time';
  }

  @override
  String get statusShotNoConsent => '未允许电视预览——请用遥控器确认。';

  @override
  String get statusShotWarmingUp => '等待第一帧画面……电视正在启动。';

  @override
  String get statusShotError => '无图像。请检查与电视的连接。';

  @override
  String get statusShotNone => '无图像。';

  @override
  String get captureActive => '预览已开启';

  @override
  String get captureWarmingUp => '等待画面……';

  @override
  String get captureNoConsent => '电视未授权——请用遥控器确认';

  @override
  String get captureUnknown => '状态未知';

  @override
  String get statusLive => '实时状态';

  @override
  String get statusGuardUptime => '守护运行时间';

  @override
  String statusGuardUptimeValue(int seconds) {
    return '$seconds 秒';
  }

  @override
  String get statusAccessibility => '无障碍服务';

  @override
  String get statusNoDataShort => '无数据';

  @override
  String get statusLockSection => '锁定整台电视';

  @override
  String get statusLockedTitle => '电视已锁定';

  @override
  String get statusStatusCheck => '检查状态';

  @override
  String get statusMinutes => '分钟';

  @override
  String get statusLockNow => '立即锁定';

  @override
  String get statusGrantActive => '+15 分钟（当前应用）';

  @override
  String get statusUnlock => '解锁';

  @override
  String get appsEmpty => '暂无应用。请使用下方表单添加规则。';

  @override
  String get appsAllow => '允许';

  @override
  String get appsBlock => '禁止';

  @override
  String get appsLimit => '限时';

  @override
  String get appsNoRule => '无规则';

  @override
  String get appsPlus15 => '+15 分钟';

  @override
  String appsMinutesPerDay(int minutes) {
    return '每天 $minutes 分钟';
  }

  @override
  String get appsAddRule => '添加规则';

  @override
  String get appsPackage => '应用包名';

  @override
  String get appsPackageHint => '例如 com.netflix.ninja';

  @override
  String get appsMode => '模式';

  @override
  String get appsMinutesPerDayField => '每天分钟数';

  @override
  String get schedulesSelect => '— 请选择 —';

  @override
  String get schedulesNoRanges => '没有时间段——该应用没有时间限制。';

  @override
  String get schedulesFrom => '开始';

  @override
  String get schedulesTo => '结束';

  @override
  String get schedulesDays => '星期';

  @override
  String get schedulesEveryDay => '每天';

  @override
  String get schedulesNoDays => '无';

  @override
  String get schedulesAddRange => '添加时间段';

  @override
  String get schedulesDeleteRange => '删除时间段';

  @override
  String get schedulesSaved => '时间表已保存';

  @override
  String get logLimit => '限制';

  @override
  String logEntryCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count 条记录',
      zero: '没有记录',
    );
    return '$_temp0';
  }

  @override
  String logError(Object message) {
    return '日志错误：$message';
  }

  @override
  String get logVerdictAllowed => '已允许';

  @override
  String get logVerdictBlocked => '已禁止';

  @override
  String get logReasonGlobalLock => '整台电视已锁定';

  @override
  String get logReasonNoPolicy => '无规则';

  @override
  String get logReasonOk => '已允许';

  @override
  String get logReasonBlocked => '规则禁止';

  @override
  String get logReasonDailyLimit => '今日时间已用完';

  @override
  String get logReasonOutsideSchedule => '不在允许时段内';

  @override
  String get logReasonUnknown => '未知';
}
