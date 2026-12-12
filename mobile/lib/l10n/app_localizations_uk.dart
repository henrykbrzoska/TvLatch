// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for Ukrainian (`uk`).
class AppLocalizationsUk extends AppLocalizations {
  AppLocalizationsUk([String locale = 'uk']) : super(locale);

  @override
  String get navStatus => 'Стан';

  @override
  String get navApps => 'Застосунки';

  @override
  String get navSchedules => 'Розклади';

  @override
  String get navLog => 'Журнал';

  @override
  String get navSettings => 'Налаштування';

  @override
  String get pairingTitle => 'Сполучення';

  @override
  String get commonSave => 'Зберегти';

  @override
  String get commonRetry => 'Повторити';

  @override
  String get commonRefresh => 'Оновити';

  @override
  String get commonUse => 'Використати';

  @override
  String get commonUnpair => 'Роз’єднати';

  @override
  String get commonDelete => 'Видалити';

  @override
  String get commonOk => 'OK';

  @override
  String get commonAdd => 'Додати';

  @override
  String commonError(Object message) {
    return 'Помилка: $message';
  }

  @override
  String get commonPairFirst =>
      'Спочатку сполучіть пристрій (Налаштування → Сполучення).';

  @override
  String get commonPaired => 'Сполучено';

  @override
  String get commonNotPaired => 'Не сполучено';

  @override
  String commonCurrentAddress(Object address) {
    return 'Поточна адреса телевізора: $address';
  }

  @override
  String get commonTvAddress => 'Адреса телевізора';

  @override
  String get commonTvAddressField => 'Адреса телевізора (http://…:4317)';

  @override
  String get commonEnterTvAddress => 'Введіть адресу телевізора';

  @override
  String get commonAddressSaved => 'Адресу телевізора збережено';

  @override
  String get commonLanguage => 'Мова';

  @override
  String get commonSessionExpiredTitle => 'Сеанс завершився';

  @override
  String get commonSessionExpiredBody =>
      'Ваш сеанс завершився. Сполучіть пристрій знову.';

  @override
  String get commonScanQr => 'Сканувати QR';

  @override
  String get dayMon => 'Пн';

  @override
  String get dayTue => 'Вт';

  @override
  String get dayWed => 'Ср';

  @override
  String get dayThu => 'Чт';

  @override
  String get dayFri => 'Пт';

  @override
  String get daySat => 'Сб';

  @override
  String get daySun => 'Нд';

  @override
  String get errNetwork =>
      'Не вдається зв’язатися з телевізором. Перевірте адресу та Wi-Fi.';

  @override
  String get errTimeout => 'Телевізор не відповів вчасно. Спробуйте ще раз.';

  @override
  String get errBadResponse => 'Телевізор надіслав неочікувану відповідь.';

  @override
  String get errUnauthorized => 'Немає доступу. Сполучіть пристрій знову.';

  @override
  String errHttpStatus(int code) {
    return 'Телевізор повернув помилку (HTTP $code).';
  }

  @override
  String get errInvalidCode =>
      'Невірний код. Перевірте цифри на екрані телевізора.';

  @override
  String get errCodeUsed =>
      'Цей код уже використано або він минув. Код працює лише раз і 5 хвилин. Натисніть сполучення на телевізорі, щоб отримати новий код і QR, а потім спробуйте знову.';

  @override
  String get errEnterCode => 'Введіть код';

  @override
  String get errScanFailed =>
      'Сканування не вдалося. Перевірте Wi-Fi і спробуйте ще раз.';

  @override
  String get errInvalidQr =>
      'Цей QR-код не з TvLatch. Відскануйте код, який показано на телевізорі.';

  @override
  String get errEnterPackage => 'Введіть назву пакета';

  @override
  String get errNoActiveApp => 'На телевізорі немає активного застосунку.';

  @override
  String get errInvalidRange =>
      'Невірний проміжок часу. Використовуйте ГГ:ХХ, а час завершення має бути пізніше за початок.';

  @override
  String get pairCodeTitle => 'Код сполучення';

  @override
  String get pairCodeHint => 'Введіть 6-значний код з екрана телевізора.';

  @override
  String get pairShowCode => 'Показати код (тестовий API)';

  @override
  String get pairGenerating => 'Створення…';

  @override
  String pairCodeFromTv(Object code) {
    return 'Код з телевізора: $code';
  }

  @override
  String get pairButton => 'Сполучити';

  @override
  String get pairFindTv => 'Знайти телевізор';

  @override
  String get pairSearchNetwork => 'Шукати в мережі';

  @override
  String get pairScanning => 'Пошук…';

  @override
  String pairScanProgress(int percent) {
    return 'Перевірено $percent %';
  }

  @override
  String pairFoundSubtitle(Object ip, Object version) {
    return '$ip, версія $version';
  }

  @override
  String pairFoundCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: 'Знайдено $count телевізора.',
      many: 'Знайдено $count телевізорів.',
      few: 'Знайдено $count телевізори.',
      one: 'Знайдено $count телевізор.',
      zero: 'Телевізорів у мережі не знайдено.',
    );
    return '$_temp0';
  }

  @override
  String get pairNoToken =>
      'Ще не сполучено: функції, що потребують телевізора, вимкнено.';

  @override
  String get settingsTitle => 'Налаштування';

  @override
  String get settingsRecentAddresses => 'Нещодавні адреси';

  @override
  String get settingsCurrentChip => 'поточна';

  @override
  String get settingsConnection => 'З’єднання';

  @override
  String get settingsTestConnection => 'Перевірити з’єднання';

  @override
  String get settingsTesting => 'Перевірка…';

  @override
  String get settingsConnected => 'Підключено (HTTP 200)';

  @override
  String settingsConnectedWith(Object details) {
    return 'Підключено (HTTP 200): $details';
  }

  @override
  String get settingsSession => 'Сеанс';

  @override
  String get settingsAbout => 'Про застосунок';

  @override
  String get settingsAboutTagline => 'TvLatch — пульт для телевізора';

  @override
  String settingsAppVersion(Object version) {
    return 'Версія застосунку: $version';
  }

  @override
  String get statusHeader => 'Стан телевізора';

  @override
  String get statusCard => 'Стан';

  @override
  String get statusLocked => 'Заблоковано';

  @override
  String get statusActiveApp => 'Активний застосунок';

  @override
  String get statusSince => 'З';

  @override
  String get statusLockedUntil => 'Заблоковано до';

  @override
  String get statusHeartbeat => 'Останній сигнал';

  @override
  String get statusYes => 'ТАК';

  @override
  String get statusNo => 'ні';

  @override
  String get statusNoData => 'Немає даних про стан.';

  @override
  String get statusNoLiveData => 'Немає даних наживо.';

  @override
  String get statusPreview => 'Перегляд телевізора';

  @override
  String statusAutoPreview(int seconds) {
    return 'Авто (кожні $seconds с)';
  }

  @override
  String get statusRefreshPreview => 'Оновити перегляд';

  @override
  String statusRefreshedAt(Object time) {
    return 'Оновлено: $time';
  }

  @override
  String get statusShotNoConsent =>
      'Немає дозволу на перегляд телевізора — підтвердьте його пультом.';

  @override
  String get statusShotWarmingUp =>
      'Очікування першого кадру… телевізор запускається.';

  @override
  String get statusShotError =>
      'Немає зображення. Перевірте з’єднання з телевізором.';

  @override
  String get statusShotNone => 'Немає зображення.';

  @override
  String get captureActive => 'Перегляд активний';

  @override
  String get captureWarmingUp => 'Очікування кадру…';

  @override
  String get captureNoConsent =>
      'Немає дозволу на телевізорі — підтвердьте пультом';

  @override
  String get captureUnknown => 'Стан невідомий';

  @override
  String get statusLive => 'Стан наживо';

  @override
  String get statusGuardUptime => 'Час роботи охоронця';

  @override
  String statusGuardUptimeValue(int seconds) {
    return '$seconds с';
  }

  @override
  String get statusAccessibility => 'Доступність';

  @override
  String get statusNoDataShort => 'немає даних';

  @override
  String get statusLockSection => 'Заблокувати весь телевізор';

  @override
  String get statusLockedTitle => 'Телевізор заблоковано';

  @override
  String get statusStatusCheck => 'Перевірити статус';

  @override
  String get statusMinutes => 'Хвилини';

  @override
  String get statusLockNow => 'Заблокувати зараз';

  @override
  String get statusGrantActive => '+15 хв (активний застосунок)';

  @override
  String get statusUnlock => 'Розблокувати';

  @override
  String get appsEmpty => 'Застосунків немає. Додайте правило у формі нижче.';

  @override
  String get appsAllow => 'Дозволити';

  @override
  String get appsBlock => 'Заблокувати';

  @override
  String get appsLimit => 'Ліміт';

  @override
  String get appsNoRule => 'Немає правила';

  @override
  String get appsPlus15 => '+15 хв';

  @override
  String appsMinutesPerDay(int minutes) {
    return '$minutes хв/день';
  }

  @override
  String get appsAddRule => 'Додати правило';

  @override
  String get appsPackage => 'Пакет';

  @override
  String get appsPackageHint => 'напр. com.netflix.ninja';

  @override
  String get appsMode => 'Режим';

  @override
  String get appsMinutesPerDayField => 'Хвилин на день';

  @override
  String get schedulesSelect => '— оберіть —';

  @override
  String get schedulesNoRanges =>
      'Проміжків немає — застосунок без обмежень за часом.';

  @override
  String get schedulesFrom => 'З';

  @override
  String get schedulesTo => 'До';

  @override
  String get schedulesDays => 'Дні';

  @override
  String get schedulesEveryDay => 'щодня';

  @override
  String get schedulesNoDays => 'немає днів';

  @override
  String get schedulesAddRange => 'Додати проміжок';

  @override
  String get schedulesDeleteRange => 'Видалити проміжок';

  @override
  String get schedulesSaved => 'Розклад збережено';

  @override
  String get logLimit => 'Ліміт';

  @override
  String logEntryCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count запису',
      many: '$count записів',
      few: '$count записи',
      one: '$count запис',
      zero: 'Немає записів',
    );
    return '$_temp0';
  }

  @override
  String logError(Object message) {
    return 'Помилка журналу: $message';
  }

  @override
  String get logVerdictAllowed => 'Дозволено';

  @override
  String get logVerdictBlocked => 'Заблоковано';

  @override
  String get logReasonGlobalLock => 'Весь телевізор заблоковано';

  @override
  String get logReasonNoPolicy => 'Немає правила';

  @override
  String get logReasonOk => 'Дозволено';

  @override
  String get logReasonBlocked => 'Заблоковано правилом';

  @override
  String get logReasonDailyLimit => 'Денний ліміт вичерпано';

  @override
  String get logReasonOutsideSchedule => 'Поза дозволеним часом';

  @override
  String get logReasonUnknown => 'Невідомо';
}
