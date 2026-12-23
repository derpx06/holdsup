<?php

declare(strict_types=1);

// Runs the real functions for holdsup. One JSON object per line each way; see protocol/PROTOCOL.md.
//
// The protocol goes through the files that HOLDSUP_REQUESTS and HOLDSUP_REPLIES name. Standard output is for what the code prints.

namespace Holdsup\Runner;

use Holdsup\Contract;

require __DIR__ . '/src/load.php';

/** The source of a rule, to show to people. */
function text(string $name, \Closure $rule): string
{
    $code = new \ReflectionFunction($rule);
    $lines = array_slice(file($code->getFileName()), $code->getStartLine() - 1, $code->getEndLine() - $code->getStartLine() + 1);
    $after = preg_replace('~^.*?' . preg_quote($name, '~') . '~', '', implode('', $lines), 1);
    $body = '~fn\s*\([^)]*\)[^=]*=>\s*((?:[^][(),]|(\((?:[^()]|(?2))*\))|(\[(?:[^][]|(?3))*\]))+)~';
    return preg_match($body, $after, $m) ? trim(preg_replace('~\s+~', ' ', $m[1])) : $name;
}

function describe(): array
{
    $rules = fn($rs) => array_map(fn($n, $r) => ['name' => (string) $n, 'text' => text((string) $n, $r)], array_keys($rs), $rs);
    $one = fn(Contract $c) => [
        'id' => $c->id, 'label' => $c->label, 'file' => $c->file, 'line' => $c->line,
        'inputs' => array_map(fn($n, $d) => [$n, $d->vir], array_keys($c->inputs), $c->inputs),
        'requires' => $rules($c->requires), 'ensures' => $rules($c->ensures),
        'may_fail' => $c->mayFail ? text('mayFail', $c->mayFail) : null,
    ];
    return ['protocol' => 1, 'language' => 'php', 'contracts' => array_map($one, array_values(Contract::$all))];
}

function encode(mixed $v): mixed
{
    return match (true) {
        is_int($v) => abs($v) <= 2 ** 53 ? $v : (string) $v,
        is_float($v) => match (true) {
            is_nan($v) => 'NaN',
            is_infinite($v) => $v > 0 ? 'Infinity' : '-Infinity',
            $v === 0.0 && fdiv(1, $v) < 0 => '-0',
            default => $v,
        },
        is_array($v) => array_is_list($v) ? array_map(encode(...), $v) : (object) array_map(encode(...), $v),
        $v instanceof \UnitEnum => $v->name,
        $v instanceof \Stringable => (string) $v,
        is_object($v) => (object) array_map(encode(...), get_object_vars($v)),
        is_resource($v) => get_debug_type($v),
        default => $v,
    };
}

function call(Contract $c, array $json): array
{
    // Fresh values each time, so that code which changes its inputs can't affect the rules.
    $fresh = function () use ($c, $json) {
        $given = [];
        foreach ($c->inputs as $n => $d) {
            $given[$n] = ($d->decode)($json[$n]);
        }
        return $given;
    };
    $holds = function (\Closure $rule, mixed ...$result) use ($fresh) {
        $params = array_slice((new \ReflectionFunction($rule))->getParameters(), count($result));
        $given = array_intersect_key($fresh(), array_flip(array_map(fn($p) => $p->getName(), $params)));
        try {
            return $rule(...$result, ...$given) === true;
        } catch (\Throwable) {
            return false;
        }
    };
    foreach ($c->requires as $rule) {
        if (!$holds($rule)) {
            return ['allowed' => false];
        }
    }
    $given = $fresh();
    try {
        $result = ($c->fn)(...$given);
    } catch (\Throwable $e) {
        return ['allowed' => true, 'threw' => get_class($e) . ': ' . $e->getMessage(), 'may_fail' => $c->mayFail !== null && $holds($c->mayFail)];
    }
    $returned = encode($result);
    return ['allowed' => true, 'returned' => $returned, 'rules' => (object) array_map(fn($r) => $holds($r, $result), $c->ensures)];
}

// PHP has a name of its own for a descriptor.
$name = fn($variable) => str_replace('/dev/fd/', 'php://fd/', getenv($variable));
$in = fopen($name('HOLDSUP_REQUESTS'), 'rb');
$out = fopen($name('HOLDSUP_REPLIES'), 'wb');
ini_set('serialize_precision', '-1');
$broken = null;
try {
    foreach (array_slice($argv, 1) as $file) {
        (static function () use ($file) { require $file; })();
    }
} catch (\Throwable $e) {
    // Where the proof file went wrong, not where this library noticed.
    $places = array_filter([['file' => $e->getFile(), 'line' => $e->getLine()], ...$e->getTrace()], fn($p) => !str_starts_with($p['file'] ?? __DIR__, __DIR__));
    $at = reset($places);
    $broken = get_class($e) . ": {$e->getMessage()}" . ($at ? "\n{$at['file']}:{$at['line']}" : '');
}
while (($line = fgets($in)) !== false) {
    $request = json_decode($line, true);
    try {
        $reply = match (true) {
            $broken !== null => ['error' => $broken],
            $request['op'] === 'describe' => describe(),
            $request['op'] === 'call' => call(Contract::$all[$request['contract']], $request['inputs']),
            default => ['error' => "unknown request {$request['op']}"],
        };
        $text = json_encode($reply, JSON_THROW_ON_ERROR | JSON_PRESERVE_ZERO_FRACTION | JSON_INVALID_UTF8_SUBSTITUTE);
    } catch (\Throwable $e) {
        $text = json_encode(['error' => $e->getMessage()], JSON_INVALID_UTF8_SUBSTITUTE);
    }
    fwrite($out, $text . "\n");
}
