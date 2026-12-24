/// Runs the real functions for holdsup. One JSON object per line each way; see protocol/PROTOCOL.md.
///
/// The protocol goes through the files that HOLDSUP_REQUESTS and HOLDSUP_REPLIES name. Standard output is for what the code prints.
library;

import 'dart:convert';
import 'dart:io';
import 'holdsup.dart';

class _Loaded {
  final String file, path;
  final int line;
  final Contract contract;
  _Loaded(this.file, this.path, this.line, this.contract);
}

final Map<String, _Loaded> _contracts = {};

/// On Windows it is a pipe, `\\.\pipe\name`. Dart would take the `.` out of the path, but not a `?`, which means the same there.
File _named(String variable) => File(Platform.environment[variable]!.replaceFirst(r'\\.\', r'\\?\'));

void run(String root, List<void Function()> proofs) {
  final output = _named('HOLDSUP_REPLIES').openSync(mode: FileMode.writeOnly);
  Object? broken;
  try {
    for (final p in proofs) {
      p();
    }
    declared.forEach((c) => _add(root, c));
  } catch (e) {
    broken = _failure(e);
  }
  for (final line in _lines(_named('HOLDSUP_REQUESTS').openSync())) {
    Object reply;
    try {
      final request = jsonDecode(line);
      reply = switch (request['op']) {
        _ when broken != null => {'error': broken},
        'describe' => _describe(),
        'call' => _call(_contracts[request['contract']]!.contract, request['inputs']),
        final op => {'error': 'unknown request $op'},
      };
    } catch (e) {
      reply = {'error': _failure(e)};
    }
    output.writeStringSync('${jsonEncode(reply)}\n');
  }
}

Iterable<String> _lines(RandomAccessFile input) sync* {
  final buffer = <int>[];
  while (true) {
    final chunk = input.readSync(65536);
    if (chunk.isEmpty) return;
    buffer.addAll(chunk);
    for (var end = buffer.indexOf(10); end >= 0; end = buffer.indexOf(10)) {
      yield utf8.decode(buffer.sublist(0, end));
      buffer.removeRange(0, end + 1);
    }
  }
}

void _add(String root, Contract c) {
  final at = RegExp(r'\((file://[^)]*_proof\.dart):(\d+):\d+\)').firstMatch('${c.at}')!;
  var file = Uri.parse(at[1]!).toFilePath();
  if (Platform.isWindows) file = file.replaceAll('\\', '/');
  final path = file.startsWith('$root/') ? file.substring(root.length + 1) : file;
  var id = '$path#${c.name}';
  for (var n = 2; _contracts.containsKey(id); n++) {
    id = '$path#${c.name}.$n';
  }
  _contracts[id] = _Loaded(file, path, int.parse(at[2]!), c);
}

String _failure(Object e) => '${e.runtimeType}: $e';

Map<String, Object?> _describe() {
  List<Object> rules(_Loaded l, Iterable<String> names) => [for (final n in names) {'name': n, 'text': _text(l, "'$n'") ?? _text(l, '"$n"') ?? n}];
  return {
    'protocol': 1,
    'language': 'dart',
    'contracts': [
      for (final MapEntry(key: id, value: l) in _contracts.entries)
        {
          'id': id, 'label': l.contract.name, 'file': l.path, 'line': l.line, 'inputs': l.contract.vir,
          'requires': rules(l, l.contract.requirements.keys), 'ensures': rules(l, l.contract.promises.keys),
          'may_fail': l.contract.failure == null ? null : _text(l, 'mayFail') ?? 'mayFail',
        },
    ],
  };
}

/// The source of a rule, to show to people: what follows the arrow after its name.
String? _text(_Loaded l, String name) {
  final code = File(l.file).readAsLinesSync().skip(l.line - 1).join(' ');
  final at = code.indexOf(name);
  if (at < 0) return null;
  final arrow = RegExp(r'^[,(]\s*\(\w*\)\s*=>\s*').firstMatch(code.substring(at + name.length));
  if (arrow == null) return null;
  final body = code.substring(at + name.length + arrow.end);
  var depth = 0;
  for (var i = 0; i < body.length; i++) {
    if ('([{'.contains(body[i])) depth++;
    if (depth == 0 && ')]},'.contains(body[i])) return body.substring(0, i).replaceAll(RegExp(r'\s+'), ' ');
    if (')]}'.contains(body[i])) depth--;
  }
  return null;
}

Map<String, Object?> _call(Contract c, dynamic json) {
  // Fresh values each time, so that code which changes its inputs can't affect the rules.
  bool holds(bool Function() rule) {
    try {
      c.fill(json);
      return rule();
    } catch (_) {
      return false;
    }
  }

  // First of all, and not where a failure counts as one of the code: an input that can't be made is an error.
  c.fill(json);
  if (!c.requirements.values.every(holds)) return {'allowed': false};
  c.fill(json);
  final Object? result;
  try {
    result = c.function!();
  } catch (e) {
    return {'allowed': true, 'threw': _failure(e), 'may_fail': c.failure != null && holds(c.failure!)};
  }
  final returned = _encode(result);
  return {
    'allowed': true,
    'returned': returned,
    'rules': {for (final MapEntry(key: n, value: rule) in c.promises.entries) n: holds(() => rule(result))},
  };
}

/// Any value. What JSON can't hold is written as `toString` shows it, unless it has a `toJson`.
Object? _encode(Object? v) {
  final edge = BigInt.two.pow(53);
  switch (v) {
    case null || bool() || String():
      return v;
    case double():
      return v.isFinite && !(v == 0 && v.isNegative) ? v : (v == 0 ? '-0' : '$v');
    case int():
      return _encode(BigInt.from(v));
    case BigInt():
      return v.abs() <= edge ? v.toInt() : '$v';
    case Enum():
      return v.name;
    case Iterable():
      return [for (final x in v) _encode(x)];
    case Map():
      return {for (final MapEntry(:key, :value) in v.entries) '$key': _encode(value)};
  }
  final Object? json;
  try {
    json = (v as dynamic).toJson();
  } on NoSuchMethodError {
    return '$v';
  }
  return _encode(json);
}
