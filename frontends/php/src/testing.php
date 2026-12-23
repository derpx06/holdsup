<?php

declare(strict_types=1);

namespace Holdsup;

/**
 * Checks the proof files in these files and folders, or in the whole project. As a data provider of PHPUnit, it makes each rule
 * a test of its own:
 *
 *     public static function contracts(): iterable
 *     {
 *         return \Holdsup\checkContracts('src');
 *     }
 *
 *     #[DataProvider('contracts')]
 *     public function testContract(bool $ok, string $message): void
 *     {
 *         self::assertTrue($ok, $message);
 *     }
 *
 * A test that passes is no proof. holdsup can only run PHP code on many inputs, which it calls TESTED. `$accept` says which
 * verdicts besides PROVEN pass: BOUNDED, TESTED or UNKNOWN.
 *
 * It needs holdsup's engine, on PATH or where the environment variable HOLDSUP_BIN says. The engine runs the code with the `php` on
 * PATH, which may be another version than the one that runs the tests.
 *
 * @param string|list<string> $paths
 * @param list<string> $accept
 * @return array<string, array{ok: bool, message: string}> by the id of the rule
 */
function checkContracts(string|array $paths = [], array $accept = ['TESTED']): array
{
    $command = [getenv('HOLDSUP_BIN') ?: 'holdsup', 'check', '--json', '--language', 'php'];
    foreach ($accept as $verdict) {
        array_push($command, '--accept', $verdict);
    }
    foreach ((array) $paths as $path) {
        $command[] = str_starts_with($path, '-') ? "./$path" : $path;
    }
    $said = tmpfile();
    $run = @proc_open($command, [['pipe', 'r'], ['pipe', 'w'], $said], $pipes);
    $out = '';
    $code = 127;
    if ($run) {
        fclose($pipes[0]);
        $out = stream_get_contents($pipes[1]);
        $code = proc_close($run);
    }
    rewind($said);
    $err = trim(stream_get_contents($said));
    // Where PHP can't tell that a program did not start, the child ends with 127, which the engine never does.
    if ($out === '' && $code === 127) {
        throw new \RuntimeException("holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.\n$command[0]: $err");
    }
    $report = json_decode($out, true);
    if (!is_array($report)) {
        throw new \RuntimeException("holdsup stopped without a result: $err");
    }
    if (($report['schema'] ?? null) !== 1) {
        throw new \RuntimeException("this version of holdsup prints results that this package can't read");
    }
    if ($report['errors']) {
        throw new \RuntimeException(implode("\n", array_map(fn($e) => "$e[file]:$e[line]: $e[message]", $report['errors'])));
    }
    if (!$report['results']) {
        throw new \RuntimeException('holdsup found no contracts');
    }
    $rules = [];
    foreach ($report['results'] as $r) {
        for ($id = $r['id']; isset($rules[$id]); $id .= "'"); // Two rules can have the same id.
        $rules[$id] = ['ok' => $r['ok'] === true, 'message' => $r['message']];
    }
    return $rules;
}
