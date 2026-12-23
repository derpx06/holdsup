// Writes the program that loads the proof files, and tells Dart where it finds their packages.
// Arguments: this folder, the project, the folder to write to, and the proof files.

import 'dart:convert';
import 'dart:io';

void main(List<String> arguments) {
  final [here, root, out, ...files] = arguments;
  final config = File('$root/.dart_tool/package_config.json');
  final packages = [
    if (config.existsSync())
      for (final p in jsonDecode(config.readAsStringSync())['packages'])
        if (p['name'] != 'holdsup') {...p as Map, 'rootUri': config.absolute.uri.resolve(p['rootUri']).toString()},
    {'name': 'holdsup', 'rootUri': Uri.directory(here).toString(), 'packageUri': 'lib/', 'languageVersion': '3.0'},
  ];
  File('$out/package_config.json').writeAsStringSync(jsonEncode({'configVersion': 2, 'packages': packages}));
  final main = StringBuffer("import 'package:holdsup/runner.dart';\n");
  for (final (i, f) in files.indexed) {
    // These may stand in a URI, but not between quotes, or not where the runner looks for the file in a stack trace.
    final uri = '${Uri.file(f)}'.replaceAllMapped(RegExp(r"[$'()]"), (c) => '%${c[0]!.codeUnitAt(0).toRadixString(16)}');
    main.writeln("import '$uri' as proof$i;");
  }
  main.writeln('void main(List<String> arguments) => run(arguments[0], [${[for (var i = 0; i < files.length; i++) 'proof$i.main'].join(', ')}]);');
  File('$out/main.dart').writeAsStringSync('$main');
}
