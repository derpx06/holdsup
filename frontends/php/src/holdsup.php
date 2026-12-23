<?php

declare(strict_types=1);

// The library that `*.proof.php` files use: `contract`, and the ranges for its inputs.

namespace Holdsup;

final class Domain
{
    /** @param array $vir the range as in docs/VIR.md. @param \Closure $decode makes a PHP value from its JSON */
    public function __construct(public readonly array $vir, public readonly \Closure $decode)
    {
    }
}

final class Contract
{
    /** @var array<string, Contract> the contracts that were declared, by id */
    public static array $all = [];

    public function __construct(
        public readonly string $id,
        public readonly string $label,
        public readonly string $file,
        public readonly int $line,
        public readonly \Closure $fn,
        public readonly array $inputs,
        public readonly array $requires,
        public readonly array $ensures,
        public readonly ?\Closure $mayFail,
    ) {
    }
}

/** Every int, or those from `$min` to `$max`. */
function int(int $min = PHP_INT_MIN, int $max = PHP_INT_MAX): Domain
{
    return new Domain(['int_range' => [(string) $min, (string) $max]], fn($j) => (int) $j);
}

/** Every float, including NAN and INF. With bounds: every finite float between them. */
function number(int|float|null $min = null, int|float|null $max = null): Domain
{
    if (($min === null) !== ($max === null)) {
        throw new \InvalidArgumentException('`number` takes two bounds or none');
    }
    $bits = fn($x) => '0x' . bin2hex(pack('E', $x));
    return new Domain(
        $min === null ? ['f64_any' => true] : ['f64_range' => [$bits($min), $bits($max)]],
        fn($j) => match ($j) { 'NaN' => NAN, 'Infinity' => INF, '-Infinity' => -INF, '-0' => -0.0, default => (float) $j },
    );
}

function bool(): Domain
{
    return new Domain(['bool_any' => true], fn($j) => $j);
}

/** One of these strings or enum cases. */
function oneOf(string|\UnitEnum ...$values): Domain
{
    $names = array_map(fn($v) => is_string($v) ? $v : $v->name, $values);
    return new Domain(['union_of' => array_map(fn($n) => [$n, ['unit_any' => true]], $names)], fn($j) => $values[array_search($j, $names, true)]);
}

/** Lists with a length from `$min` to `$max`. PHP keeps the names `array` and `list` for itself. */
function arrayOf(Domain $item, int $max, int $min = 0): Domain
{
    return new Domain(['array_of' => $item->vir, 'min' => $min, 'max' => $max], fn($j) => array_map($item->decode, $j));
}

/** A list with exactly these items. */
function tuple(Domain ...$items): Domain
{
    $fields = array_map(fn($i, $d) => [(string) $i, $d->vir], array_keys($items), $items);
    return new Domain(['record_of' => $fields], fn($j) => array_map(fn($d, $x) => ($d->decode)($x), $items, $j));
}

/** An array with these keys. @param array<string, Domain> $fields */
function record(array $fields): Domain
{
    $vir = array_map(fn($n, $d) => [(string) $n, $d->vir], array_keys($fields), $fields);
    return new Domain(['record_of' => $vir], fn($j) => array_combine(array_keys($fields), array_map(fn($n, $d) => ($d->decode)($j[$n]), array_keys($fields), $fields)));
}

/** A value or null. */
function optional(Domain $item): Domain
{
    return new Domain(['option_of' => $item->vir], fn($j) => $j === null ? null : ($item->decode)($j));
}

/**
 * States what `$fn` must do for every input in the ranges. `ensures` rules take the result, and all rules take the inputs
 * that they need, by name. `mayFail` says for which inputs `$fn` may throw.
 *
 * @param array<string, Domain> $inputs
 * @param array<string, \Closure> $ensures
 * @param array<string, \Closure> $requires
 */
function contract(callable $fn, array $inputs, array $ensures = [], array $requires = [], ?\Closure $mayFail = null, ?string $name = null): void
{
    $fn = \Closure::fromCallable($fn);
    $code = new \ReflectionFunction($fn);
    $class = $code->getClosureScopeClass();
    $label = $name ?? (str_contains($code->getName(), '{closure') ? 'function' : ($class ? "$class->name::" : '') . $code->getName());

    // A mistake in the contract is not a bug in the code under test.
    $needs = function (string $what, \Closure $f, int $skip) use ($inputs) {
        $params = array_slice((new \ReflectionFunction($f))->getParameters(), $skip);
        foreach ($params as $p) {
            if (!$p->isOptional() && !array_key_exists($p->getName(), $inputs)) {
                throw new \InvalidArgumentException("$what uses `\${$p->getName()}`, which is not an input");
            }
        }
        return array_map(fn($p) => $p->getName(), $params);
    };
    $unknown = array_diff(array_keys($inputs), $needs("`$label`", $fn, 0));
    if ($unknown && !$code->isVariadic()) {
        throw new \InvalidArgumentException("`$label` has no parameter `\$" . reset($unknown) . '`');
    }
    foreach ($ensures as $n => $rule) {
        $needs("the rule `$n`", $rule, 1);
    }
    foreach ($requires + array_filter(['mayFail' => $mayFail]) as $n => $rule) {
        $needs("the rule `$n`", $rule, 0);
    }

    $at = debug_backtrace(DEBUG_BACKTRACE_IGNORE_ARGS, 1)[0];
    $root = realpath(getcwd()) . DIRECTORY_SEPARATOR;
    $file = str_replace('\\', '/', str_starts_with($at['file'], $root) ? substr($at['file'], strlen($root)) : $at['file']);
    $id = "$file#$label";
    for ($k = 2; isset(Contract::$all[$id]); $k++) {
        $id = "$file#$label.$k";
    }
    Contract::$all[$id] = new Contract($id, $label, $file, $at['line'], $fn, $inputs, $requires, $ensures, $mayFail);
}
