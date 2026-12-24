<?php

declare(strict_types=1);

namespace Holdsup;

/**
 * Checks the proof files in these files and folders, or in the whole project. It throws, and says what is wrong with every rule that
 * doesn't pass. So a test of PHPUnit only has to call it:
 *
 *     public function testContracts(): void
 *     {
 *         self::assertNotEmpty(\Holdsup\checkContracts('src'));
 *     }
 *
 * It returns the rules, so it can also be a data provider, which shows each rule as a test of its own:
 *
 *     #[DataProvider('contracts')]
 *     public function testContract(bool $ok, string $message): void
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
    $set = getenv('HOLDSUP_BIN') ?: '';
    $bin = PHP_OS_FAMILY === 'Windows' ? windowsEngine($set, getenv('PATH') ?: '') : ($set ?: 'holdsup');
    $command = [$bin, 'check', '--json', '--language', 'php'];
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
    if ($left = $report['left_out'] ?? 0) {
        throw new \RuntimeException("holdsup left out $left proof files, so this would pass without them");
    }
    if (!$report['results']) {
        throw new \RuntimeException('holdsup found no contracts');
    }
    // What holdsup says about files that it didn't check.
    if ($err !== '') {
        file_put_contents('php://stderr', "$err\n");
    }
    // Here and not when somebody looks at the result, because nobody has to.
    $wrong = array_filter($report['results'], fn($r) => $r['ok'] !== true);
    if ($wrong) {
        throw new \RuntimeException(implode("\n", array_map(fn($r) => "$r[id]: $r[message]", $wrong)));
    }
    $rules = [];
    foreach ($report['results'] as $r) {
        for ($id = $r['id']; isset($rules[$id]); $id .= "'"); // Two rules can have the same id.
        $rules[$id] = ['ok' => true, 'message' => $r['message']];
    }
    return $rules;
}

/**
 * The full path of the engine on Windows. A script would be run by cmd.exe, which also runs what comes after an `&` in a path.
 *
 * @internal
 */
function windowsEngine(string $set, string $path): string
{
    if (preg_match('/\.(cmd|bat)[. ]*\z/i', $set)) {
        throw new \RuntimeException('HOLDSUP_BIN has to be holdsup.exe itself, not a script');
    }
    $name = $set === '' ? 'holdsup' : $set;
    $folders = preg_grep('~^([a-z]:)?[/\\\\]~i', explode(';', $path));
    foreach (strpbrk($name, '/\\:') ? [''] : array_map(fn($f) => "$f/", $folders) as $folder) {
        foreach (["$folder$name", "$folder$name.exe"] as $file) {
            if (preg_match('/\.exe\z/i', $file) && is_file($file)) {
                return realpath($file);
            }
        }
    }
    throw new \RuntimeException("holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.");
}
