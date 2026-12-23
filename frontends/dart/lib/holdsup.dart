/// The library that `*_proof.dart` files use: [contract], and the ranges for its inputs.
library;

import 'dart:typed_data';

/// A range of values. [vir] is the range as in docs/VIR.md, and [decode] makes a value from its JSON.
class Domain<T> {
  final Object vir;
  final T Function(dynamic) decode;
  Domain(this.vir, this.decode);
}

/// Whole numbers from [min] to [max]. Not called `int`, because that would hide the type.
Domain<int> integer([int min = -0x8000000000000000, int max = 0x7fffffffffffffff]) =>
    Domain({'int_range': ['$min', '$max']}, (j) => int.parse('$j'));

/// Integers of any size. Without a bound, there is none on that side.
Domain<BigInt> bigInt([BigInt? min, BigInt? max]) =>
    Domain({'int_range': [min?.toString(), max?.toString()]}, (j) => BigInt.parse('$j'));

/// Every double, including NaN and infinities. With bounds: every finite double between them.
Domain<double> number([double? min, double? max]) {
  if ((min == null) != (max == null)) throw ArgumentError('`number` takes two bounds or none');
  String bits(double x) {
    final b = ByteData(8)..setFloat64(0, x);
    return '0x${[0, 4].map((i) => b.getUint32(i).toRadixString(16).padLeft(8, '0')).join()}';
  }

  return Domain(min == null ? {'f64_any': true} : {'f64_range': [bits(min), bits(max!)]}, (j) => j is num ? j.toDouble() : double.parse(j));
}

Domain<bool> boolean() => Domain({'bool_any': true}, (j) => j);

/// One of these strings or enum values.
Domain<T> oneOf<T extends Object>(List<T> values) {
  String name(T v) => v is Enum ? v.name : '$v';
  return Domain({'union_of': [for (final v in values) [name(v), {'unit_any': true}]]}, (j) => values.firstWhere((v) => name(v) == j));
}

/// Lists with a length from [min] to [max]. The function may change them.
Domain<List<T>> list<T>(Domain<T> item, {required int max, int min = 0}) =>
    Domain({'array_of': item.vir, 'min': min, 'max': max}, (j) => [for (final x in j) item.decode(x)]);

/// A Dart record with two values.
Domain<(A, B)> tuple<A, B>(Domain<A> a, Domain<B> b) =>
    Domain({'record_of': [['0', a.vir], ['1', b.vir]]}, (j) => (a.decode(j[0]), b.decode(j[1])));

Domain<(A, B, C)> tuple3<A, B, C>(Domain<A> a, Domain<B> b, Domain<C> c) =>
    Domain({'record_of': [['0', a.vir], ['1', b.vir], ['2', c.vir]]}, (j) => (a.decode(j[0]), b.decode(j[1]), c.decode(j[2])));

/// An object with fields. [declare] names them, and returns a function that makes the object.
Domain<T> record<T>(T Function() Function(Fields) declare) {
  final fields = Fields();
  final make = declare(fields);
  return Domain({'record_of': fields.vir}, (j) {
    fields.fill(j);
    return make();
  });
}

/// A value or null.
Domain<T?> optional<T extends Object>(Domain<T> item) => Domain({'option_of': item.vir}, (j) => j == null ? null : item.decode(j));

/// An input. Call it to get its value: `price()`.
class Input<T> {
  final String name;
  final Domain<T> _domain;
  T Function() _value;
  Input._(this.name, this._domain) : _value = (() => throw StateError('`$name` can only be read inside a rule or `call`'));

  T call() => _value();

  void _fill(dynamic json) {
    final value = _domain.decode(json);
    _value = () => value;
  }
}

/// Names with their ranges.
class Fields {
  final List<Input> _inputs = [];

  Input<T> input<T>(String name, Domain<T> domain) {
    final i = Input._(name, domain);
    _inputs.add(i);
    return i;
  }

  List<Object> get vir => [for (final i in _inputs) [i.name, i._domain.vir]];

  /// Always makes new values.
  void fill(dynamic json) {
    for (final i in _inputs) {
      i._fill(json[i.name]);
    }
  }
}

/// What a function must do.
class Contract extends Fields {
  final String name;
  final StackTrace at;
  final Map<String, bool Function()> requirements = {};
  final Map<String, bool Function(dynamic)> promises = {};
  bool Function()? failure;
  Object? Function()? function;
  Contract._(this.name, this.at);

  /// What callers promise. Inputs that break it are not tried.
  void requires(String name, bool Function() rule) => requirements[name] = rule;

  /// The inputs for which the function may throw.
  void mayFail(bool Function() rule) => failure = rule;

  /// Runs the function under test.
  Call<R> call<R>(R Function() run) {
    if (function != null) throw StateError('`$name` has more than one `call`');
    function = run;
    return Call._(this);
  }
}

class Call<R> {
  final Contract _contract;
  Call._(this._contract);

  /// What the function promises about its result.
  void ensures(String name, bool Function(R result) rule) => _contract.promises[name] = (r) => rule(r as R);
}

/// The contracts that were declared, in order.
final List<Contract> declared = [];

/// States what a function must do. [name] is what reports call it.
void contract(String name, void Function(Contract c) declare) {
  final c = Contract._(name, StackTrace.current);
  declare(c);
  if (c.function == null) throw StateError('the contract for `$name` has no `call`');
  declared.add(c);
}
