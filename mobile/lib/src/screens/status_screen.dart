import 'dart:async';
import 'dart:typed_data';

import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../l10n/app_localizations.dart';
import '../api_client.dart';
import '../l10n_messages.dart';
import '../models.dart';
import '../session.dart';

const _previewInterval = Duration(seconds: 5);
const _liveInterval = Duration(seconds: 5);

/// Status screen: heartbeat, foreground app, screen preview, lock.
class StatusScreen extends ConsumerStatefulWidget {
  const StatusScreen({super.key});

  @override
  ConsumerState<StatusScreen> createState() => _StatusScreenState();
}

class _StatusScreenState extends ConsumerState<StatusScreen> {
  Future<StatusInfo>? _statusFuture;
  Future<LiveInfo>? _liveFuture;
  Uint8List? _shot;
  String? _shotReason;
  bool _shotBusy = false;
  bool _autoPreview = true;
  DateTime? _shotAt;
  Timer? _liveTimer;
  Timer? _shotTimer;
  String? _actionError;
  bool _busy = false;
  StatusInfo? _status;
  late final TextEditingController _minutesCtrl;

  @override
  void initState() {
    super.initState();
    _minutesCtrl = TextEditingController(text: '60');
    _refreshAll();
    _liveTimer = Timer.periodic(_liveInterval, (_) => _reloadLive());
    _shotTimer = Timer.periodic(_previewInterval, (_) {
      if (_autoPreview && !_shotBusy) unawaited(_refreshShot());
    });
  }

  @override
  void dispose() {
    _liveTimer?.cancel();
    _shotTimer?.cancel();
    _minutesCtrl.dispose();
    super.dispose();
  }

  TvApiClient get _api => ref.read(apiClientProvider);

  void _markUnauthorized(Object err) {
    if (err is TvApiException && err.isUnauthorized) {
      ref.read(unauthorizedProvider.notifier).state = true;
    }
  }

  void _refreshAll() {
    setState(() {
      _statusFuture = _loadStatus();
      _liveFuture = _loadLive();
    });
    unawaited(_refreshShot());
  }

  Future<StatusInfo> _loadStatus() async {
    try {
      final st = await _api.status();
      if (mounted) setState(() => _status = st);
      return st;
    } catch (err) {
      _markUnauthorized(err);
      rethrow;
    }
  }

  Future<LiveInfo> _loadLive() async {
    try {
      return await _api.live();
    } catch (err) {
      _markUnauthorized(err);
      rethrow;
    }
  }

  void _reloadLive() {
    if (!mounted) return;
    setState(() => _liveFuture = _loadLive());
  }

  Future<void> _refreshShot() async {
    if (_shotBusy) return;
    setState(() => _shotBusy = true);
    try {
      final bytes = await _api.screenshotBytes();
      if (!mounted) return;
      setState(() {
        _shot = bytes;
        _shotReason = _api.lastScreenshotReason;
        _shotAt = DateTime.now();
      });
    } catch (err) {
      _markUnauthorized(err);
      if (!mounted) return;
      setState(() {
        _shot = null;
        _shotReason = 'error';
      });
    } finally {
      if (mounted) setState(() => _shotBusy = false);
    }
  }

  Future<void> _run(Future<void> Function() fn) async {
    setState(() {
      _busy = true;
      _actionError = null;
    });
    try {
      await fn();
      _refreshAll();
    } catch (err) {
      _markUnauthorized(err);
      if (mounted) {
        setState(() => _actionError =
            apiErrorMessage(AppLocalizations.of(context), err));
      }
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  String _captureText(AppLocalizations l10n, CaptureState? state) {
    switch (state) {
      case CaptureState.active:
        return l10n.captureActive;
      case CaptureState.warmingUp:
        return l10n.captureWarmingUp;
      case CaptureState.noConsent:
        return l10n.captureNoConsent;
      case null:
        return l10n.captureUnknown;
    }
  }

  Color _captureColor(CaptureState? state) {
    switch (state) {
      case CaptureState.active:
        return const Color(0xFF2DA44E);
      case CaptureState.warmingUp:
        return const Color(0xFFD4A017);
      case CaptureState.noConsent:
        return const Color(0xFFCF222E);
      case null:
        return Colors.grey;
    }
  }

  Widget _emptyState(AppLocalizations l10n, String text, VoidCallback onRetry) {
    return Center(
      child: Padding(
        padding: const EdgeInsets.all(24),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            const Icon(Icons.cloud_off, size: 48),
            const SizedBox(height: 8),
            Text(text, textAlign: TextAlign.center),
            const SizedBox(height: 12),
            OutlinedButton.icon(
              onPressed: onRetry,
              icon: const Icon(Icons.refresh),
              label: Text(l10n.commonRetry),
            ),
          ],
        ),
      ),
    );
  }

  String _shotPlaceholder(AppLocalizations l10n, String? reason) {
    return switch (reason) {
      'no-consent' => l10n.statusShotNoConsent,
      'warming-up' => l10n.statusShotWarmingUp,
      'error' => l10n.statusShotError,
      _ => l10n.statusShotNone,
    };
  }

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final tag = Localizations.localeOf(context).toLanguageTag();
    final paired = ref.watch(sessionProvider.select((s) => s.paired));

    return RefreshIndicator(
      onRefresh: () async => _refreshAll(),
      child: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          Row(
            children: [
              Text(l10n.statusHeader,
                  style: Theme.of(context).textTheme.headlineSmall),
              const Spacer(),
              FilledButton(
                onPressed: _refreshAll,
                child: Text(l10n.commonRefresh),
              ),
            ],
          ),
          if (!paired)
            Padding(
              padding: const EdgeInsets.only(top: 8),
              child: Text(l10n.commonPairFirst),
            ),
          const SizedBox(height: 12),
          Card(
            child: Padding(
              padding: const EdgeInsets.all(16),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(l10n.statusCard,
                      style: Theme.of(context).textTheme.titleMedium),
                  const SizedBox(height: 8),
                  FutureBuilder<StatusInfo>(
                    future: _statusFuture,
                    builder: (context, snap) {
                      if (snap.connectionState == ConnectionState.waiting) {
                        return const LinearProgressIndicator();
                      }
                      if (snap.hasError) {
                        return _emptyState(
                          l10n,
                          apiErrorMessage(l10n, snap.error!),
                          _refreshAll,
                        );
                      }
                      final st = snap.data;
                      if (st == null) {
                        return _emptyState(l10n, l10n.statusNoData, _refreshAll);
                      }
                      return Column(
                        children: [
                          _tile(l10n.statusLocked,
                              st.locked ? l10n.statusYes : l10n.statusNo),
                          _tile(l10n.statusActiveApp,
                              st.foreground?.package ?? '—'),
                          if (st.foreground?.since != null)
                            _tile(
                                l10n.statusSince,
                                formatTimestamp(
                                    st.foreground?.since, tag)),
                          _tile(l10n.statusLockedUntil,
                              formatTimestamp(st.lockUntil, tag)),
                          _tile(l10n.statusHeartbeat,
                              formatTimestamp(st.heartbeat, tag)),
                        ],
                      );
                    },
                  ),
                ],
              ),
            ),
          ),
          const SizedBox(height: 12),
          Card(
            child: Padding(
              padding: const EdgeInsets.all(16),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(l10n.statusPreview,
                      style: Theme.of(context).textTheme.titleMedium),
                  const SizedBox(height: 8),
                  Wrap(
                    spacing: 8,
                    crossAxisAlignment: WrapCrossAlignment.center,
                    children: [
                      Row(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          Switch(
                            value: _autoPreview,
                            onChanged: (v) =>
                                setState(() => _autoPreview = v),
                          ),
                          Text(l10n.statusAutoPreview(
                              _previewInterval.inSeconds)),
                        ],
                      ),
                      OutlinedButton(
                        onPressed:
                            (_shotBusy || !paired) ? null : _refreshShot,
                        child: Text(l10n.statusRefreshPreview),
                      ),
                      if (_shotAt != null)
                        Text(
                          l10n.statusRefreshedAt(
                              formatTimestamp(_shotAt, tag)),
                          style: Theme.of(context).textTheme.bodySmall,
                        ),
                    ],
                  ),
                  const SizedBox(height: 8),
                  if (_shotBusy) const LinearProgressIndicator(),
                  Container(
                    height: 220,
                    width: double.infinity,
                    decoration: BoxDecoration(
                      color: Theme.of(context)
                          .colorScheme
                          .surfaceContainerHighest,
                      borderRadius: BorderRadius.circular(12),
                    ),
                    clipBehavior: Clip.antiAlias,
                    child: _shot != null
                        ? Image.memory(_shot!, fit: BoxFit.contain)
                        : Center(
                            child: Padding(
                              padding: const EdgeInsets.all(16),
                              child: Text(
                                _shotPlaceholder(l10n, _shotReason),
                                textAlign: TextAlign.center,
                              ),
                            ),
                          ),
                  ),
                  const SizedBox(height: 8),
                  FutureBuilder<LiveInfo>(
                    future: _liveFuture,
                    builder: (context, snap) {
                      final CaptureState? cap = snap.data?.capture;
                      return Row(
                        children: [
                          Container(
                            width: 12,
                            height: 12,
                            decoration: BoxDecoration(
                              color: _captureColor(cap),
                              shape: BoxShape.circle,
                            ),
                          ),
                          const SizedBox(width: 8),
                          Expanded(
                            child: Text(
                              _captureText(l10n, cap),
                              softWrap: true,
                            ),
                          ),
                        ],
                      );
                    },
                  ),
                ],
              ),
            ),
          ),
          const SizedBox(height: 12),
          Card(
            child: Padding(
              padding: const EdgeInsets.all(16),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(l10n.statusLive,
                      style: Theme.of(context).textTheme.titleMedium),
                  const SizedBox(height: 8),
                  FutureBuilder<LiveInfo>(
                    future: _liveFuture,
                    builder: (context, snap) {
                      if (snap.connectionState == ConnectionState.waiting) {
                        return const LinearProgressIndicator();
                      }
                      if (snap.hasError) {
                        return _emptyState(
                          l10n,
                          apiErrorMessage(l10n, snap.error!),
                          _refreshAll,
                        );
                      }
                      final live = snap.data;
                      if (live == null) {
                        return _emptyState(
                            l10n, l10n.statusNoLiveData, _refreshAll);
                      }
                      return Column(
                        children: [
                          _tile(l10n.statusGuardUptime,
                              l10n.statusGuardUptimeValue(live.guardUptime)),
                          _tile(
                              l10n.statusAccessibility,
                              live.a11y == null
                                  ? l10n.statusNoDataShort
                                  : l10n.statusYes),
                        ],
                      );
                    },
                  ),
                ],
              ),
            ),
          ),
          const SizedBox(height: 12),
          Card(
            child: Padding(
              padding: const EdgeInsets.all(16),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    _status?.locked == true
                        ? l10n.statusLockedTitle
                        : l10n.statusLockSection,
                    style: Theme.of(context).textTheme.titleMedium,
                  ),
                  const SizedBox(height: 8),
                  if (_status?.locked == true) ...[
                    Text(
                      '${l10n.statusLocked}: ${l10n.statusYes}. '
                      '${l10n.statusLockedUntil}: ${formatTimestamp(_status?.lockUntil, tag)}. '
                      '${l10n.statusActiveApp}: ${_status?.foreground?.package ?? '\u2014'}.',
                    ),
                    const SizedBox(height: 8),
                  ],
                  Wrap(
                    spacing: 8,
                    runSpacing: 8,
                    crossAxisAlignment: WrapCrossAlignment.center,
                    children: [
                      if (_status?.locked != true)
                        SizedBox(
                          width: 120,
                          child: TextField(
                            controller: _minutesCtrl,
                            decoration: InputDecoration(
                              labelText: l10n.statusMinutes,
                              border: const OutlineInputBorder(),
                            ),
                            keyboardType: TextInputType.number,
                          ),
                        ),
                      if (_status?.locked == true)
                        FilledButton(
                          onPressed: paired ? _refreshAll : null,
                          child: Text(l10n.statusStatusCheck),
                        )
                      else
                        FilledButton(
                          onPressed: (_busy || !paired)
                              ? null
                              : () => _run(() => _api.lock(
                                  _clampMinutes(_minutesCtrl.text))),
                          child: Text(l10n.statusLockNow),
                        ),
                      OutlinedButton(
                        onPressed:
                            (_busy || !paired) ? null : () => _grantActive(),
                        child: Text(l10n.statusGrantActive),
                      ),
                      OutlinedButton(
                        onPressed: (_busy || !paired)
                            ? null
                            : () => _run(() => _api.unlock()),
                        child: Text(l10n.statusUnlock),
                      ),
                    ],
                  ),
                  if (_busy) ...[
                    const SizedBox(height: 8),
                    const LinearProgressIndicator(),
                  ],
                  if (_actionError != null) ...[
                    const SizedBox(height: 8),
                    Text(l10n.commonError(_actionError!),
                        style: TextStyle(
                            color: Theme.of(context).colorScheme.error)),
                  ],
                ],
              ),
            ),
          ),
        ],
      ),
    );
  }

  int _clampMinutes(String raw) {
    final v = int.tryParse(raw.trim()) ?? 60;
    return v.clamp(1, 10080);
  }

  Future<void> _grantActive() async {
    String? pkg;
    try {
      final st = await _api.status();
      pkg = st.foreground?.package;
    } catch (err) {
      _markUnauthorized(err);
      if (mounted) {
        setState(() => _actionError =
            apiErrorMessage(AppLocalizations.of(context), err));
      }
      return;
    }
    if (!mounted) return;
    if (pkg == null || pkg.isEmpty) {
      setState(() => _actionError = AppLocalizations.of(context).errNoActiveApp);
      return;
    }
    await _run(() => _api.grant(pkg!, 15));
  }

  /// Label/value row. Values are already formatted/translated by the caller.
  Widget _tile(String label, String value) {
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 4),
      child: Row(
        children: [
          SizedBox(
            width: 140,
            child: Text(label,
                style: const TextStyle(fontWeight: FontWeight.w600)),
          ),
          Expanded(child: Text(value)),
        ],
      ),
    );
  }
}
