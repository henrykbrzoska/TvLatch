// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for Spanish Castilian (`es`).
class AppLocalizationsEs extends AppLocalizations {
  AppLocalizationsEs([String locale = 'es']) : super(locale);

  @override
  String get navStatus => 'Estado';

  @override
  String get navApps => 'Apps';

  @override
  String get navSchedules => 'Horarios';

  @override
  String get navLog => 'Registro';

  @override
  String get navSettings => 'Ajustes';

  @override
  String get pairingTitle => 'Vinculación';

  @override
  String get commonSave => 'Guardar';

  @override
  String get commonRetry => 'Reintentar';

  @override
  String get commonRefresh => 'Actualizar';

  @override
  String get commonUse => 'Usar';

  @override
  String get commonUnpair => 'Desvincular';

  @override
  String get commonDelete => 'Eliminar';

  @override
  String get commonOk => 'OK';

  @override
  String get commonAdd => 'Añadir';

  @override
  String commonError(Object message) {
    return 'Error: $message';
  }

  @override
  String get commonPairFirst =>
      'Primero vincula el dispositivo (Ajustes → Vinculación).';

  @override
  String get commonPaired => 'Vinculado';

  @override
  String get commonNotPaired => 'No vinculado';

  @override
  String commonCurrentAddress(Object address) {
    return 'Dirección actual del TV: $address';
  }

  @override
  String get commonTvAddress => 'Dirección del TV';

  @override
  String get commonTvAddressField => 'Dirección del TV (http://…:4317)';

  @override
  String get commonEnterTvAddress => 'Introduce la dirección del TV';

  @override
  String get commonAddressSaved => 'Dirección del TV guardada';

  @override
  String get commonLanguage => 'Idioma';

  @override
  String get commonSessionExpiredTitle => 'Sesión caducada';

  @override
  String get commonSessionExpiredBody =>
      'Tu sesión ha caducado. Vuelve a vincular el dispositivo.';

  @override
  String get commonScanQr => 'Escanear QR';

  @override
  String get dayMon => 'Lu';

  @override
  String get dayTue => 'Ma';

  @override
  String get dayWed => 'Mi';

  @override
  String get dayThu => 'Ju';

  @override
  String get dayFri => 'Vi';

  @override
  String get daySat => 'Sá';

  @override
  String get daySun => 'Do';

  @override
  String get errNetwork =>
      'No se puede contactar con el TV. Revisa la dirección del TV y la red Wi-Fi.';

  @override
  String get errTimeout => 'El TV no respondió a tiempo. Inténtalo de nuevo.';

  @override
  String get errBadResponse => 'El TV envió una respuesta inesperada.';

  @override
  String get errUnauthorized =>
      'No autorizado. Vuelve a vincular el dispositivo.';

  @override
  String errHttpStatus(int code) {
    return 'El TV devolvió un error (HTTP $code).';
  }

  @override
  String get errInvalidCode =>
      'Código no válido. Revisa los dígitos de la pantalla del TV.';

  @override
  String get errCodeUsed =>
      'Este código ya se usó o ha caducado. Un código sirve una sola vez y durante 5 minutos. Pulsa vincular en el TV para obtener un código y un QR nuevos y vuelve a intentarlo.';

  @override
  String get errEnterCode => 'Introduce el código';

  @override
  String get errScanFailed =>
      'El escaneo falló. Revisa la conexión Wi-Fi e inténtalo de nuevo.';

  @override
  String get errInvalidQr =>
      'Este código QR no es de TvLatch. Escanea el código que muestra el TV.';

  @override
  String get errEnterPackage => 'Introduce un paquete';

  @override
  String get errNoActiveApp => 'No hay ninguna aplicación activa en el TV.';

  @override
  String get errInvalidRange =>
      'Intervalo horario no válido. Usa HH:MM y una hora de fin posterior a la de inicio.';

  @override
  String get pairCodeTitle => 'Código de vinculación';

  @override
  String get pairCodeHint =>
      'Introduce el código de 6 dígitos que aparece en la pantalla del TV.';

  @override
  String get pairShowCode => 'Mostrar código (API de prueba)';

  @override
  String get pairGenerating => 'Generando…';

  @override
  String pairCodeFromTv(Object code) {
    return 'Código del TV: $code';
  }

  @override
  String get pairButton => 'Vincular';

  @override
  String get pairFindTv => 'Buscar el TV';

  @override
  String get pairSearchNetwork => 'Buscar en la red';

  @override
  String get pairScanning => 'Buscando…';

  @override
  String pairScanProgress(int percent) {
    return 'Revisado $percent %';
  }

  @override
  String pairFoundSubtitle(Object ip, Object version) {
    return '$ip, versión $version';
  }

  @override
  String pairFoundCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: 'Se encontraron $count TV.',
      one: 'Se encontró 1 TV.',
      zero: 'No se encontró ningún TV en la red.',
    );
    return '$_temp0';
  }

  @override
  String get pairNoToken =>
      'Aún no vinculado: las funciones que necesitan el TV están desactivadas.';

  @override
  String get settingsTitle => 'Ajustes';

  @override
  String get settingsRecentAddresses => 'Direcciones recientes';

  @override
  String get settingsCurrentChip => 'actual';

  @override
  String get settingsConnection => 'Conexión';

  @override
  String get settingsTestConnection => 'Probar conexión';

  @override
  String get settingsTesting => 'Probando…';

  @override
  String get settingsConnected => 'Conectado (HTTP 200)';

  @override
  String settingsConnectedWith(Object details) {
    return 'Conectado (HTTP 200): $details';
  }

  @override
  String get settingsSession => 'Sesión';

  @override
  String get settingsAbout => 'Acerca de';

  @override
  String get settingsAboutTagline => 'TvLatch — mando remoto para el TV';

  @override
  String settingsAppVersion(Object version) {
    return 'Versión de la app: $version';
  }

  @override
  String get statusHeader => 'Estado del TV';

  @override
  String get statusCard => 'Estado';

  @override
  String get statusLocked => 'Bloqueado';

  @override
  String get statusActiveApp => 'App activa';

  @override
  String get statusSince => 'Desde';

  @override
  String get statusLockedUntil => 'Bloqueado hasta';

  @override
  String get statusHeartbeat => 'Última señal';

  @override
  String get statusYes => 'SÍ';

  @override
  String get statusNo => 'no';

  @override
  String get statusNoData => 'No hay datos de estado.';

  @override
  String get statusNoLiveData => 'No hay datos en vivo.';

  @override
  String get statusPreview => 'Vista previa del TV';

  @override
  String statusAutoPreview(int seconds) {
    return 'Auto (cada $seconds s)';
  }

  @override
  String get statusRefreshPreview => 'Actualizar vista previa';

  @override
  String statusRefreshedAt(Object time) {
    return 'Actualizado: $time';
  }

  @override
  String get statusShotNoConsent =>
      'Sin permiso para la vista previa del TV: apruébala con el mando.';

  @override
  String get statusShotWarmingUp =>
      'Esperando el primer fotograma… el TV se está iniciando.';

  @override
  String get statusShotError => 'Sin imagen. Revisa la conexión con el TV.';

  @override
  String get statusShotNone => 'Sin imagen.';

  @override
  String get captureActive => 'Vista previa activa';

  @override
  String get captureWarmingUp => 'Esperando un fotograma…';

  @override
  String get captureNoConsent => 'Sin permiso en el TV: apruébalo con el mando';

  @override
  String get captureUnknown => 'Estado desconocido';

  @override
  String get statusLive => 'Estado en directo';

  @override
  String get statusGuardUptime => 'Tiempo activo del guardián';

  @override
  String statusGuardUptimeValue(int seconds) {
    return '$seconds s';
  }

  @override
  String get statusAccessibility => 'Accesibilidad';

  @override
  String get statusNoDataShort => 'sin datos';

  @override
  String get statusLockSection => 'Bloquear todo el TV';

  @override
  String get statusLockedTitle => 'La TV está bloqueada';

  @override
  String get statusStatusCheck => 'Comprobar estado';

  @override
  String get statusMinutes => 'Minutos';

  @override
  String get statusLockNow => 'Bloquear ahora';

  @override
  String get statusGrantActive => '+15 min (app activa)';

  @override
  String get statusUnlock => 'Desbloquear';

  @override
  String get appsEmpty =>
      'No hay aplicaciones. Añade una regla con el formulario de abajo.';

  @override
  String get appsAllow => 'Permitir';

  @override
  String get appsBlock => 'Bloquear';

  @override
  String get appsLimit => 'Límite';

  @override
  String get appsNoRule => 'Sin regla';

  @override
  String get appsPlus15 => '+15 min';

  @override
  String appsMinutesPerDay(int minutes) {
    return '$minutes min/día';
  }

  @override
  String get appsAddRule => 'Añadir regla';

  @override
  String get appsPackage => 'Paquete';

  @override
  String get appsPackageHint => 'p. ej. com.netflix.ninja';

  @override
  String get appsMode => 'Modo';

  @override
  String get appsMinutesPerDayField => 'Minutos al día';

  @override
  String get schedulesSelect => '— seleccionar —';

  @override
  String get schedulesNoRanges =>
      'No hay intervalos: la app no tiene restricciones horarias.';

  @override
  String get schedulesFrom => 'Desde';

  @override
  String get schedulesTo => 'Hasta';

  @override
  String get schedulesDays => 'Días';

  @override
  String get schedulesEveryDay => 'todos los días';

  @override
  String get schedulesNoDays => 'ningún día';

  @override
  String get schedulesAddRange => 'Añadir intervalo';

  @override
  String get schedulesDeleteRange => 'Eliminar intervalo';

  @override
  String get schedulesSaved => 'Horario guardado';

  @override
  String get logLimit => 'Límite';

  @override
  String logEntryCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count registros',
      one: '1 registro',
      zero: 'Sin registros',
    );
    return '$_temp0';
  }

  @override
  String logError(Object message) {
    return 'Error del registro: $message';
  }

  @override
  String get logVerdictAllowed => 'Permitido';

  @override
  String get logVerdictBlocked => 'Bloqueado';

  @override
  String get logReasonGlobalLock => 'Todo el TV está bloqueado';

  @override
  String get logReasonNoPolicy => 'Sin regla';

  @override
  String get logReasonOk => 'Permitido';

  @override
  String get logReasonBlocked => 'Bloqueado por regla';

  @override
  String get logReasonDailyLimit => 'Tiempo diario agotado';

  @override
  String get logReasonOutsideSchedule => 'Fuera del horario permitido';

  @override
  String get logReasonUnknown => 'Desconocido';
}
