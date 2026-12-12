import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../l10n/app_localizations.dart';
import '../api_client.dart';
import '../l10n_messages.dart';
import '../models.dart';
import '../session.dart';

/// Schedules screen: edits the time ranges (schedule) of the selected rule.
/// Saved via PUT /api/rules/:package (updateRule).
class SchedulesScreen extends ConsumerStatefulWidget {
  const SchedulesScreen({super.key});

  @override
  ConsumerState<SchedulesScreen> createState() => _SchedulesScreenState();
}

class _SchedulesScreenState extends ConsumerState<SchedulesScreen> {
  List<AppPolicy> _rules = [];
  bool _loading = true;
  String? _error;
  bool _saving = false;

  String? _selected;
  List<TimeRange> _ranges = [];

  final TextEditingController _startCtrl = TextEditingController(text: '20:00');
  final TextEditingController _endCtrl = TextEditingController(text: '22:00');
  final List<bool> _newDays = [true, true, true, true, true, false, false];

  @override
  void initState() {
    super.initState();
    _load();
  }

  @override
  void dispose() {
    _startCtrl.dispose();
    _endCtrl.dispose();
    super.dispose();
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
      final rules = await _api.rules();
      if (!mounted) return;
      setState(() {
        _rules = rules;
        _loading = false;
        // Keep the selection if the package still exists.
        if (_selected != null &&
            !rules.any((r) => r.package == _selected)) {
          _selected = null;
          _ranges = [];
        }
      });
    } catch (err) {
      _markUnauthorized(err);
      if (!mounted) return;
      setState(() {
        _loading = false;
        _error = apiErrorMessage(AppLocalizations.of(context), err);
      });
    }
  }

  AppPolicy? _ruleFor(String? pkg) {
    if (pkg == null) return null;
    for (final r in _rules) {
      if (r.package == pkg) return r;
    }
    return null;
  }

  void _select(String? pkg) {
    final rule = _ruleFor(pkg);
    setState(() {
      _selected = pkg;
      _ranges = (rule?.schedule ?? [])
          .map((r) => TimeRange(
                startMinutes: r.startMinutes,
                endMinutes: r.endMinutes,
                days: List<bool>.from(r.days),
              ))
          .toList();
      _error = null;
    });
  }

  String _daysLabel(AppLocalizations l10n, TimeRange r) {
    final names = localizedDayNames(l10n);
    final on = <String>[];
    for (var i = 0; i < r.days.length && i < names.length; i++) {
      if (r.days[i]) on.add(names[i]);
    }
    if (on.length == 7) return l10n.schedulesEveryDay;
    return on.isEmpty ? l10n.schedulesNoDays : on.join(', ');
  }

  void _addRange() {
    final l10n = AppLocalizations.of(context);
    final s = labelToMinutes(_startCtrl.text);
    final e = labelToMinutes(_endCtrl.text);
    if (s == null || e == null || e <= s) {
      setState(() => _error = l10n.errInvalidRange);
      return;
    }
    setState(() {
      _error = null;
      _ranges = [
        ..._ranges,
        TimeRange(
          startMinutes: s,
          endMinutes: e,
          days: List<bool>.from(_newDays),
        ),
      ];
    });
  }

  void _removeRange(int i) {
    setState(() {
      _ranges = [
        for (var j = 0; j < _ranges.length; j++)
          if (j != i) _ranges[j],
      ];
    });
  }

  Future<void> _save() async {
    final pkg = _selected;
    final rule = _ruleFor(pkg);
    if (pkg == null || rule == null) return;
    setState(() {
      _saving = true;
      _error = null;
    });
    try {
      await _api.updateRule(AppPolicy(
        package: rule.package,
        mode: rule.mode,
        dailyMinutes: rule.dailyMinutes,
        schedule: _ranges,
      ));
      await _load();
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text(AppLocalizations.of(context).schedulesSaved)),
        );
      }
    } catch (err) {
      _markUnauthorized(err);
      if (mounted) {
        setState(() => _error =
            apiErrorMessage(AppLocalizations.of(context), err));
      }
    } finally {
      if (mounted) setState(() => _saving = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final paired = ref.watch(sessionProvider.select((s) => s.paired));
    final dayNames = localizedDayNames(l10n);

    return RefreshIndicator(
      onRefresh: _load,
      child: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          Row(
            children: [
              Text(l10n.navSchedules,
                  style: Theme.of(context).textTheme.headlineSmall),
              const Spacer(),
              OutlinedButton.icon(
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
          DropdownButtonFormField<String>(
            initialValue: _selected,
            decoration: InputDecoration(
              labelText: l10n.appsPackage,
              border: const OutlineInputBorder(),
            ),
            hint: Text(l10n.schedulesSelect),
            items: _rules
                .map((r) => DropdownMenuItem(
                      value: r.package,
                      child: Text(r.package),
                    ))
                .toList(),
            onChanged: _loading ? null : _select,
          ),
          if (_loading) ...[
            const SizedBox(height: 12),
            const LinearProgressIndicator(),
          ],
          if (_selected != null) ...[
            const SizedBox(height: 16),
            Text(_selected!,
                style: Theme.of(context).textTheme.titleMedium),
            const SizedBox(height: 8),
            if (_ranges.isEmpty)
              Text(l10n.schedulesNoRanges)
            else
              ..._ranges.asMap().entries.map((e) {
                final r = e.value;
                return ListTile(
                  title: Text(
                      '${minutesToLabel(r.startMinutes)}–${minutesToLabel(r.endMinutes)}'),
                  subtitle: Text('(${_daysLabel(l10n, r)})'),
                  trailing: IconButton(
                    icon: const Icon(Icons.delete),
                    tooltip: l10n.schedulesDeleteRange,
                    onPressed: () => _removeRange(e.key),
                  ),
                );
              }),
            const SizedBox(height: 12),
            Card(
              child: Padding(
                padding: const EdgeInsets.all(16),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Row(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Expanded(
                          child: TextField(
                            controller: _startCtrl,
                            decoration: InputDecoration(
                              labelText: l10n.schedulesFrom,
                              border: const OutlineInputBorder(),
                            ),
                          ),
                        ),
                        const SizedBox(width: 12),
                        Expanded(
                          child: TextField(
                            controller: _endCtrl,
                            decoration: InputDecoration(
                              labelText: l10n.schedulesTo,
                              border: const OutlineInputBorder(),
                            ),
                          ),
                        ),
                      ],
                    ),
                    const SizedBox(height: 12),
                    Text(l10n.schedulesDays,
                        style: Theme.of(context).textTheme.titleSmall),
                    Wrap(
                      spacing: 4,
                      runSpacing: 4,
                      children: [
                        for (var i = 0; i < dayNames.length; i++)
                          FilterChip(
                            label: Text(dayNames[i]),
                            selected: _newDays[i],
                            onSelected: (v) =>
                                setState(() => _newDays[i] = v),
                          ),
                      ],
                    ),
                    const SizedBox(height: 12),
                    FilledButton.icon(
                      onPressed: _addRange,
                      icon: const Icon(Icons.add),
                      label: Text(l10n.schedulesAddRange),
                    ),
                  ],
                ),
              ),
            ),
            const SizedBox(height: 16),
            FilledButton.icon(
              onPressed: _saving ? null : _save,
              icon: const Icon(Icons.save),
              label: Text(l10n.commonSave),
            ),
            if (_saving) ...[
              const SizedBox(height: 8),
              const LinearProgressIndicator(),
            ],
          ],
          if (_error != null) ...[
            const SizedBox(height: 12),
            Text(l10n.commonError(_error!),
                style: TextStyle(color: Theme.of(context).colorScheme.error)),
          ],
        ],
      ),
    );
  }
}
