import 'dart:convert';

import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:http/http.dart' as http;

import '../../l10n/app_localizations.dart';
import '../locale.dart';
import '../session.dart';
import 'pair_screen.dart';

/// Settings screen: language, TV address (+history), connection test,
/// unpairing, link to Pairing, app version info.
class SettingsScreen extends ConsumerStatefulWidget {
  const SettingsScreen({super.key});

  @override
  ConsumerState<SettingsScreen> createState() => _SettingsScreenState();
}

class _SettingsScreenState extends ConsumerState<SettingsScreen> {
  late final TextEditingController _urlCtrl;
  bool _testing = false;
  String? _testResult;
  String? _testError;

  @override
  void initState() {
    super.initState();
    _urlCtrl = TextEditingController(text: ref.read(sessionProvider).baseUrl);
  }

  @override
  void dispose() {
    _urlCtrl.dispose();
    super.dispose();
  }

  void _saveUrl() {
    final l10n = AppLocalizations.of(context);
    final url = _urlCtrl.text.trim().replaceAll(RegExp(r'/+$'), '');
    if (url.isEmpty) {
      setState(() => _testError = l10n.commonEnterTvAddress);
      return;
    }
    ref.read(sessionProvider.notifier).setBaseUrl(url);
    setState(() {
      _testError = null;
      _testResult = null;
    });
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(content: Text(l10n.commonAddressSaved)),
    );
  }

  void _useHistory(String url) {
    ref.read(sessionProvider.notifier).useHistory(url);
    _urlCtrl.text = url;
    setState(() {
      _testError = null;
      _testResult = null;
    });
  }

  Future<void> _testConnection() async {
    final l10n = AppLocalizations.of(context);
    final base = _urlCtrl.text.trim().replaceAll(RegExp(r'/+$'), '');
    if (base.isEmpty) {
      setState(() => _testError = l10n.commonEnterTvAddress);
      return;
    }
    setState(() {
      _testing = true;
      _testResult = null;
      _testError = null;
    });
    try {
      final res = await http
          .get(Uri.parse('$base/health'))
          .timeout(const Duration(seconds: 10));
      if (res.statusCode == 200) {
        String? details;
        try {
          final body = jsonDecode(res.body);
          if (body is Map<String, dynamic>) {
            final service = body['service'];
            final ver = body['ver'] ?? body['version'];
            final parts = <String>[];
            if (service != null) parts.add('service: $service');
            if (ver != null) parts.add('ver: $ver');
            if (parts.isNotEmpty) details = parts.join(', ');
          }
        } catch (_) {
          // Non-JSON response — keep the generic message.
        }
        if (mounted) {
          setState(() => _testResult = details == null
              ? l10n.settingsConnected
              : l10n.settingsConnectedWith(details));
        }
      } else {
        if (mounted) {
          setState(() => _testError = l10n.errHttpStatus(res.statusCode));
        }
      }
    } catch (_) {
      if (mounted) setState(() => _testError = l10n.errNetwork);
    } finally {
      if (mounted) setState(() => _testing = false);
    }
  }

  void _openPairing() {
    Navigator.of(context).push(
      MaterialPageRoute(builder: (_) => const PairScreen()),
    );
  }

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final session = ref.watch(sessionProvider);
    final language = ref.watch(localeProvider).languageCode;
    // Sync the field with the current address when it changed elsewhere
    // (e.g. after a QR scan in Pairing) and the user is not editing.
    if (_urlCtrl.text != session.baseUrl &&
        !_urlCtrl.selection.isValid) {
      _urlCtrl.text = session.baseUrl;
    }

    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        Text(l10n.settingsTitle,
            style: Theme.of(context).textTheme.headlineSmall),
        const SizedBox(height: 12),
        Card(
          child: ListTile(
            leading: const Icon(Icons.language),
            title: Text(l10n.commonLanguage),
            trailing: _LanguagePicker(current: language),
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
                Text(l10n.commonCurrentAddress(session.baseUrl)),
                const SizedBox(height: 12),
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
                if (session.history.isNotEmpty) ...[
                  const SizedBox(height: 12),
                  Text(l10n.settingsRecentAddresses,
                      style: Theme.of(context).textTheme.titleSmall),
                  ...session.history.map((url) => ListTile(
                        dense: true,
                        leading: const Icon(Icons.history),
                        title: Text(url),
                        trailing: url == session.baseUrl
                            ? Chip(label: Text(l10n.settingsCurrentChip))
                            : OutlinedButton(
                                onPressed: () => _useHistory(url),
                                child: Text(l10n.commonUse),
                              ),
                        onTap: url == session.baseUrl
                            ? null
                            : () => _useHistory(url),
                      )),
                ],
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
                Text(l10n.settingsConnection,
                    style: Theme.of(context).textTheme.titleMedium),
                const SizedBox(height: 8),
                Wrap(
                  spacing: 8,
                  runSpacing: 8,
                  children: [
                    FilledButton.icon(
                      onPressed: _testing ? null : _testConnection,
                      icon: const Icon(Icons.wifi_find),
                      label: Text(_testing
                          ? l10n.settingsTesting
                          : l10n.settingsTestConnection),
                    ),
                    OutlinedButton.icon(
                      onPressed: _openPairing,
                      icon: const Icon(Icons.link),
                      label: Text(l10n.pairingTitle),
                    ),
                  ],
                ),
                if (_testing) ...[
                  const SizedBox(height: 8),
                  const LinearProgressIndicator(),
                ],
                if (_testResult != null) ...[
                  const SizedBox(height: 8),
                  Row(
                    children: [
                      const Icon(Icons.check_circle, color: Colors.green),
                      const SizedBox(width: 8),
                      Expanded(child: Text(_testResult!)),
                    ],
                  ),
                ],
                if (_testError != null) ...[
                  const SizedBox(height: 8),
                  Text(l10n.commonError(_testError!),
                      style: TextStyle(
                          color: Theme.of(context).colorScheme.error)),
                ],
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
                Text(l10n.settingsSession,
                    style: Theme.of(context).textTheme.titleMedium),
                const SizedBox(height: 8),
                Wrap(
                  spacing: 8,
                  runSpacing: 8,
                  crossAxisAlignment: WrapCrossAlignment.center,
                  children: [
                    Chip(
                      avatar: Icon(session.paired
                          ? Icons.check_circle
                          : Icons.link_off),
                      label: Text(session.paired
                          ? l10n.commonPaired
                          : l10n.commonNotPaired),
                    ),
                    OutlinedButton.icon(
                      onPressed: session.paired
                          ? () =>
                              ref.read(sessionProvider.notifier).unpair()
                          : null,
                      icon: const Icon(Icons.link_off),
                      label: Text(l10n.commonUnpair),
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
                Text(l10n.settingsAbout,
                    style: Theme.of(context).textTheme.titleMedium),
                const SizedBox(height: 8),
                Text(l10n.settingsAboutTagline),
                Text(l10n.settingsAppVersion('1.0.0+1')),
              ],
            ),
          ),
        ),
      ],
    );
  }
}

/// Dropdown-style picker: shows the current language in its own name with a
/// chevron; the list shows all languages untranslated, with a check mark on
/// the current one. Changing it applies immediately (no restart).
class _LanguagePicker extends ConsumerWidget {
  const _LanguagePicker({required this.current});

  final String current;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final currentLabel = kLanguages
        .firstWhere((l) => l.code == current, orElse: () => kLanguages.first)
        .label;
    return PopupMenuButton<String>(
      tooltip: '',
      onSelected: (code) =>
          ref.read(localeProvider.notifier).setLanguage(code),
      itemBuilder: (context) => [
        for (final language in kLanguages)
          PopupMenuItem<String>(
            value: language.code,
            child: Row(
              children: [
                SizedBox(
                  width: 24,
                  child: language.code == current
                      ? const Icon(Icons.check, size: 18)
                      : null,
                ),
                const SizedBox(width: 8),
                Text(language.label),
              ],
            ),
          ),
      ],
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          Text(currentLabel),
          const Icon(Icons.arrow_drop_down),
        ],
      ),
    );
  }
}
