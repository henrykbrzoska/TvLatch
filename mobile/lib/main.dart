import 'package:intl/date_symbol_data_local.dart';
import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import 'l10n/app_localizations.dart';
import 'src/locale.dart';
import 'src/screens/apps_screen.dart';
import 'src/screens/journal_screen.dart';
import 'src/screens/pair_screen.dart';
import 'src/screens/schedules_screen.dart';
import 'src/screens/settings_screen.dart';
import 'src/screens/status_screen.dart';
import 'src/session.dart';

Future<void> main() async {
  // Locale data for DateFormat (dates/times in every supported language).
  await initializeDateFormatting();
  runApp(const ProviderScope(child: TvLatchApp()));
}

class TvLatchApp extends ConsumerWidget {
  const TvLatchApp({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final locale = ref.watch(localeProvider);
    return MaterialApp(
      title: 'TvLatch',
      debugShowCheckedModeBanner: false,
      // Delegates come from material_ui (its own Material/Widgets/Cupertino
      // localizations), so the app never imports package:flutter/material.dart.
      localizationsDelegates: [
        AppLocalizations.delegate,
        ...GlobalMaterialLocalizations.delegates,
      ],
      supportedLocales: [
        for (final language in kLanguages) Locale(language.code),
      ],
      locale: locale,
      theme: ThemeData(
        useMaterial3: true,
        brightness: Brightness.dark,
        colorScheme: ColorScheme.fromSeed(
          seedColor: const Color(0xFF8AB4F8),
          brightness: Brightness.dark,
        ),
      ),
      home: const _Root(),
    );
  }
}

/// Root: when not paired -> Pairing screen; otherwise bottom navigation
/// with 5 tabs. Reacts globally to 401 (unauthorizedProvider): message +
/// redirect to Pairing.
class _Root extends ConsumerWidget {
  const _Root();

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l10n = AppLocalizations.of(context);
    ref.listen<bool>(unauthorizedProvider, (prev, next) {
      if (next != true) return;
      ref.read(unauthorizedProvider.notifier).state = false;
      ref.read(sessionProvider.notifier).unpair();
      if (!context.mounted) return;
      showDialog<void>(
        context: context,
        builder: (ctx) => AlertDialog(
          title: Text(l10n.commonSessionExpiredTitle),
          content: Text(l10n.commonSessionExpiredBody),
          actions: [
            FilledButton(
              onPressed: () => Navigator.of(ctx).pop(),
              child: Text(l10n.commonOk),
            ),
          ],
        ),
      );
    });

    final paired = ref.watch(sessionProvider.select((s) => s.paired));
    if (!paired) {
      return Scaffold(
        appBar: AppBar(title: Text(l10n.pairingTitle)),
        body: const PairScreen(),
      );
    }
    return const _HomeShell();
  }
}

class _HomeShell extends ConsumerStatefulWidget {
  const _HomeShell();

  @override
  ConsumerState<_HomeShell> createState() => _HomeShellState();
}

class _HomeShellState extends ConsumerState<_HomeShell> {
  int _index = 0;

  static const _pages = [
    StatusScreen(),
    AppsScreen(),
    SchedulesScreen(),
    JournalScreen(),
    SettingsScreen(),
  ];

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final titles = [
      l10n.navStatus,
      l10n.navApps,
      l10n.navSchedules,
      l10n.navLog,
      l10n.navSettings,
    ];
    return Scaffold(
      appBar: AppBar(title: Text(titles[_index])),
      body: IndexedStack(index: _index, children: _pages),
      bottomNavigationBar: BottomNavigationBar(
        type: BottomNavigationBarType.fixed,
        currentIndex: _index,
        onTap: (i) => setState(() => _index = i),
        items: [
          BottomNavigationBarItem(
            icon: const Icon(Icons.monitor_heart_outlined),
            label: l10n.navStatus,
          ),
          BottomNavigationBarItem(
            icon: const Icon(Icons.apps),
            label: l10n.navApps,
          ),
          BottomNavigationBarItem(
            icon: const Icon(Icons.schedule),
            label: l10n.navSchedules,
          ),
          BottomNavigationBarItem(
            icon: const Icon(Icons.list_alt),
            label: l10n.navLog,
          ),
          BottomNavigationBarItem(
            icon: const Icon(Icons.settings),
            label: l10n.navSettings,
          ),
        ],
      ),
    );
  }
}
