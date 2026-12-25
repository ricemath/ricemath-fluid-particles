#!/usr/bin/perl
use strict;
use warnings;

use Carp       qw(croak);
use FindBin    ();
use File::Spec ();
use Test2::V0;
use Math::RiceMath::FluidParticles ();

plan( skip_all => 'repository checkout required' ) if !-e "$FindBin::Bin/../../.git";

my $root   = File::Spec->rel2abs("$FindBin::Bin/../..");
my $header = "$root/capi/include/ricemath_fluidparticles.h";
open my $in, q{<}, $header or croak "Cannot read $header: $!";
my %c_name;
while ( my $line = <$in> ) {
    next if $line !~ /^int32_t \s+ rm_fluidparticles_ \w+? \(/xms;
    my ($name) = $line =~ /rm_fluidparticles_(\w+?)\(/xms;
    next if $name =~ /_f32\z/xms || $name =~ /_propagate\z/xms;
    $c_name{$name} = 1;
}
close $in or croak "Cannot close $header: $!";

# Functions of the C header that Perl does not bind by name, each with its reason.
my %except
    = ( error_kind => 'it reads the code of an error, so Error.pm gives it as the kind method', );

# Given the C header, when each plain function is looked up, then Perl has it and its f32 twin.
ok( scalar keys %c_name > 60, 'the header has more than 60 functions' );
my @missing = grep {
    !$except{$_}
        && !( Math::RiceMath::FluidParticles->can($_)
        && Math::RiceMath::FluidParticles->can( $_ . '_f32' ) )
} sort keys %c_name;
is( \@missing, [], 'every C function is in the Perl module (names listed when not)' );
done_testing;
