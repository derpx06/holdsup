# Runs the real functions for holdsup. One JSON object per line each way; see protocol/PROTOCOL.md.

use strict;
use warnings;
use B ();
use Cwd ();
use File::Basename 'dirname';
use File::Spec;
use IO::Handle;
use JSON::PP ();
use Scalar::Util 'reftype';
use overload ();
use lib dirname(__FILE__) . '/lib';
use Holdsup ();

my $strings = JSON::PP->new->allow_nonref->ascii;
no if $] >= 5.036, warnings => 'experimental::builtin';
# Before Perl 5.36, true and false can't be told from 1 and an empty string.
my $is_bool = builtin->can('is_bool') // sub { 0 };

# Any Perl value as JSON. JSON::PP would write numbers with 15 digits.
sub encode {
    my ($v) = @_;
    return 'null' unless defined $v;
    if (ref $v) {
        my $kind = overload::Method($v, '""') ? '' : reftype $v;
        return '[' . join(',', map { encode($_) } @$v) . ']' if $kind eq 'ARRAY';
        return '{' . join(',', map { $strings->encode("$_") . ':' . encode($v->{$_}) } sort keys %$v) . '}' if $kind eq 'HASH';
        return $strings->encode("$v");
    }
    return $v ? 'true' : 'false' if $is_bool->($v);
    my $flags = B::svref_2object(\$v)->FLAGS;
    if ($flags & B::SVf_NOK && !($flags & B::SVf_POK)) {
        return '"NaN"' if $v != $v;
        return $v > 0 ? '"Infinity"' : '"-Infinity"' if $v - $v != 0;
        return '"-0"' if $v == 0 && sprintf('%g', $v) =~ /^-/;
        for my $digits (15 .. 17) {
            my $s = sprintf "%.${digits}g", $v;
            return $s if $s == $v;
        }
    }
    if ($flags & B::SVf_IOK && !($flags & B::SVf_POK)) {
        # Written out, because `2**53` is a double, and then Perl compares doubles.
        return $v >= -9007199254740992 && $v <= 9007199254740992 ? "$v" : "\"$v\"";
    }
    return $strings->encode("$v");
}

# The source of a rule, to show to people.
sub text {
    my ($c, $name) = @_;
    open my $file, '<', $c->{source} or return $name;
    my @lines = <$file>;
    # For a call over several lines, Perl can give any of them.
    $c->{line}-- while $c->{line} > 1 && $lines[$c->{line} - 1] !~ /\bcontract\b/;
    my $code = join '', @lines[$c->{line} - 1 .. $#lines];
    return $name unless $code =~ /\Q$name\E['"]?\s*=>\s*sub\s*(?:\([^)]*\)\s*)?(\{(?:[^{}]|(?1))*\})/;
    return substr($1, 1, -1) =~ s/^\s*my\s*\([^)]*\)\s*=\s*\@_;//r =~ s/\s+/ /gr =~ s/^ | $//gr;
}

sub describe {
    my @out;
    for my $c (@Holdsup::contracts) {
        my %rules = map { my $k = $_; $k => [map { { name => "$_->[0]", text => text($c, $_->[0]) } } @{ $c->{$k} }] } qw(requires ensures);
        push @out, {
            %rules, (map { $_ => $c->{$_} } qw(id label file line)),
            inputs   => [map { [$_->[0], $_->[1]{vir}] } @{ $c->{inputs} }],
            may_fail => $c->{may_fail} ? text($c, 'may_fail') : undef,
        };
    }
    return encode({ protocol => 1, language => 'perl', contracts => \@out });
}

sub call {
    my ($c, $json) = @_;
    # Fresh values each time, so that code which changes its inputs can't affect the rules.
    my $fresh = sub { map { $_->[0] => scalar $_->[1]{decode}->($json->{ $_->[0] }) } @{ $c->{inputs} } };
    my $holds = sub {
        my ($rule, @result) = @_;
        my $v = eval { $rule->(@result, $fresh->()) };
        return defined $v && !ref $v && $v eq '1';
    };
    # First of all, and not where a failure counts as one of the code: an input that can't be made is an error.
    my %given = $fresh->();
    my @args  = @given{ map { $_->[0] } @{ $c->{inputs} } };
    for my $r (@{ $c->{requires} }) {
        return '{"allowed":false}' unless $holds->($r->[1]);
    }
    my $result;
    if (!eval { $result = $c->{code}->(@args); 1 }) {
        my $threw = $strings->encode("$@" =~ s/(?:, <\$input> line \d+)?\.?\s*\z//r);
        my $may   = $c->{may_fail} && $holds->($c->{may_fail}) ? 'true' : 'false';
        return qq({"allowed":true,"threw":$threw,"may_fail":$may});
    }
    my $returned = encode($result);
    my @rules;
    for (@{ $c->{ensures} }) {
        push @rules, $strings->encode("$_->[0]") . ':' . ($holds->($_->[1], $result) ? 'true' : 'false');
        die "a rule changes the result, which the other rules would then see. Copy it inside that rule\n" if encode($result) ne $returned;
    }
    my $rules = join ',', @rules;
    return qq({"allowed":true,"returned":$returned,"rules":{$rules}});
}

# Standard output belongs to the protocol, so whatever else prints goes to standard error.
open my $input,  '<&', \*STDIN  or die $!;
open my $output, '>&', \*STDOUT or die $!;
open STDIN,  '<',  File::Spec->devnull or die $!;
open STDOUT, '>&', \*STDERR            or die $!;
$output->autoflush;

my ($broken, %by_id);
my @files = splice @ARGV;
for my $file (@files) {
    # A proof can load the modules beside it, and those in `lib`.
    local @INC = (dirname($file), Cwd::getcwd() . '/lib', @INC);
    do $file;
    $broken //= "$@" if $@;
    # Perl loads a module once. If this folder has another one with the same name, the proof would be about the wrong code.
    for my $m (keys %INC) {
        my ($own, $used) = map { Cwd::realpath($_) } dirname($file) . "/$m", $INC{$m} // next;
        $broken //= "$file: `$m` is already loaded from $used. Check these folders one at a time\n" if defined $own && defined $used && -f $own && $own ne $used;
    }
}
$by_id{ $_->{id} } = $_ for @Holdsup::contracts;

while (defined(my $line = <$input>)) {
    my $reply = eval {
        die $broken if defined $broken;
        my $request = JSON::PP::decode_json($line);
        return describe() if $request->{op} eq 'describe';
        return call($by_id{ $request->{contract} }, $request->{inputs}) if $request->{op} eq 'call';
        die "unknown request $request->{op}\n";
    };
    print {$output} $reply // ('{"error":' . $strings->encode("$@") . '}'), "\n";
}
