import 'dart:io';

/// The full path of the engine on Windows. A script would be run by cmd.exe, which also runs what comes after an `&` in a path.
String windowsEngine(String set, String path) {
  if (RegExp(r'\.(cmd|bat)[. ]*$', caseSensitive: false).hasMatch(set)) throw ArgumentError('HOLDSUP_BIN has to be holdsup.exe itself, not a script');
  final name = set.isEmpty ? 'holdsup' : set;
  final folders = name.contains(RegExp(r'[/\\:]')) ? [''] : [for (final f in path.split(';')) if (File(f).isAbsolute) '$f/'];
  for (final f in folders) {
    for (final file in ['$f$name', '$f$name.exe']) {
      if (file.toLowerCase().endsWith('.exe') && File(file).existsSync()) return File(file).absolute.path;
    }
  }
  throw ArgumentError("holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.");
}
