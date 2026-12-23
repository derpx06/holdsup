import 'dart:io';

import 'package:holdsup/testing.dart';
import 'package:test/test.dart';

void main() {
  final accept = Platform.environment['ACCEPT']?.split(' ').where((a) => a != '').toList() ?? ['TESTED'];
  for (final rule in checkContracts([Platform.environment['PROOFS']!], accept)) {
    test(rule.id, rule.verify);
  }
}
