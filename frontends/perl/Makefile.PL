use ExtUtils::MakeMaker;

WriteMakefile(
    NAME             => 'Holdsup',
    VERSION_FROM     => 'lib/Holdsup.pm',
    ABSTRACT         => 'Say what your code must do, and see the input that breaks it',
    LICENSE          => 'apache_2_0',
    MIN_PERL_VERSION => '5.22.0',
    PREREQ_PM        => { 'JSON::PP' => 0, 'Test::More' => 0 },
);
