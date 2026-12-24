package Holdsup::Test;

# Runs contracts as tests, in a file such as `t/contracts.t`. Each rule is a test of its own:
#
#   use Test::More;
#   use Holdsup::Test;
#   check_contracts('lib');
#   done_testing;

use strict;
use warnings;
use Exporter 'import';
use File::Spec ();
use File::Temp ();
use IPC::Open3 'open3';
use JSON::PP ();
use Test::Builder ();

our $VERSION = '0.1.0';
our @EXPORT  = qw(check_contracts);

# check_contracts(@paths, { accept => ['TESTED'] })
#
# Checks the proof files in these files and folders, or in the whole project.
#
# A test that passes is no proof. holdsup can only run Perl code on many inputs, which it calls TESTED. `accept` says which verdicts
# besides PROVEN pass: BOUNDED, TESTED or UNKNOWN.
#
# It needs holdsup's engine, on PATH or where the environment variable HOLDSUP_BIN says.
#
# `prove --state=failed` leaves out test files that passed before, also when the code has changed since. Nothing here can prevent
# that, so don't use it for the last word on a change. Plain `prove` and `make test` always check again.
sub check_contracts {
    my $options = ref $_[-1] ? pop : {};
    my $test    = Test::Builder->new;
    local $Test::Builder::Level = $Test::Builder::Level + 1;
    my $rules = eval { _run($options->{accept} // ['TESTED'], @_) };
    if (!$rules) {
        $test->ok(0, 'holdsup');
        $test->diag($@);
        return 0;
    }
    my $all = 1;
    for my $r (@$rules) {
        if ($test->ok($r->{ok}, $r->{id})) { $test->note($r->{message}) }
        else                               { $test->diag($r->{message}); $all = 0 }
    }
    return $all;
}

sub _run {
    my ($accept, @paths) = @_;
    my @command = ($ENV{HOLDSUP_BIN} || 'holdsup', qw(check --json --language perl), map { ('--accept', $_) } @$accept);
    push @command, map { /^-/ ? "./$_" : $_ } @paths;
    if ($^O eq 'MSWin32') {
        # What Perl can't start there, it gives to the shell, and that would run what comes after an `&` in a path.
        my @in = $command[0] =~ m{[/\\]} ? '' : map { "$_/" } grep { File::Spec->file_name_is_absolute($_) } File::Spec->path;
        ($command[0]) = grep { /\.exe\z/i && -f } map { ("$_$command[0]", "$_$command[0].exe") } @in;
        die "holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.\n" if !$command[0];
    }
    my $err = File::Temp->new;
    my ($in, $out);
    local $ENV{HOLDSUP_PERL} = $^X;
    my $pid = eval { open3($in, $out, '>&' . fileno $err, @command) };
    die "holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.\n$@" if !$pid;
    close $in;
    local ($/, $?);
    my $json = readline $out;
    waitpid $pid, 0;
    seek $err, 0, 0;
    # Text stays as bytes, so that it is printed as it came.
    my $report = eval { JSON::PP->new->decode($json) };
    die 'holdsup stopped without a result: ' . readline($err) . "\n" if ref $report ne 'HASH';
    die "this version of holdsup prints results that this package can't read\n" if ($report->{schema} // '') ne '1';
    die map { "$_->{file}:$_->{line}: $_->{message}\n" } @{ $report->{errors} } if @{ $report->{errors} };
    die "holdsup found no contracts\n" if !@{ $report->{results} };
    return $report->{results};
}

1;
