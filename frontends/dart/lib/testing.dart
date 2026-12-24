/// Runs contracts as tests of `package:test`, without needing it.
library;

import 'dart:convert';
import 'dart:io';

import 'src/engine.dart';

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

/// Checks the proof files in these files and folders, or in the whole package. It throws an exception that says what is wrong with every
/// rule that doesn't pass. So a test only has to call it:
///
/// ```dart
/// void main() {
///   test('contracts', () => checkContracts(['test']));
/// }
/// ```
///
/// It returns the rules, for a test of its own for each: `for (final rule in checkContracts(['test'])) test(rule.id, rule.verify);`
///
/// A test that passes is no proof. holdsup can only run Dart code on many inputs, which it calls TESTED. [accept] says which verdicts
/// besides PROVEN pass: BOUNDED, TESTED or UNKNOWN.
///
/// It needs holdsup's engine, on PATH or where the environment variable HOLDSUP_BIN says. `dart test` remembers no results.
List<Rule> checkContracts([List<String> paths = const [], List<String> accept = const ['TESTED']]) {
  // Also printed, because nobody may read the exception of a task.
  Never fail(String message) {
    stderr.writeln(message);
    throw Exception(message);
  }

  final set = Platform.environment['HOLDSUP_BIN'] ?? '';
  final arguments = [
    'check', '--json', '--language', 'dart',
    for (final a in accept) ...['--accept', a],
    for (final p in paths) p.startsWith('-') ? './$p' : p,
  ];
  final ProcessResult run;
  final String bin;
  try {
    bin = Platform.isWindows ? windowsEngine(set, Platform.environment['PATH'] ?? '') : (set.isEmpty ? 'holdsup' : set);
  } on ArgumentError catch (e) {
    fail(e.message);
  }
  try {
    run = Process.runSync(bin, arguments, stdoutEncoding: utf8, stderrEncoding: utf8);
  } on ProcessException catch (e) {
    fail("holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.\n$e");
  }
  final Object? report;
  try {
    report = jsonDecode(run.stdout);
  } on FormatException {
    fail('holdsup stopped without a result: ${run.stderr.trim()}');
  }
  if (report is! Map || report['schema'] != 1) fail("this version of holdsup prints results that this package can't read");
  final errors = [for (final e in report['errors']) '${e['file']}:${e['line']}: ${e['message']}'];
  if (errors.isNotEmpty) fail(errors.join('\n'));
  final left = report['left_out'] ?? 0;
  if (left != 0) fail('holdsup left out $left proof files, so this would pass without them');
  final rules = [for (final r in report['results']) Rule(r['id'], r['ok'] == true, r['message'])];
  if (rules.isEmpty) fail('holdsup found no contracts');
  // What holdsup says about files that it didn't check.
  stderr.write(run.stderr);
  // Here and not when somebody looks at the result, because nobody has to.
  final wrong = [for (final r in rules) if (!r.ok) '${r.id}: ${r.message}'];
  if (wrong.isNotEmpty) fail(wrong.join('\n'));
  return rules;
}
