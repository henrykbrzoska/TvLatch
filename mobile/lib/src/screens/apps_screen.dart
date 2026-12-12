import 'dart:typed_data';

import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../l10n/app_localizations.dart';
import '../api_client.dart';
import '../l10n_messages.dart';
import '../models.dart';
import '../session.dart';

/// Apps screen: a grid of tiles (like launcherApps in web).
/// GET /api/apps first, fallback: union of packages + rules (no foreground).
class AppsScreen extends ConsumerStatefulWidget {
  const AppsScreen({super.key});

  @override
  ConsumerState<AppsScreen> createState() => _AppsScreenState();
}

class _AppsScreenState extends ConsumerState<AppsScreen> {
  List<LauncherApp> _apps = [];
  List<AppPolicy> _rules = [];
  bool _loading = true;
  String? _error;
  bool _busy = false;

  /// In-memory icon cache: package -> bytes (null = no icon).
  final Map<String, Uint8List?> _iconCache = {};
  final Set<String> _iconPending = {};

  final TextEditingController _pkgCtrl = TextEditingController();
  final TextEditingController _minutesCtrl =
      TextEditingController(text: '0');
  AppMode _formMode = AppMode.block;

  @override
  void initState() {
    super.initState();
    _load();
  }

  @override
  void dispose() {
    _pkgCtrl.dispose();
    _minutesCtrl.dispose();
    super.dispose();
  }

  TvApiClient get _api => ref.read(apiClientProvider);

  void _markUnauthorized(Object err) {
    if (err is TvApiException && err.isUnauthorized) {
      ref.read(unauthorizedProvider.notifier).state = true;
    }
  }

  AppPolicy? _ruleFor(String pkg) {
    for (final r in _rules) {
      if (r.package == pkg) return r;
    }
    return null;
  }

  Future<void> _load() async {
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      final rules = await _api.rules();
      List<LauncherApp> apps = [];
      try {
        final apiApps = await _api.apps();
        if (apiApps.isNotEmpty) {
          apps = apiApps
              .map((a) => LauncherApp(
                    package: a.package,
                    label: a.label.isNotEmpty
                        ? a.label
                        : packageToLabel(a.package),
                    icon: a.icon,
                    tv: a.tv,
                  ))
              .toList();
        }
      } catch (_) {
        // GET /api/apps unavailable (e.g. 404) — fallback below.
        apps = [];
      }
      if (apps.isEmpty) {
        final byPkg = <String, LauncherApp>{};
        void add(String? pkg) {
          if (pkg == null || pkg.isEmpty || byPkg.containsKey(pkg)) return;
          byPkg[pkg] = LauncherApp(
            package: pkg,
            label: packageToLabel(pkg),
            icon: null,
            tv: true,
          );
        }

        try {
          for (final pkg in await _api.packages()) {
            add(pkg);
          }
        } catch (_) {
          // packages unavailable — the packages from the rules are enough.
        }
        for (final r in rules) {
          add(r.package);
        }
        apps = byPkg.values.toList();
      }
      apps.sort((a, b) => a.label.compareTo(b.label));
      if (!mounted) return;
      setState(() {
        _rules = rules;
        _apps = apps;
        _loading = false;
      });
      for (final app in apps) {
        _loadIcon(app);
      }
    } catch (err) {
      _markUnauthorized(err);
      if (!mounted) return;
      setState(() {
        _loading = false;
        _error = apiErrorMessage(AppLocalizations.of(context), err);
      });
    }
  }

  void _loadIcon(LauncherApp app) {
    if (app.icon == null) return;
    if (_iconCache.containsKey(app.package)) return;
    if (!_iconPending.add(app.package)) return;
    _api.appIconBytes(app.package).then((bytes) {
      _iconPending.remove(app.package);
      if (!mounted) return;
      setState(() => _iconCache[app.package] = bytes);
    }).catchError((Object err) {
      _markUnauthorized(err);
      _iconPending.remove(app.package);
      if (mounted) setState(() => _iconCache[app.package] = null);
    });
  }

  Future<void> _guarded(Future<void> Function() fn) async {
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      await fn();
      await _load();
    } catch (err) {
      _markUnauthorized(err);
      if (mounted) {
        setState(() => _error =
            apiErrorMessage(AppLocalizations.of(context), err));
      }
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  /// Upsert: an existing rule keeps its limits/schedule.
  Future<void> _setMode(LauncherApp app, AppMode mode) async {
    final existing = _ruleFor(app.package);
    final rule = existing != null
        ? AppPolicy(
            package: existing.package,
            mode: mode,
            dailyMinutes: existing.dailyMinutes,
            schedule: existing.schedule,
          )
        : AppPolicy(
            package: app.package,
            mode: mode,
            dailyMinutes: 0,
            schedule: const [],
          );
    await _guarded(() => _api.saveRule(rule));
  }

  Future<void> _addRule() async {
    final l10n = AppLocalizations.of(context);
    final pkg = _pkgCtrl.text.trim();
    if (pkg.isEmpty) {
      setState(() => _error = l10n.errEnterPackage);
      return;
    }
    final minutes = int.tryParse(_minutesCtrl.text.trim()) ?? 0;
    final rule = AppPolicy(
      package: pkg,
      mode: _formMode,
      dailyMinutes: minutes,
      schedule: const [],
    );
    await _guarded(() => _api.saveRule(rule));
    if (mounted) {
      _pkgCtrl.clear();
      _minutesCtrl.text = '0';
    }
  }

  String _initial(LauncherApp app) {
    final label = (app.label.isNotEmpty ? app.label : packageToLabel(app.package)).trim();
    if (label.isEmpty) return '?';
    return label[0].toUpperCase();
  }

  Widget _avatar(LauncherApp app) {
    final bytes = _iconCache[app.package];
    if (bytes != null && bytes.isNotEmpty) {
      return CircleAvatar(
        radius: 24,
        backgroundImage: MemoryImage(bytes),
      );
    }
    return CircleAvatar(
      radius: 24,
      backgroundColor:
          HSLColor.fromAHSL(1, packageHue(app.package).toDouble(), 0.55, 0.38)
              .toColor(),
      child: Text(
        _initial(app),
        style: const TextStyle(
          color: Colors.white,
          fontWeight: FontWeight.bold,
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final paired = ref.watch(sessionProvider.select((s) => s.paired));

    return RefreshIndicator(
      onRefresh: _load,
      child: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          Row(
            children: [
              Text(l10n.navApps,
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
          if (_loading) ...[
            const SizedBox(height: 12),
            const LinearProgressIndicator(),
          ],
          if (_error != null) ...[
            const SizedBox(height: 12),
            Text(l10n.commonError(_error!),
                style: TextStyle(color: Theme.of(context).colorScheme.error)),
          ],
          const SizedBox(height: 12),
          if (!_loading && _apps.isEmpty)
            Padding(
              padding: const EdgeInsets.symmetric(vertical: 24),
              child: Text(l10n.appsEmpty),
            )
          else
            GridView.builder(
              shrinkWrap: true,
              physics: const NeverScrollableScrollPhysics(),
              gridDelegate: const SliverGridDelegateWithMaxCrossAxisExtent(
                maxCrossAxisExtent: 320,
                mainAxisSpacing: 12,
                crossAxisSpacing: 12,
                childAspectRatio: 1.35,
              ),
              itemCount: _apps.length,
              itemBuilder: (context, i) {
                final app = _apps[i];
                final rule = _ruleFor(app.package);
                return Card(
                  child: Padding(
                    padding: const EdgeInsets.all(12),
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Row(
                          children: [
                            _avatar(app),
                            const SizedBox(width: 12),
                            Expanded(
                              child: Column(
                                crossAxisAlignment: CrossAxisAlignment.start,
                                children: [
                                  Text(
                                    app.label,
                                    style: Theme.of(context).textTheme.titleMedium,
                                    maxLines: 1,
                                    overflow: TextOverflow.ellipsis,
                                  ),
                                  Text(
                                    app.package,
                                    style: Theme.of(context).textTheme.bodySmall,
                                    maxLines: 1,
                                    overflow: TextOverflow.ellipsis,
                                  ),
                                ],
                              ),
                            ),
                          ],
                        ),
                        const SizedBox(height: 8),
                        Wrap(
                          spacing: 6,
                          runSpacing: 6,
                          children: [
                            Chip(
                                label: Text(rule == null
                                    ? l10n.appsNoRule
                                    : modeLabel(l10n, rule.mode))),
                            if (rule?.mode == AppMode.limit)
                              Chip(
                                  label: Text(l10n
                                      .appsMinutesPerDay(rule!.dailyMinutes))),
                          ],
                        ),
                        const Spacer(),
                        Wrap(
                          spacing: 4,
                          runSpacing: 4,
                          children: [
                            TextButton(
                              onPressed: _busy
                                  ? null
                                  : () => _setMode(app, AppMode.allow),
                              child: Text(l10n.appsAllow),
                            ),
                            TextButton(
                              onPressed: _busy
                                  ? null
                                  : () => _setMode(app, AppMode.block),
                              child: Text(l10n.appsBlock),
                            ),
                            TextButton(
                              onPressed: (_busy || rule == null)
                                  ? null
                                  : () => _guarded(
                                      () => _api.grant(app.package, 15)),
                              child: Text(l10n.appsPlus15),
                            ),
                            TextButton(
                              onPressed: (_busy || rule == null)
                                  ? null
                                  : () => _guarded(
                                      () => _api.deleteRule(app.package)),
                              style: TextButton.styleFrom(
                                foregroundColor:
                                    Theme.of(context).colorScheme.error,
                              ),
                              child: Text(l10n.commonDelete),
                            ),
                          ],
                        ),
                      ],
                    ),
                  ),
                );
              },
            ),
          const SizedBox(height: 16),
          Card(
            child: Padding(
              padding: const EdgeInsets.all(16),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(l10n.appsAddRule,
                      style: Theme.of(context).textTheme.titleMedium),
                  const SizedBox(height: 12),
                  TextField(
                    controller: _pkgCtrl,
                    decoration: InputDecoration(
                      labelText: l10n.appsPackage,
                      hintText: l10n.appsPackageHint,
                      border: const OutlineInputBorder(),
                    ),
                  ),
                  const SizedBox(height: 12),
                  DropdownButtonFormField<AppMode>(
                    initialValue: _formMode,
                    decoration: InputDecoration(
                      labelText: l10n.appsMode,
                      border: const OutlineInputBorder(),
                    ),
                    items: AppMode.values
                        .map((m) => DropdownMenuItem(
                              value: m,
                              child: Text(modeLabel(l10n, m)),
                            ))
                        .toList(),
                    onChanged: (v) {
                      if (v != null) setState(() => _formMode = v);
                    },
                  ),
                  const SizedBox(height: 12),
                  TextField(
                    controller: _minutesCtrl,
                    decoration: InputDecoration(
                      labelText: l10n.appsMinutesPerDayField,
                      border: const OutlineInputBorder(),
                    ),
                    keyboardType: TextInputType.number,
                  ),
                  const SizedBox(height: 12),
                  FilledButton(
                    onPressed: _busy ? null : _addRule,
                    child: Text(l10n.commonAdd),
                  ),
                ],
              ),
            ),
          ),
        ],
      ),
    );
  }
}
