import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../l10n/app_localizations.dart';
import '../api_client.dart';
import '../l10n_messages.dart';
import '../models.dart';
import '../session.dart';

/// Log screen: list of events from GET /api/events.
class JournalScreen extends ConsumerStatefulWidget {
  const JournalScreen({super.key});

  @override
  ConsumerState<JournalScreen> createState() => _JournalScreenState();
}

class _JournalScreenState extends ConsumerState<JournalScreen> {
  List<TvEvent> _events = [];
  bool _loading = true;

  /// Raw error; translated in [build] so it follows the current language.
  Object? _error;
  int _limit = 50;

  @override
  void initState() {
    super.initState();
    _load();
  }

  TvApiClient get _api => ref.read(apiClientProvider);

  void _markUnauthorized(Object err) {
    if (err is TvApiException && err.isUnauthorized) {
      ref.read(unauthorizedProvider.notifier).state = true;
    }
  }

  Future<void> _load() async {
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      final events = await _api.events(limit: _limit);
      if (!mounted) return;
      setState(() {
        _events = events;
        _loading = false;
      });
    } catch (err) {
      _markUnauthorized(err);
      if (!mounted) return;
      setState(() {
        _loading = false;
        _error = err;
      });
    }
  }

  Color _verdictColor(BuildContext context, String verdict) {
    final v = verdict.toLowerCase();
    final scheme = Theme.of(context).colorScheme;
    if (v == 'blocked' || v == 'block' || v == 'deny' || v == 'denied') {
      return scheme.errorContainer;
    }
    if (v == 'allow' || v == 'allowed') {
      return scheme.secondaryContainer;
    }
    return scheme.surfaceContainerHighest;
  }

  Color _verdictTextColor(BuildContext context, String verdict) {
    final v = verdict.toLowerCase();
    final scheme = Theme.of(context).colorScheme;
    if (v == 'blocked' || v == 'block' || v == 'deny' || v == 'denied') {
      return scheme.onErrorContainer;
    }
    if (v == 'allow' || v == 'allowed') {
      return scheme.onSecondaryContainer;
    }
    return scheme.onSurfaceVariant;
  }

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final tag = Localizations.localeOf(context).toLanguageTag();
    final paired = ref.watch(sessionProvider.select((s) => s.paired));

    return RefreshIndicator(
      onRefresh: _load,
      child: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          Row(
            children: [
              Text(l10n.navLog,
                  style: Theme.of(context).textTheme.headlineSmall),
              const Spacer(),
              SizedBox(
                width: 130,
                child: DropdownButtonFormField<int>(
                  initialValue: _limit,
                  decoration: InputDecoration(
                    labelText: l10n.logLimit,
                    border: const OutlineInputBorder(),
                    isDense: true,
                  ),
                  items: const [25, 50, 100, 500]
                      .map((n) => DropdownMenuItem(
                            value: n,
                            child: Text('$n'),
                          ))
                      .toList(),
                  onChanged: (v) {
                    if (v == null) return;
                    setState(() => _limit = v);
                    _load();
                  },
                ),
              ),
              const SizedBox(width: 8),
              FilledButton.icon(
                onPressed: _loading ? null : _load,
                icon: const Icon(Icons.refresh),
                label: Text(l10n.commonRefresh),
              ),
            ],
          ),
          if (!paired)
            Padding(
              padding: const EdgeInsets.only(top: 8),
              child: Text(l10n.commonPairFirst),
            ),
          const SizedBox(height: 12),
          if (_loading)
            const LinearProgressIndicator()
          else if (_error != null)
            Card(
              child: Padding(
                padding: const EdgeInsets.all(16),
                child: Row(
                  children: [
                    Icon(Icons.error_outline,
                        color: Theme.of(context).colorScheme.error),
                    const SizedBox(width: 8),
                    Expanded(
                        child: Text(l10n.logError(
                            apiErrorMessage(l10n, _error!)))),
                  ],
                ),
              ),
            )
          else if (_events.isEmpty)
            Card(
              child: Padding(
                padding: const EdgeInsets.all(16),
                child: Text(l10n.logEntryCount(0)),
              ),
            )
          else
            ..._events.asMap().entries.map((e) {
              final ev = e.value;
              final verdict = verdictLabel(l10n, ev.verdict);
              return Column(
                children: [
                  ListTile(
                    title: Row(
                      children: [
                        Chip(
                          label: Text(verdict),
                          backgroundColor: _verdictColor(context, ev.verdict),
                          labelStyle: TextStyle(
                            color: _verdictTextColor(context, ev.verdict),
                          ),
                          side: BorderSide.none,
                        ),
                        const SizedBox(width: 8),
                        Expanded(
                          child: Text(
                            ev.package,
                            style: const TextStyle(fontFamily: 'monospace'),
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                          ),
                        ),
                      ],
                    ),
                    subtitle: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(formatTimestamp(ev.ts, tag),
                            style: TextStyle(
                              color: Theme.of(context)
                                  .colorScheme
                                  .onSurfaceVariant,
                            )),
                        if (ev.reason.isNotEmpty)
                          Text(reasonLabel(l10n, ev.reason)),
                      ],
                    ),
                  ),
                  if (e.key != _events.length - 1) const Divider(height: 1),
                ],
              );
            }),
        ],
      ),
    );
  }
}
