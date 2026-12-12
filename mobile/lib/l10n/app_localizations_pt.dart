// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for Portuguese (`pt`).
class AppLocalizationsPt extends AppLocalizations {
  AppLocalizationsPt([String locale = 'pt']) : super(locale);

  @override
  String get navStatus => 'Status';

  @override
  String get navApps => 'Apps';

  @override
  String get navSchedules => 'Horários';

  @override
  String get navLog => 'Registro';

  @override
  String get navSettings => 'Configurações';

  @override
  String get pairingTitle => 'Pareamento';

  @override
  String get commonSave => 'Salvar';

  @override
  String get commonRetry => 'Tentar novamente';

  @override
  String get commonRefresh => 'Atualizar';

  @override
  String get commonUse => 'Usar';

  @override
  String get commonUnpair => 'Desparear';

  @override
  String get commonDelete => 'Excluir';

  @override
  String get commonOk => 'OK';

  @override
  String get commonAdd => 'Adicionar';

  @override
  String commonError(Object message) {
    return 'Erro: $message';
  }

  @override
  String get commonPairFirst =>
      'Pareie o dispositivo primeiro (Configurações → Pareamento).';

  @override
  String get commonPaired => 'Pareado';

  @override
  String get commonNotPaired => 'Não pareado';

  @override
  String commonCurrentAddress(Object address) {
    return 'Endereço atual da TV: $address';
  }

  @override
  String get commonTvAddress => 'Endereço da TV';

  @override
  String get commonTvAddressField => 'Endereço da TV (http://…:4317)';

  @override
  String get commonEnterTvAddress => 'Informe o endereço da TV';

  @override
  String get commonAddressSaved => 'Endereço da TV salvo';

  @override
  String get commonLanguage => 'Idioma';

  @override
  String get commonSessionExpiredTitle => 'Sessão expirada';

  @override
  String get commonSessionExpiredBody =>
      'Sua sessão expirou. Pareie novamente.';

  @override
  String get commonScanQr => 'Ler QR';

  @override
  String get dayMon => 'Seg';

  @override
  String get dayTue => 'Ter';

  @override
  String get dayWed => 'Qua';

  @override
  String get dayThu => 'Qui';

  @override
  String get dayFri => 'Sex';

  @override
  String get daySat => 'Sáb';

  @override
  String get daySun => 'Dom';

  @override
  String get errNetwork =>
      'Não foi possível acessar a TV. Verifique o endereço da TV e o Wi-Fi.';

  @override
  String get errTimeout => 'A TV não respondeu a tempo. Tente novamente.';

  @override
  String get errBadResponse => 'A TV enviou uma resposta inesperada.';

  @override
  String get errUnauthorized =>
      'Não autorizado. Pareie o dispositivo novamente.';

  @override
  String errHttpStatus(int code) {
    return 'A TV retornou um erro (HTTP $code).';
  }

  @override
  String get errInvalidCode =>
      'Código inválido. Confira os números na tela da TV.';

  @override
  String get errCodeUsed =>
      'Este código já foi usado ou expirou. Um código funciona apenas uma vez e por 5 minutos. Toque em parear na TV para gerar um novo código e QR, depois tente novamente.';

  @override
  String get errEnterCode => 'Informe o código';

  @override
  String get errScanFailed =>
      'A leitura falhou. Verifique a conexão Wi-Fi e tente novamente.';

  @override
  String get errInvalidQr =>
      'Este QR code não é do TvLatch. Leia o código mostrado na TV.';

  @override
  String get errEnterPackage => 'Informe um pacote';

  @override
  String get errNoActiveApp => 'Nenhum app ativo na TV.';

  @override
  String get errInvalidRange =>
      'Intervalo de horário inválido. Use HH:MM e um horário final posterior ao inicial.';

  @override
  String get pairCodeTitle => 'Código de pareamento';

  @override
  String get pairCodeHint =>
      'Informe o código de 6 dígitos mostrado na tela da TV.';

  @override
  String get pairShowCode => 'Mostrar código (API de teste)';

  @override
  String get pairGenerating => 'Gerando…';

  @override
  String pairCodeFromTv(Object code) {
    return 'Código da TV: $code';
  }

  @override
  String get pairButton => 'Parear';

  @override
  String get pairFindTv => 'Encontrar a TV';

  @override
  String get pairSearchNetwork => 'Buscar na rede';

  @override
  String get pairScanning => 'Buscando…';

  @override
  String pairScanProgress(int percent) {
    return 'Verificado $percent %';
  }

  @override
  String pairFoundSubtitle(Object ip, Object version) {
    return '$ip, versão $version';
  }

  @override
  String pairFoundCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count TVs encontradas.',
      one: '1 TV encontrada.',
      zero: 'Nenhuma TV encontrada na rede.',
    );
    return '$_temp0';
  }

  @override
  String get pairNoToken =>
      'Ainda não pareado: os recursos que precisam da TV estão desativados.';

  @override
  String get settingsTitle => 'Configurações';

  @override
  String get settingsRecentAddresses => 'Endereços recentes';

  @override
  String get settingsCurrentChip => 'atual';

  @override
  String get settingsConnection => 'Conexão';

  @override
  String get settingsTestConnection => 'Testar conexão';

  @override
  String get settingsTesting => 'Testando…';

  @override
  String get settingsConnected => 'Conectado (HTTP 200)';

  @override
  String settingsConnectedWith(Object details) {
    return 'Conectado (HTTP 200): $details';
  }

  @override
  String get settingsSession => 'Sessão';

  @override
  String get settingsAbout => 'Sobre';

  @override
  String get settingsAboutTagline => 'TvLatch — controle remoto para a TV';

  @override
  String settingsAppVersion(Object version) {
    return 'Versão do app: $version';
  }

  @override
  String get statusHeader => 'Status da TV';

  @override
  String get statusCard => 'Status';

  @override
  String get statusLocked => 'Bloqueada';

  @override
  String get statusActiveApp => 'App ativo';

  @override
  String get statusSince => 'Desde';

  @override
  String get statusLockedUntil => 'Bloqueada até';

  @override
  String get statusHeartbeat => 'Último sinal';

  @override
  String get statusYes => 'SIM';

  @override
  String get statusNo => 'não';

  @override
  String get statusNoData => 'Sem dados de status.';

  @override
  String get statusNoLiveData => 'Sem dados ao vivo.';

  @override
  String get statusPreview => 'Pré-visualização da TV';

  @override
  String statusAutoPreview(int seconds) {
    return 'Automático (a cada $seconds s)';
  }

  @override
  String get statusRefreshPreview => 'Atualizar pré-visualização';

  @override
  String statusRefreshedAt(Object time) {
    return 'Atualizado: $time';
  }

  @override
  String get statusShotNoConsent =>
      'Sem permissão para a pré-visualização na TV — aprove com o controle remoto.';

  @override
  String get statusShotWarmingUp =>
      'Aguardando o primeiro quadro… a TV está iniciando.';

  @override
  String get statusShotError => 'Sem imagem. Verifique a conexão com a TV.';

  @override
  String get statusShotNone => 'Sem imagem.';

  @override
  String get captureActive => 'Pré-visualização ativa';

  @override
  String get captureWarmingUp => 'Aguardando um quadro…';

  @override
  String get captureNoConsent =>
      'Sem permissão na TV — aprove com o controle remoto';

  @override
  String get captureUnknown => 'Estado desconhecido';

  @override
  String get statusLive => 'Estado ao vivo';

  @override
  String get statusGuardUptime => 'Tempo ativo do guardião';

  @override
  String statusGuardUptimeValue(int seconds) {
    return '$seconds s';
  }

  @override
  String get statusAccessibility => 'Acessibilidade';

  @override
  String get statusNoDataShort => 'sem dados';

  @override
  String get statusLockSection => 'Bloquear a TV inteira';

  @override
  String get statusLockedTitle => 'A TV está bloqueada';

  @override
  String get statusStatusCheck => 'Verificar estado';

  @override
  String get statusMinutes => 'Minutos';

  @override
  String get statusLockNow => 'Bloquear agora';

  @override
  String get statusGrantActive => '+15 min (app ativo)';

  @override
  String get statusUnlock => 'Desbloquear';

  @override
  String get appsEmpty =>
      'Nenhum app. Adicione uma regra com o formulário abaixo.';

  @override
  String get appsAllow => 'Permitir';

  @override
  String get appsBlock => 'Bloquear';

  @override
  String get appsLimit => 'Limite';

  @override
  String get appsNoRule => 'Sem regra';

  @override
  String get appsPlus15 => '+15 min';

  @override
  String appsMinutesPerDay(int minutes) {
    return '$minutes min/dia';
  }

  @override
  String get appsAddRule => 'Adicionar regra';

  @override
  String get appsPackage => 'Pacote';

  @override
  String get appsPackageHint => 'ex.: com.netflix.ninja';

  @override
  String get appsMode => 'Modo';

  @override
  String get appsMinutesPerDayField => 'Minutos por dia';

  @override
  String get schedulesSelect => '— selecionar —';

  @override
  String get schedulesNoRanges =>
      'Nenhum intervalo — o app não tem restrições de horário.';

  @override
  String get schedulesFrom => 'De';

  @override
  String get schedulesTo => 'Até';

  @override
  String get schedulesDays => 'Dias';

  @override
  String get schedulesEveryDay => 'todos os dias';

  @override
  String get schedulesNoDays => 'nenhum dia';

  @override
  String get schedulesAddRange => 'Adicionar intervalo';

  @override
  String get schedulesDeleteRange => 'Excluir intervalo';

  @override
  String get schedulesSaved => 'Horário salvo';

  @override
  String get logLimit => 'Limite';

  @override
  String logEntryCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count registros',
      one: '1 registro',
      zero: 'Nenhum registro',
    );
    return '$_temp0';
  }

  @override
  String logError(Object message) {
    return 'Erro no registro: $message';
  }

  @override
  String get logVerdictAllowed => 'Permitido';

  @override
  String get logVerdictBlocked => 'Bloqueado';

  @override
  String get logReasonGlobalLock => 'A TV inteira está bloqueada';

  @override
  String get logReasonNoPolicy => 'Sem regra';

  @override
  String get logReasonOk => 'Permitido';

  @override
  String get logReasonBlocked => 'Bloqueado por regra';

  @override
  String get logReasonDailyLimit => 'Tempo diário esgotado';

  @override
  String get logReasonOutsideSchedule => 'Fora do horário permitido';

  @override
  String get logReasonUnknown => 'Desconhecido';
}
