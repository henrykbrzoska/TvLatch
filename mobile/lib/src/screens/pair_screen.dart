import 'dart:convert';

import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:mobile_scanner/mobile_scanner.dart';

import '../../l10n/app_localizations.dart';
import '../api_client.dart';
import '../l10n_messages.dart';
import '../session.dart';
import '../subnet_scan.dart';

/// Pairing screen: code from the TV screen -> token, plus finding the TV (QR / network scan).
class PairScreen extends ConsumerStatefulWidget {
  const PairScreen({super.key});

  @override
  ConsumerState<PairScreen> createState() => _PairScreenState();
}

class _PairScreenState extends ConsumerState<PairScreen> {
  late final TextEditingController _codeCtrl;
  late final TextEditingController _urlCtrl;
  bool _busy = false;
  String? _error;
  String? _generated;

  bool _scanning = false;
  double _scanProgress = 0;
  List<FoundTv> _found = [];
  bool _scanDone = false;
  String? _scanError;

  @override
  void initState() {
    super.initState();
    _codeCtrl = TextEditingController();
    final baseUrl = ref.read(sessionProvider).baseUrl;
    _urlCtrl = TextEditingController(text: baseUrl);
  }

  @override
  void dispose() {
    _codeCtrl.dispose();
    _urlCtrl.dispose();
    super.dispose();
  }

  TvApiClient get _api => ref.read(apiClientProvider);

  Future<void> _generate() async {
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      final res = await _api.pairCode();
      setState(() {
        _generated = res.code;
        _codeCtrl.text = res.code;
      });
    } catch (err) {
      if (mounted) {
        setState(() => _error = pairErrorText(AppLocalizations.of(context), err));
      }
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _submit() async {
    final l10n = AppLocalizations.of(context);
    final code = _codeCtrl.text.trim();
    if (code.isEmpty) {
      setState(() => _error = l10n.errEnterCode);
      return;
    }
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      final token = await _api.pair(code);
      ref.read(sessionProvider.notifier).setToken(token);
    } catch (err) {
      if (!mounted) return;
      if (err is TvApiException && err.statusCode == 410) {
        _codeCtrl.clear();
        _generated = null;
      }
      setState(() => _error = pairErrorText(AppLocalizations.of(context), err));
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _openQrScanner() async {
    final payload = await Navigator.of(context).push<QrPayload>(
      MaterialPageRoute(builder: (_) => const _QrScanPage()),
    );
    if (payload == null || !mounted) return;
    ref.read(sessionProvider.notifier).setBaseUrl(payload.url);
    _urlCtrl.text = payload.url;
    _codeCtrl.text = payload.code;
    setState(() => _error = null);
    await _submit();
  }

  Future<void> _scanSubnet() async {
    if (_scanning) return;
    setState(() {
      _scanning = true;
      _scanProgress = 0;
      _found = [];
      _scanDone = false;
      _scanError = null;
    });
    try {
      final baseUrl = ref.read(sessionProvider).baseUrl;
      final hits = await scanSubnet(
        baseUrl: baseUrl,
        onProgress: (done, total) {
          if (mounted && total > 0) {
            setState(() => _scanProgress = done / total);
          }
        },
      );
      setState(() {
        _found = hits;
        _scanDone = true;
      });
    } catch (_) {
      if (mounted) {
        setState(() => _scanError = AppLocalizations.of(context).errScanFailed);
      }
    } finally {
      if (mounted) setState(() => _scanning = false);
    }
  }

  void _useFound(FoundTv f) {
    ref.read(sessionProvider.notifier).setBaseUrl(f.url);
    _urlCtrl.text = f.url;
    setState(() => _error = null);
  }

  void _saveUrl() {
    final url = _urlCtrl.text.trim().replaceAll(RegExp(r'/+$'), '');
    if (url.isEmpty) return;
    ref.read(sessionProvider.notifier).setBaseUrl(url);
    setState(() => _error = null);
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(content: Text(AppLocalizations.of(context).commonAddressSaved)),
    );
  }

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final session = ref.watch(sessionProvider);
    final paired = session.paired;

    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        Card(
          child: Padding(
            padding: const EdgeInsets.all(16),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(l10n.pairCodeTitle,
                    style: Theme.of(context).textTheme.titleMedium),
                const SizedBox(height: 4),
                Text(l10n.pairCodeHint),
                const SizedBox(height: 8),
                Text(l10n.commonCurrentAddress(_urlCtrl.text)),
                const SizedBox(height: 8),
                Wrap(
                  spacing: 8,
                  runSpacing: 8,
                  crossAxisAlignment: WrapCrossAlignment.center,
                  children: [
                    OutlinedButton.icon(
                      onPressed: _busy ? null : _generate,
                      icon: const Icon(Icons.key),
                      label: Text(
                          _busy ? l10n.pairGenerating : l10n.pairShowCode),
                    ),
                    if (_generated != null)
                      Text(l10n.pairCodeFromTv(_generated!),
                          style: const TextStyle(fontWeight: FontWeight.bold)),
                  ],
                ),
                const SizedBox(height: 12),
                Row(
                  children: [
                    Expanded(
                      child: TextField(
                        controller: _codeCtrl,
                        decoration: InputDecoration(
                          labelText: l10n.pairCodeTitle,
                          border: const OutlineInputBorder(),
                        ),
                        keyboardType: TextInputType.number,
                        maxLength: 6,
                      ),
                    ),
                    const SizedBox(width: 8),
                    FilledButton.icon(
                      onPressed: _busy ? null : _submit,
                      icon: const Icon(Icons.link),
                      label: Text(l10n.pairButton),
                    ),
                  ],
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
                Text(l10n.commonTvAddress,
                    style: Theme.of(context).textTheme.titleMedium),
                const SizedBox(height: 8),
                Row(
                  children: [
                    Expanded(
                      child: TextField(
                        controller: _urlCtrl,
                        decoration: InputDecoration(
                          labelText: l10n.commonTvAddressField,
                          border: const OutlineInputBorder(),
                        ),
                        keyboardType: TextInputType.url,
                      ),
                    ),
                    const SizedBox(width: 8),
                    FilledButton(
                      onPressed: _saveUrl,
                      child: Text(l10n.commonSave),
                    ),
                  ],
                ),
                const SizedBox(height: 12),
                Text(l10n.pairFindTv,
                    style: Theme.of(context).textTheme.titleMedium),
                const SizedBox(height: 8),
                Wrap(
                  spacing: 8,
                  runSpacing: 8,
                  children: [
                    FilledButton.icon(
                      onPressed: _openQrScanner,
                      icon: const Icon(Icons.qr_code_scanner),
                      label: Text(l10n.commonScanQr),
                    ),
                    FilledButton.icon(
                      onPressed: _scanning ? null : _scanSubnet,
                      icon: const Icon(Icons.search),
                      label: Text(_scanning
                          ? l10n.pairScanning
                          : l10n.pairSearchNetwork),
                    ),
                  ],
                ),
                if (_scanning) ...[
                  const SizedBox(height: 8),
                  LinearProgressIndicator(value: _scanProgress),
                  const SizedBox(height: 4),
                  Text(l10n.pairScanProgress(
                      (_scanProgress * 100).round())),
                ],
                if (_scanError != null) ...[
                  const SizedBox(height: 8),
                  Text(_scanError!,
                      style: TextStyle(
                          color: Theme.of(context).colorScheme.error)),
                ],
                if (_found.isNotEmpty)
                  for (final f in _found)
                    ListTile(
                      title: Text(f.url),
                      subtitle: Text(f.ver.isEmpty
                          ? f.ip
                          : l10n.pairFoundSubtitle(f.ip, f.ver)),
                      trailing: OutlinedButton.icon(
                        onPressed: () => _useFound(f),
                        icon: const Icon(Icons.link),
                        label: Text(l10n.commonUse),
                      ),
                    ),
                if (_scanDone && _scanError == null)
                  Padding(
                    padding: const EdgeInsets.only(top: 8),
                    child: Text(l10n.pairFoundCount(_found.length)),
                  ),
              ],
            ),
          ),
        ),
        if (_error != null) ...[
          const SizedBox(height: 12),
          Text(l10n.commonError(_error!),
              style: TextStyle(color: Theme.of(context).colorScheme.error)),
        ],
        const SizedBox(height: 12),
        Card(
          child: Padding(
            padding: const EdgeInsets.all(16),
            child: Wrap(
              spacing: 8,
              runSpacing: 8,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: [
                Chip(
                  avatar: Icon(
                      paired ? Icons.check_circle : Icons.link_off),
                  label: Text(paired ? l10n.commonPaired : l10n.commonNotPaired),
                ),
                if (paired)
                  OutlinedButton.icon(
                    onPressed: () =>
                        ref.read(sessionProvider.notifier).unpair(),
                    icon: const Icon(Icons.link_off),
                    label: Text(l10n.commonUnpair),
                  )
                else
                  Text(l10n.pairNoToken),
              ],
            ),
          ),
        ),
      ],
    );
  }
}

/// Result of scanning the QR from the TV screen: `{"v":1,"url":"http://TV:4317","code":"123456"}`.
class QrPayload {
  const QrPayload({required this.url, required this.code});
  final String url;
  final String code;
}

/// Technical parser: its English messages are only used for logs, the UI shows
/// the translated `errInvalidQr` instead.
QrPayload parseQr(String text) {
  final obj = jsonDecode(text.trim()) as Map<String, dynamic>;
  if (obj['v'] != 1 ||
      obj['url'] is! String ||
      obj['code'] is! String) {
    throw const FormatException(
        'QR does not match the format {"v":1,"url":"http://…:4317","code":"…"}');
  }
  final url = (obj['url'] as String).replaceAll(RegExp(r'/+$'), '');
  if (!RegExp(r'^https?://.+').hasMatch(url)) {
    throw const FormatException('The url field in the QR is not an http(s) address');
  }
  return QrPayload(url: url, code: obj['code'] as String);
}

class _QrScanPage extends StatefulWidget {
  const _QrScanPage();

  @override
  State<_QrScanPage> createState() => _QrScanPageState();
}

class _QrScanPageState extends State<_QrScanPage> {
  final MobileScannerController _controller = MobileScannerController(
    detectionSpeed: DetectionSpeed.noDuplicates,
  );

  /// onDetect fires repeatedly (several frames per second). Without this flag
  /// every call did pop() — the second one removed the main screen and left
  /// an empty Navigator (black screen).
  bool _done = false;
  String? _lastInvalid;

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  Future<void> _onDetect(BarcodeCapture capture) async {
    if (_done) return;
    for (final barcode in capture.barcodes) {
      final raw = barcode.rawValue;
      if (raw == null) continue;
      try {
        final payload = parseQr(raw);
        _done = true;
        await _controller.stop();
        if (!mounted) return;
        Navigator.of(context).pop(payload);
        return;
      } on FormatException {
        if (raw == _lastInvalid) continue;
        _lastInvalid = raw;
        if (!mounted) return;
        ScaffoldMessenger.of(context)
          ..hideCurrentSnackBar()
          ..showSnackBar(
            SnackBar(content: Text(AppLocalizations.of(context).errInvalidQr)),
          );
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: Text(AppLocalizations.of(context).commonScanQr)),
      body: MobileScanner(
        controller: _controller,
        onDetect: _onDetect,
      ),
    );
  }
}
