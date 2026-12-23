/// Runs contracts as tests of `package:test`, without needing it.
library;

import 'dart:convert';
import 'dart:io';

/// One rule of a contract, already checked.
class Rule {
  final String id, message;
  final bool ok;
  Rule(this.id, this.ok, this.message);

  /// Fails if the rule does not hold, and says why.
  void verify() {
    if (!ok) throw Exception(message);
  }
}

/// Checks the proof files in these files and folders, or in the whole package. Each rule becomes a test of its own:
///
/// ```dart
/// void main() {
///   for (final rule in checkContracts(['test'])) {
///     test(rule.id, rule.verify);
///   }
/// }
/// ```
///
/// A test that passes is no proof. holdsup can only run Dart code on many inputs, which it calls TESTED. [accept] says which verdicts
/// besides PROVEN pass: BOUNDED, TESTED or UNKNOWN.
///
/// It needs holdsup's engine, on PATH or where the environment variable HOLDSUP_BIN says. `dart test` remembers no results.
List<Rule> checkContracts([List<String> paths = const [], List<String> accept = const ['TESTED']]) {
  final set = Platform.environment['HOLDSUP_BIN'] ?? '';
  final arguments = [
    'check', '--json', '--language', 'dart',
    for (final a in accept) ...['--accept', a],
    for (final p in paths) p.startsWith('-') ? './$p' : p,
  ];
  final ProcessResult run;
  try {
    run = Process.runSync(set.isEmpty ? 'holdsup' : set, arguments, stdoutEncoding: utf8, stderrEncoding: utf8);
  } on ProcessException catch (e) {
    throw Exception("holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.\n$e");
  }
  final Object? report;
  try {
    report = jsonDecode(run.stdout);
  } on FormatException {
    throw Exception('holdsup stopped without a result: ${run.stderr.trim()}');
  }
  if (report is! Map || report['schema'] != 1) throw Exception("this version of holdsup prints results that this package can't read");
  final errors = [for (final e in report['errors']) '${e['file']}:${e['line']}: ${e['message']}'];
  if (errors.isNotEmpty) throw Exception(errors.join('\n'));
  final rules = [for (final r in report['results']) Rule(r['id'], r['ok'] == true, r['message'])];
  if (rules.isEmpty) throw Exception('holdsup found no contracts');
  return rules;
}
