#!/usr/bin/perl
use strict;
use warnings;

use Carp         qw(croak);
use File::Find   ();
use File::Spec   ();
use File::Temp   ();
use FindBin      ();
use Pod::Checker ();
use Test2::V0;

my $root = File::Spec->catdir( $FindBin::Bin, File::Spec->updir );
my $lib  = File::Spec->catdir( $root,         'lib' );
my $main = File::Spec->catfile( $lib, qw(Math RiceMath FluidParticles.pm) );

sub read_text {
    my ($path) = @_;
    open my $in, q{<}, $path or croak "Cannot read $path: $!";
    local $/ = undef;
    my $text = <$in>;
    close $in or croak "Cannot close $path: $!";
    return $text;
}

# Given every module under lib/, when Pod::Checker runs, then it finds 0 errors and 0 warnings.
my @module;
File::Find::find(
    {   no_chdir => 1,
        wanted   => sub { push @module, $File::Find::name if $File::Find::name =~ /[.]pm\z/xms },
    },
    $lib
);
ok( scalar @module, 'the lib folder has modules' );
for my $file ( sort @module ) {
    my $checker = Pod::Checker->new( -warnings => 2 );
    open my $null, q{>}, File::Spec->devnull or croak "Cannot open the null device: $!";
    $checker->parse_from_file( $file, $null );
    close $null or croak "Cannot close the null device: $!";
    is( $checker->num_errors,   0, "$file has 0 POD errors" );
    is( $checker->num_warnings, 0, "$file has 0 POD warnings" );
}

# Given the main module, when its sections are read, then the 13 sections are there in order.
my $text     = read_text($main);
my @head     = $text =~ /^=head1 \s+ (.+?) \s* $/xmsg;
my @required = (
    'NAME',                      'VERSION',  'SYNOPSIS',  'DESCRIPTION',
    'INSTALLATION',              'EXPORTS',  'FUNCTIONS', 'ERRORS',
    'NUMBER TYPES AND ACCURACY', 'SEE ALSO', 'SUPPORT',   'AUTHOR',
    'COPYRIGHT AND LICENSE',
);
is( \@head, \@required, 'the 13 head1 sections are present in order' );
like( $text, qr{https://justanyone[.]com}xms, 'the page names justanyone.com' );

# Given the exports, when the head2 entries are read, then each export has a non-empty entry.
require Math::RiceMath::FluidParticles;
my %body;
my ($funcs) = $text =~ /^=head1 \s+ FUNCTIONS \s* $ (.*?) ^=head1/xmsg;
for my $part ( split /^=head2 \s+/xms, $funcs // q{} ) {
    my ( $title, $rest ) = split /\n/xms, $part, 2;
    next if !defined $rest;
    $body{$_} = $rest for split /\s*,\s*/xms, $title;
}
ok( scalar @Math::RiceMath::FluidParticles::EXPORT_OK, 'the module has exports' );
for my $name (@Math::RiceMath::FluidParticles::EXPORT_OK) {
    ok( defined $body{$name} && $body{$name} =~ /\S{3}/xms, "$name has a head2 entry" );
}

# Given the SYNOPSIS, when it runs, then it exits 0 and prints output (not only the version).
my ($synopsis) = $text =~ /^=head1 \s+ SYNOPSIS \s* $ (.*?) ^=head1/xmsg;
my $code       = join "\n", grep {/^\s/xms} split /\n/xms, $synopsis // q{};
$code =~ s/^\x20{4}//xmsg;
ok( length $code, 'the SYNOPSIS has a code block' );
unlike( $code, qr/\$VERSION/xms, 'the SYNOPSIS does not print the version' );
my $native = $ENV{RICEMATH_FLUID_PARTICLES_LIB};
my $have   = eval { Math::RiceMath::FluidParticles::stokes_drag_coefficient(0.1); 1 };
SKIP: {
    skip 'no native library on this machine', 2 if !$have;
    my $dir  = File::Temp->newdir;
    my $path = File::Spec->catfile( $dir->dirname, 'synopsis.pl' );
    open my $out, q{>}, $path or croak "Cannot write $path: $!";
    print {$out} $code, "\n" or croak "Cannot write $path: $!";
    close $out or croak "Cannot close $path: $!";
    local $ENV{RICEMATH_FLUID_PARTICLES_LIB} = $native if defined $native;
    open my $run, q{-|}, $^X, "-I$lib", $path or croak "Cannot run the SYNOPSIS: $!";
    my $output = do { local $/ = undef; <$run> };
    close $run;
    is( $?, 0, 'the SYNOPSIS exits 0' );
    like( $output, qr/\S/xms, 'the SYNOPSIS prints output' );
}

# Given the Changes file, when it is read, then it names the current version.
my $changes = File::Spec->catfile( $root, 'Changes' );
ok( -f $changes, 'Changes exists' );
my $version = $Math::RiceMath::FluidParticles::VERSION;
$version =~ s/^v//xms;
like( read_text($changes), qr/\bv?\Q$version\E\b/xms, 'Changes mentions the version' );

done_testing;
