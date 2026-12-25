#!/usr/bin/perl
use strict;
use warnings;

use Carp       qw(croak);
use FindBin    ();
use File::Spec ();
use Test2::V0;
use Math::RiceMath::FluidParticles ();

# The reference values and tolerances are those of the Rust test tests/x34.rs.
my $data = File::Spec->catfile( $FindBin::Bin, File::Spec->updir, File::Spec->updir,
    qw(tests data x34.tsv) );
plan( skip_all => 'repository checkout required' ) if !-r $data;

my %name = (
    re_pl         => 'power_law_particle_reynolds_number',
    cd_amu        => 'power_law_drag_coefficient_amu',
    cd_kmy        => 'power_law_drag_coefficient_kmy',
    vt_amu        => 'power_law_terminal_velocity_amu',
    vt_kmy        => 'power_law_terminal_velocity_kmy',
    yield         => 'gravity_yield_number',
    eotvos        => 'eotvos_number',
    morton        => 'morton_number',
    mendelson     => 'mendelson_bubble_velocity',
    davies_taylor => 'davies_taylor_bubble_velocity',
    tom_clean     => 'bubble_drag_coefficient_tomiyama_clean',
    tom_dirty     => 'bubble_drag_coefficient_tomiyama_contaminated',
    ishii_zuber   => 'distorted_drag_coefficient_ishii_zuber',
    grace         => 'grace_terminal_velocity',
    jeschar       => 'random_bed_voidage_jeschar',
    dixon         => 'random_bed_voidage_dixon',
);

open my $in, q{<}, $data or croak "$data: $!";
chomp( my @lines = <$in> );
close $in or croak "$data: $!";

# Given each row of the reference file, when the function runs, then it agrees with it.
my %seen;
for my $line (@lines) {
    my ( $key, $args, $want ) = split /\t/xms, $line;
    next if !defined $want || !exists $name{$key};
    $seen{$key} = 1;
    for my $case ( [ q{}, 1e-13 ], [ '_f32', 3e-5 ] ) {
        my ( $suffix, $tolerance ) = @{$case};
        my $function = Math::RiceMath::FluidParticles->can( $name{$key} . $suffix );
        my $got      = $function->( split /,/xms, $args );
        my $scale    = abs($want) > 1e-12 ? abs($want) : 1e-12;
        ok( abs( $got - $want ) <= $tolerance * $scale, "$name{$key}$suffix($args)" );
    }
}
is( [ sort keys %seen ], [ sort keys %name ], 'every function has a reference row' );

# Given an input outside its range, when the function runs, then it throws an error object.
for my $case ( [ 'power_law_drag_coefficient_amu', 1.5, 0.5 ], [ 'random_bed_voidage_dixon', 0.6 ] )
{
    my ( $function, @args ) = @{$case};
    my $call  = Math::RiceMath::FluidParticles->can($function);
    my $error = dies { $call->(@args) };
    isa_ok( $error, ['Math::RiceMath::FluidParticles::Error::OutOfRange'],
        "$function error class" );
}

# Given the C header, when the two particle motion functions are looked up, then Perl binds them
# and their f32 twins.
my @motion = qw(basset_history_force particle_trajectory_step);
is( [ grep { !Math::RiceMath::FluidParticles->can($_) } map { ( $_, $_ . '_f32' ) } @motion ],
    [], 'basset_history_force and particle_trajectory_step are bound' );

# Given a wrong argument count or a drag that is not a code ref, when the function runs, then it dies.
ok( dies { Math::RiceMath::FluidParticles::basset_history_force( [1], 0.1 ) },
    'basset_history_force rejects a wrong argument count' );
ok( dies {
        Math::RiceMath::FluidParticles::particle_trajectory_step(
            [ 0, 0, 0, 0 ],
            1,   2, 3, 4, 5, [ 0, 0 ],
            0.1, 7
        )
    },
    'particle_trajectory_step rejects a drag that is not a code ref'
);
is( scalar( keys %name ), 16, 'Perl binds the 16 functions of the C ABI' );
done_testing;
