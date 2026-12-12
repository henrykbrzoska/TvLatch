// Key-parity check for the ARB files in lib/l10n.
//
// Every app_<code>.arb must have exactly the same message keys as the English
// template (app_en.arb): no missing keys, no extra keys, no empty values.
// Metadata keys ("@@locale" and "@key" descriptors) are ignored, except that
// the "@@locale" value must match the file's language code.
//
// Run from mobile/:
//   E:\flutter-sdk\flutter\bin\cache\dart-sdk\bin\dart.exe run tool/check_arb_parity.dart
// Exit code 0 = OK, 1 = problems found.
import 'dart:convert';
import 'dart:io';

const _dir = 'lib/l10n';
const _template = 'app_en.arb';

Map<String, dynamic> _load(File f) {
  final decoded = jsonDecode(f.readAsStringSync());
  if (decoded is! Map<String, dynamic>) {
    throw FormatException('${f.path}: top level is not a JSON object');
  }
  return decoded;
}

/// Message keys only (drops "@@locale" and "@..." metadata).
Map<String, String> _messages(Map<String, dynamic> arb) {
  final out = <String, String>{};
  for (final entry in arb.entries) {
    if (entry.key.startsWith('@')) continue;
    out[entry.key] = entry.value is String ? entry.value as String : '';
  }
  return out;
}

void main() {
  final dir = Directory(_dir);
  if (!dir.existsSync()) {
    stderr.writeln('ERROR: $_dir not found (run from mobile/).');
    exit(1);
  }

  final templateFile = File('$_dir/$_template');
  final template = _messages(_load(templateFile));
  final problems = <String>[];

  // Template itself: no empty values.
  for (final e in template.entries) {
    if (e.value.trim().isEmpty) {
      problems.add('$_template: empty value for "${e.key}"');
    }
  }

  final arbFiles = dir
      .listSync()
      .whereType<File>()
      .where((f) => f.path.endsWith('.arb'))
      .toList()
    ..sort((a, b) => a.path.compareTo(b.path));

  var checked = 0;
  for (final file in arbFiles) {
    final name = file.uri.pathSegments.last;
    if (name == _template) continue;
    checked++;
    final raw = _load(file);
    final code = RegExp(r'^app_(.+)\.arb$').firstMatch(name)?.group(1);
    if (raw['@@locale'] != code) {
      problems.add('$name: @@locale is "${raw['@@locale']}", expected "$code"');
    }
    final msgs = _messages(raw);
    for (final key in template.keys) {
      if (!msgs.containsKey(key)) {
        problems.add('$name: missing key "$key"');
      }
    }
    for (final e in msgs.entries) {
      if (!template.containsKey(e.key)) {
        problems.add('$name: extra key "${e.key}" (not in $_template)');
      } else if (e.value.trim().isEmpty) {
        problems.add('$name: empty value for "${e.key}"');
      }
    }
  }

  if (problems.isEmpty) {
    stdout.writeln(
        'ARB parity OK: ${template.length} keys x ${checked + 1} locales '
        '(template $_template + $checked translations).');
    exit(0);
  }
  for (final p in problems) {
    stdout.writeln('PROBLEM: $p');
  }
  stdout.writeln('${problems.length} problem(s) found.');
  exit(1);
}
