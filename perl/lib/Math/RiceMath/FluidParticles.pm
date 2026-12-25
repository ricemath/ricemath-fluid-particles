package Math::RiceMath::FluidParticles;

use strict;
use warnings;

use Carp qw(croak);
use Exporter 'import';
use Math::RiceMath::FluidParticles::Error ();
use Math::RiceMath::FluidParticles::FFI   ();

our $VERSION   = 'v0.1.2';
our @EXPORT_OK = ();

# One line for each public function: name, then the argument names. The C name is
# rm_fluidparticles_<name>, and <name>_f32 is the single precision twin.
my @TABLE = (
    [ 'stokes_drag_coefficient',                 're' ],
    [ 'oseen_drag_coefficient',                  're' ],
    [ 'schiller_naumann_drag_coefficient',       're' ],
    [ 'clift_gauvin_drag_coefficient',           're' ],
    [ 'haider_levenspiel_drag_coefficient',      're' ],
    [ 'morrison_drag_coefficient',               're' ],
    [ 'cheng_drag_coefficient',                  're' ],
    [ 'khan_richardson_drag_coefficient',        're' ],
    [ 'swamee_ojha_drag_coefficient',            're' ],
    [ 'rouse_drag_coefficient',                  're' ],
    [ 'ergun_minimum_fluidization_reynolds',     'ar', 'voidage', 'sphericity' ],
    [ 'wen_yu_minimum_fluidization_reynolds',    'ar' ],
    [ 'chitester_minimum_fluidization_reynolds', 'ar' ],
    [ 'grace_minimum_fluidization_reynolds',     'ar' ],
    [ 'richardson_zaki_exponent',                're', 'wall_ratio' ],
    [ 'garside_al_dibouni_exponent',             're' ],
    [ 'rowe_exponent',                           're' ],
    [ 'hindered_settling_velocity',              'v_terminal', 'voidage',    'n' ],
    [ 'expanded_bed_voidage',                    'velocity',   'v_terminal', 'n' ],
    [ 'francis_wall_factor',                     'wall_ratio' ],
    [ 'haberman_sayre_wall_factor',              'wall_ratio' ],
    [ 'munroe_wall_factor',                      'wall_ratio' ],
    [ 'di_felice_wall_factor',                   're',       'wall_ratio' ],
    [ 'particle_reynolds_number',                'velocity', 'diameter', 'rho_fluid', 'mu' ],
    [ 'packed_bed_reynolds_number', 'velocity', 'diameter',     'rho_fluid',    'mu', 'voidage' ],
    [ 'archimedes_number',          'diameter', 'rho_particle', 'rho_fluid',    'mu', 'g' ],
    [ 'dimensionless_diameter',     'diameter', 'rho_particle', 'rho_fluid',    'mu', 'g' ],
    [ 'dimensionless_velocity',     'velocity', 'rho_particle', 'rho_fluid',    'mu', 'g' ],
    [ 'stokes_number',              'velocity', 'diameter',     'rho_particle', 'mu', 'length' ],
    [ 'ferguson_church_dimensionless_velocity', 'd_star', 'c1', 'c2' ],
    [ 'ergun_pressure_gradient',         'diameter', 'voidage', 'velocity', 'rho_fluid', 'mu' ],
    [ 'kta_pressure_gradient',           'diameter', 'voidage', 'velocity', 'rho_fluid', 'mu' ],
    [ 'kozeny_carman_pressure_gradient', 'diameter', 'voidage', 'velocity', 'rho_fluid', 'mu' ],
    [ 'ergun_superficial_velocity',      'diameter', 'voidage', 'gradient', 'rho_fluid', 'mu' ],
    [ 'stokes_terminal_velocity',        'diameter', 'rho_particle', 'rho_fluid', 'mu',  'g' ],
    [ 'hadamard_rybczynski_factor',      'viscosity_ratio' ],
    [ 'hadamard_rybczynski_drag_coefficient', 're', 'viscosity_ratio' ],
    [   'hadamard_rybczynski_terminal_velocity',
        'diameter', 'rho_particle', 'rho_fluid', 'mu', 'mu_particle', 'g'
    ],
    [ 'haider_levenspiel_shape_drag_coefficient', 're', 'sphericity' ],
    [ 'ganser_drag_coefficient',                  're', 'sphericity' ],
    [ 'holzer_sommerfeld_drag_coefficient', 're',       'sphericity',     'crosswise_sphericity' ],
    [ 'tran_cong_drag_coefficient',         're',       'diameter_ratio', 'circularity' ],
    [ 'stokes_relaxation_time',             'diameter', 'rho_particle',   'mu' ],
    [ 'stokes_transient_velocity',          'time',     'tau',            'v0', 'v_terminal' ],
    [ 'stokes_transient_distance',          'time',     'tau',            'v0', 'v_terminal' ],
    [   'power_law_particle_reynolds_number', 'velocity',
        'diameter',                           'rho_fluid',
        'consistency',                        'flow_index'
    ],
    [ 'power_law_drag_coefficient_amu', 're', 'flow_index' ],
    [ 'power_law_drag_coefficient_kmy', 're', 'flow_index' ],
    [   'power_law_terminal_velocity_amu', 'diameter',
        'rho_particle',                    'rho_fluid',
        'consistency',                     'flow_index',
        'g'
    ],
    [   'power_law_terminal_velocity_kmy', 'diameter',
        'rho_particle',                    'rho_fluid',
        'consistency',                     'flow_index',
        'g'
    ],
    [ 'gravity_yield_number', 'yield_stress', 'diameter',     'rho_particle', 'rho_fluid',    'g' ],
    [ 'eotvos_number',        'diameter',     'rho_particle', 'rho_fluid', 'surface_tension', 'g' ],
    [ 'morton_number',        'rho_particle', 'rho_fluid',    'mu',        'surface_tension', 'g' ],
    [ 'mendelson_bubble_velocity', 'diameter', 'rho_fluid',   'surface_tension', 'g' ],
    [ 'davies_taylor_bubble_velocity',                 'curvature_radius', 'g' ],
    [ 'bubble_drag_coefficient_tomiyama_clean',        're',               'eotvos' ],
    [ 'bubble_drag_coefficient_tomiyama_contaminated', 're',               'eotvos' ],
    [ 'distorted_drag_coefficient_ishii_zuber',        'eotvos' ],
    [   'grace_terminal_velocity', 'diameter',
        'rho_particle',            'rho_fluid',
        'mu',                      'surface_tension',
        'g'
    ],
    [ 'random_bed_voidage_jeschar',        'diameter_ratio' ],
    [ 'random_bed_voidage_dixon',          'diameter_ratio' ],
    [ 'almedeij_drag_coefficient',         're' ],
    [ 'ceylan_drag_coefficient',           're' ],
    [ 'engelund_hansen_drag_coefficient',  're' ],
    [ 'graf_drag_coefficient',             're' ],
    [ 'mikhailov_freire_drag_coefficient', 're' ],
    [ 'wen_yu_voidage_inertial',           'sphericity' ],
    [ 'wen_yu_voidage_viscous',            'sphericity' ],
    [ 'fluidized_bed_pressure_drop',       'height',  'voidage', 'rho_particle', 'rho_fluid', 'g' ],
    [ 'bed_height_at_voidage',             'height0', 'voidage0', 'voidage' ],
    [ 'richardson_minimum_fluidization_reynolds',   'ar' ],
    [ 'saxena_vogel_minimum_fluidization_reynolds', 'ar' ],
    [ 'babu_minimum_fluidization_reynolds',         'ar' ],
    [ 'thonglimp_minimum_fluidization_reynolds',    'ar' ],
);

# Functions that take a drag law first: the law is a name, a code, or [ name, sphericity ].
my @LAW_NAME = qw(stokes oseen schiller_naumann clift_gauvin haider_levenspiel morrison cheng
    khan_richardson swamee_ojha rouse haider_levenspiel_shape ganser);
my %LAW_CODE = map { $LAW_NAME[$_] => $_ } 0 .. $#LAW_NAME;
my @LAW      = (
    [ 'drag_coefficient',  're' ],
    [ 'settling_velocity', 'diameter', 'rho_particle', 'rho_fluid', 'mu', 'g' ],
);

# Functions that take a Perl code ref last, as the drag coefficient of the Reynolds number.
my @CALLBACK = (
    [ 'terminal_reynolds_number', 'ar', 're_max' ],
    [ 'terminal_velocity', 'diameter', 'rho_particle', 'rho_fluid', 'mu', 'g', 're_max' ],
);

sub law_args {
    my ($law) = @_;
    my ( $name, $sphericity ) = ref $law eq 'ARRAY' ? @{$law} : ($law);
    croak 'the law is missing' if !defined $name;
    my $code = $name =~ /^\d+$/xms ? $name : $LAW_CODE{$name};
    croak "unknown drag law $name" if !defined $code || $code > $#LAW_NAME;
    return ( $code, $sphericity // 'NaN' + 0 );
}

sub define {
    my ( $name, $sub ) = @_;
    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- the public subs are made from tables
    no strict 'refs';
    *{$name} = $sub;
    push @EXPORT_OK, $name;
    return;
}

for my $row (@LAW) {
    my ( $name, @arg ) = @{$row};
    for my $suffix ( q{}, '_f32' ) {
        my ( $type, $cname ) = ( $suffix ? 'float' : 'double', "rm_fluidparticles_$name$suffix" );
        define(
            $name . $suffix,
            sub {
                my ( $law, @rest ) = @_;
                croak "$name$suffix needs the law and " . scalar(@arg) . " arguments (@arg)"
                    if @rest != @arg;
                my ( $code, $sphericity ) = law_args($law);
                return Math::RiceMath::FluidParticles::FFI::call_with(
                    $cname, $type,
                    [ 'sint32', $type ],
                    [ $code,    $sphericity ], @rest
                );
            }
        );
    }
}

for my $row (@CALLBACK) {
    my ( $name, @arg ) = @{$row};
    for my $suffix ( q{}, '_f32' ) {
        my ( $type, $cname ) = ( $suffix ? 'float' : 'double', "rm_fluidparticles_$name$suffix" );
        define(
            $name . $suffix,
            sub {
                my $drag = pop;
                croak "$name$suffix needs (@arg, drag) and drag a code ref"
                    if @_ != @arg || ref $drag ne 'CODE';
                return Math::RiceMath::FluidParticles::FFI::call_drag( $cname, $type, $drag, @_ );
            }
        );
    }
}

# basset_history_force(\@relative_velocity, dt, diameter, rho_fluid, mu)
for my $suffix ( q{}, '_f32' ) {
    my ( $type, $cname )
        = ( $suffix ? 'float' : 'double', "rm_fluidparticles_basset_history_force$suffix" );
    define(
        "basset_history_force$suffix",
        sub {
            croak
                "basset_history_force$suffix needs (relative_velocity, dt, diameter, rho_fluid, mu)"
                if @_ != 5;
            my ( $samples, @rest ) = @_;
            return Math::RiceMath::FluidParticles::FFI::call_basset( $cname, $type, $samples,
                @rest );
        }
    );
}

# particle_trajectory_step(\@state, diameter, rho_particle, rho_fluid, mu, g, \@fluid_velocity, dt, drag)
for my $suffix ( q{}, '_f32' ) {
    my ( $type, $cname )
        = ( $suffix ? 'float' : 'double', "rm_fluidparticles_particle_trajectory_step$suffix" );
    define(
        "particle_trajectory_step$suffix",
        sub {
            my $drag = pop;
            croak
                "particle_trajectory_step$suffix needs (state, diameter, rho_particle, rho_fluid, mu, g, fluid_velocity, dt, drag)"
                if @_ != 8 || ref $drag ne 'CODE';
            my ( $state, @scalar ) = @_;
            my ( $fluid, $dt ) = splice @scalar, 5, 2;
            return Math::RiceMath::FluidParticles::FFI::call_step( $cname, $type, $drag, $state,
                \@scalar, $fluid, $dt );
        }
    );
}

for my $row (@TABLE) {
    my ( $name, @arg ) = @{$row};
    for my $suffix ( q{}, '_f32' ) {
        my $type  = $suffix ? 'float' : 'double';
        my $cname = "rm_fluidparticles_$name$suffix";
        my $count = scalar @arg;
        my $sub   = sub {
            croak "$name$suffix needs $count arguments (@arg)" if @_ != $count;
            for (@_) {
                return Math::RiceMath::FluidParticles::FFI::call_uncertain( $cname, $type, \@arg,
                    @_ )
                    if ref;
            }
            return Math::RiceMath::FluidParticles::FFI::call( $cname, $type, @_ );
        };
        ## no critic (TestingAndDebugging::ProhibitNoStrict) -- the public subs are made from the table
        no strict 'refs';
        *{ $name . $suffix } = $sub;
        push @EXPORT_OK, $name . $suffix;
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::FluidParticles - Calculate drag, settling, fluidization and packed bed flow of small particles in a fluid

=head1 VERSION

This document describes version v0.1.1.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::FluidParticles qw(
        particle_reynolds_number stokes_drag_coefficient settling_velocity
    );

    printf "Particle Reynolds number: %.6f\n", particle_reynolds_number( 0.01, 0.0001, 1000, 0.001 );
    printf "Stokes drag coefficient: %.6f\n",  stokes_drag_coefficient(0.25);
    printf "Settling velocity (m/s): %.6f\n",
        settling_velocity( 'schiller_naumann', 0.0001, 2650, 1000, 0.001, 9.80665 );

=head1 DESCRIPTION

This library calculates how small particles move through a fluid. A fluid is a gas or a liquid.
For example, you can ask how fast a grain of sand sinks in a river. You can also ask how much
pressure you lose when water flows through a tube that is full of gravel.

The module has 49 functions. Each function has a double precision form and a single precision
form. The single precision form has the suffix C<_f32>.

The module has no formulas of its own. It calls the verified Rust core through the
C<ricemath-fluid-particles-capi> C shared library. It uses L<FFI::Platypus> for the calls.
Prebuilt binaries of the library are at
L<https://github.com/ricemath/ricemath-fluid-particles/releases>. You can also set the
environment variable C<RICEMATH_FLUID_PARTICLES_LIB> to the full path of the library.

=head1 INSTALLATION

Install the prebuilt C<ricemath-fluid-particles-capi> shared library from
L<https://github.com/ricemath/ricemath-fluid-particles/releases>. Set
C<RICEMATH_FLUID_PARTICLES_LIB> to its full path when it is not in the default location.

Then install the module:

    cpanm Math::RiceMath::FluidParticles

The module needs Perl 5.20 or later and L<FFI::Platypus> 2.00 or later.

=head1 EXPORTS

The module exports nothing by default. Import the functions that you need. All public
functions are in C<@EXPORT_OK>:

    use Math::RiceMath::FluidParticles qw(stokes_drag_coefficient);

You can also call a function with its full package name, for example
C<Math::RiceMath::FluidParticles::stokes_drag_coefficient(0.1)>.

The C<law> argument of C<drag_coefficient> and C<settling_velocity> is a name, an integer code
from 0 to 11, or an array reference C<[name, sphericity]>. The codes in order are C<stokes>,
C<oseen>, C<schiller_naumann>, C<clift_gauvin>, C<haider_levenspiel>, C<morrison>, C<cheng>,
C<khan_richardson>, C<swamee_ojha>, C<rouse>, C<haider_levenspiel_shape> and C<ganser>.

The C<drag> argument of C<terminal_reynolds_number> and C<terminal_velocity> is a Perl code
reference. It takes the Reynolds number and returns the drag coefficient.

=head1 FUNCTIONS

Every function below has a double precision form and a single precision form with the suffix C<_f32>. Use SI units in all inputs. Inputs must be finite and inside the range of the method. The functions never extrapolate.

=head2 particle_reynolds_number, particle_reynolds_number_f32

Tells you if the flow around a moving particle is smooth or turbulent. You need it before you pick a drag law.

Call form: C<particle_reynolds_number(velocity, diameter, rho_fluid, mu)>. The single precision call is C<particle_reynolds_number_f32(...)>. Both return one Perl number.

Inputs:

Input C<velocity>: speed of the particle against the fluid (number, unit: m/s). Limits: It must be finite.

Input C<diameter>: particle diameter (number, unit: m). Limits: It must be more than 0.

Input C<rho_fluid>: fluid density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<mu>: fluid viscosity (number, unit: Pa s). Limits: It must be more than 0.

Returns: a Perl number. The Reynolds number C<Re> (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not finite, or a positive input is 0 or less. Correct the input value.

Error C<NoValue>: The result is too large for the number type. Use smaller, or less extreme, input values.

Example:

    use Math::RiceMath::FluidParticles qw(particle_reynolds_number particle_reynolds_number_f32);
    printf "%.6g\n", particle_reynolds_number(0.01, 0.0001, 1000, 0.001);
    printf "%.6g\n", particle_reynolds_number_f32(0.01, 0.0001, 1000, 0.001);

=head2 packed_bed_reynolds_number, packed_bed_reynolds_number_f32

Tells you if the flow between the grains of a packed bed is smooth or turbulent. Use it for a bed of particles, not for one particle.

Call form: C<packed_bed_reynolds_number(velocity, diameter, rho_fluid, mu, voidage)>. The single precision call is C<packed_bed_reynolds_number_f32(...)>. Both return one Perl number.

Inputs:

Input C<velocity>: speed of the fluid if the bed were empty (number, unit: m/s). Limits: It must be finite.

Input C<diameter>: grain diameter (number, unit: m). Limits: It must be more than 0.

Input C<rho_fluid>: fluid density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<mu>: fluid viscosity (number, unit: Pa s). Limits: It must be more than 0.

Input C<voidage>: the part of the bed volume that is empty (number, unit: no unit). Limits: It must be more than 0 and less than 1.

Returns: a Perl number. The bed Reynolds number C<Re'> (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not finite, or a positive input is 0 or less. Correct the input value.

Error C<InvalidInput>: C<voidage> is 0 or less, or 1 or more. Correct the input value.

Error C<NoValue>: The result is too large for the number type. Use smaller, or less extreme, input values.

Example:

    use Math::RiceMath::FluidParticles qw(packed_bed_reynolds_number packed_bed_reynolds_number_f32);
    printf "%.6g\n", packed_bed_reynolds_number(0.01, 0.0001, 1000, 0.001, 0.4);
    printf "%.6g\n", packed_bed_reynolds_number_f32(0.01, 0.0001, 1000, 0.001, 0.4);

=head2 archimedes_number, archimedes_number_f32

Tells you how strongly gravity drives a particle through a fluid, compared with the drag of the fluid. You need it to find the terminal speed.

Call form: C<archimedes_number(diameter, rho_particle, rho_fluid, mu, g)>. The single precision call is C<archimedes_number_f32(...)>. Both return one Perl number.

Inputs:

Input C<diameter>: particle diameter (number, unit: m). Limits: It must be more than 0.

Input C<rho_particle>: particle density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<rho_fluid>: fluid density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<mu>: fluid viscosity (number, unit: Pa s). Limits: It must be more than 0.

Input C<g>: gravity (number, unit: m/s^2). Limits: It must be more than 0.

Returns: a Perl number. The Archimedes number C<Ar> (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not finite, or is 0 or less. Correct the input value.

Error C<NoValue>: The result is too large for the number type. Use smaller, or less extreme, input values.

Example:

    use Math::RiceMath::FluidParticles qw(archimedes_number archimedes_number_f32);
    printf "%.6g\n", archimedes_number(0.0001, 2650, 1000, 0.001, 9.80665);
    printf "%.6g\n", archimedes_number_f32(0.0001, 2650, 1000, 0.001, 9.80665);

=head2 dimensionless_diameter, dimensionless_diameter_f32

Gives a diameter without a unit, built from the fluid and the particle. Use it to read settling charts that use this diameter.

Call form: C<dimensionless_diameter(diameter, rho_particle, rho_fluid, mu, g)>. The single precision call is C<dimensionless_diameter_f32(...)>. Both return one Perl number.

Inputs:

Input C<diameter>: particle diameter (number, unit: m). Limits: It must be more than 0.

Input C<rho_particle>: particle density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<rho_fluid>: fluid density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<mu>: fluid viscosity (number, unit: Pa s). Limits: It must be more than 0.

Input C<g>: gravity (number, unit: m/s^2). Limits: It must be more than 0.

Returns: a Perl number. The dimensionless diameter C<d*> (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not finite, or a positive input is 0 or less. Correct the input value.

Error C<NoValue>: The result is too large for the number type. Use smaller, or less extreme, input values.

Example:

    use Math::RiceMath::FluidParticles qw(dimensionless_diameter dimensionless_diameter_f32);
    printf "%.6g\n", dimensionless_diameter(0.0001, 2650, 1000, 0.001, 9.80665);
    printf "%.6g\n", dimensionless_diameter_f32(0.0001, 2650, 1000, 0.001, 9.80665);

=head2 dimensionless_velocity, dimensionless_velocity_f32

Gives a speed without a unit, built from the fluid and the particle. Use it to read settling charts that use this speed.

Call form: C<dimensionless_velocity(velocity, rho_particle, rho_fluid, mu, g)>. The single precision call is C<dimensionless_velocity_f32(...)>. Both return one Perl number.

Inputs:

Input C<velocity>: particle speed (number, unit: m/s). Limits: It must be finite.

Input C<rho_particle>: particle density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<rho_fluid>: fluid density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<mu>: fluid viscosity (number, unit: Pa s). Limits: It must be more than 0.

Input C<g>: gravity (number, unit: m/s^2). Limits: It must be more than 0.

Returns: a Perl number. The dimensionless velocity C<w*> (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not finite, or a positive input is 0 or less. Correct the input value.

Error C<NoValue>: The two densities are equal, or the result is too large for the number type. Use smaller, or less extreme, input values.

Example:

    use Math::RiceMath::FluidParticles qw(dimensionless_velocity dimensionless_velocity_f32);
    printf "%.6g\n", dimensionless_velocity(0.01, 2650, 1000, 0.001, 9.80665);
    printf "%.6g\n", dimensionless_velocity_f32(0.01, 2650, 1000, 0.001, 9.80665);

=head2 stokes_number, stokes_number_f32

Tells you if a particle follows the fluid or goes straight on when the fluid turns. A small number means that the particle follows the fluid.

Call form: C<stokes_number(velocity, diameter, rho_particle, mu, length)>. The single precision call is C<stokes_number_f32(...)>. Both return one Perl number.

Inputs:

Input C<velocity>: particle speed (number, unit: m/s). Limits: It must be finite.

Input C<diameter>: particle diameter (number, unit: m). Limits: It must be more than 0.

Input C<rho_particle>: particle density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<mu>: fluid viscosity (number, unit: Pa s). Limits: It must be more than 0.

Input C<length>: the size of the obstacle or the pipe (number, unit: m). Limits: It must be more than 0.

Returns: a Perl number. The Stokes number C<St> (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not finite, or a positive input is 0 or less. Correct the input value.

Error C<NoValue>: The result is too large for the number type. Use smaller, or less extreme, input values.

Example:

    use Math::RiceMath::FluidParticles qw(stokes_number stokes_number_f32);
    printf "%.6g\n", stokes_number(0.01, 0.0001, 2650, 0.001, 0.05);
    printf "%.6g\n", stokes_number_f32(0.01, 0.0001, 2650, 0.001, 0.05);

=head2 ferguson_church_dimensionless_velocity, ferguson_church_dimensionless_velocity_f32

Gives the settling speed of a particle without a unit, from its dimensionless diameter. One formula works for fine and for coarse grains.

Call form: C<ferguson_church_dimensionless_velocity(d_star, c1, c2)>. The single precision call is C<ferguson_church_dimensionless_velocity_f32(...)>. Both return one Perl number.

Inputs:

Input C<d_star>: the dimensionless diameter (number, unit: no unit). Limits: It must be 0 or more.

Input C<c1>: the constant of the viscous term (number, unit: no unit). Limits: It must be more than 0. Use 18 for a sphere.

Input C<c2>: the constant of the inertial term (number, unit: no unit). Limits: It must be more than 0. Use 1 for a sphere.

Returns: a Perl number. The dimensionless settling velocity (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not finite, C<d_star> is below 0, or C<c1> or C<c2> is 0 or less. Correct the input value.

Error C<NoValue>: The result is too large for the number type. Use smaller, or less extreme, input values.

Example:

    use Math::RiceMath::FluidParticles qw(ferguson_church_dimensionless_velocity ferguson_church_dimensionless_velocity_f32);
    printf "%.6g\n", ferguson_church_dimensionless_velocity(5, 18, 1);
    printf "%.6g\n", ferguson_church_dimensionless_velocity_f32(5, 18, 1);

=head2 stokes_drag_coefficient, stokes_drag_coefficient_f32

Gives the drag on a sphere when the flow is very slow and smooth. Use it for tiny particles in a thick fluid.

Call form: C<stokes_drag_coefficient(re)>. The single precision call is C<stokes_drag_coefficient_f32(...)>. Both return one Perl number.

Inputs:

Input C<re>: the particle Reynolds number (number, unit: no unit). Limits: It must be finite, more than 0, and at most 1.

Returns: a Perl number. The drag coefficient C<Cd> (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: C<re> is not finite, or is 0 or less. Correct the input value.

Error C<OutOfRange>: C<re> is above 1. Use an input inside the range of the method, or use another function.

Error C<NoValue>: The result is too large for the number type. Use smaller, or less extreme, input values.

Example:

    use Math::RiceMath::FluidParticles qw(stokes_drag_coefficient stokes_drag_coefficient_f32);
    printf "%.6g\n", stokes_drag_coefficient(0.1);
    printf "%.6g\n", stokes_drag_coefficient_f32(0.1);

=head2 oseen_drag_coefficient, oseen_drag_coefficient_f32

Gives the drag on a sphere for slow flow, a little more exact than the Stokes value.

Call form: C<oseen_drag_coefficient(re)>. The single precision call is C<oseen_drag_coefficient_f32(...)>. Both return one Perl number.

Inputs:

Input C<re>: the particle Reynolds number (number, unit: no unit). Limits: It must be finite, more than 0, and at most 5.

Returns: a Perl number. The drag coefficient C<Cd> (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: C<re> is not finite, or is 0 or less. Correct the input value.

Error C<OutOfRange>: C<re> is above 5. Use an input inside the range of the method, or use another function.

Error C<NoValue>: The result is too large for the number type. Use smaller, or less extreme, input values.

Example:

    use Math::RiceMath::FluidParticles qw(oseen_drag_coefficient oseen_drag_coefficient_f32);
    printf "%.6g\n", oseen_drag_coefficient(0.1);
    printf "%.6g\n", oseen_drag_coefficient_f32(0.1);

=head2 schiller_naumann_drag_coefficient, schiller_naumann_drag_coefficient_f32

Gives the drag on a sphere for flow from slow up to fast but not yet chaotic. It is a good default for many sand and droplet jobs.

Call form: C<schiller_naumann_drag_coefficient(re)>. The single precision call is C<schiller_naumann_drag_coefficient_f32(...)>. Both return one Perl number.

Inputs:

Input C<re>: the particle Reynolds number (number, unit: no unit). Limits: It must be finite, more than 0, and at most 1000.

Returns: a Perl number. The drag coefficient C<Cd> (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: C<re> is not finite, or is 0 or less. Correct the input value.

Error C<OutOfRange>: C<re> is above 1000. Use an input inside the range of the method, or use another function.

Error C<NoValue>: The result is too large for the number type. Use smaller, or less extreme, input values.

Example:

    use Math::RiceMath::FluidParticles qw(schiller_naumann_drag_coefficient schiller_naumann_drag_coefficient_f32);
    printf "%.6g\n", schiller_naumann_drag_coefficient(100);
    printf "%.6g\n", schiller_naumann_drag_coefficient_f32(100);

=head2 clift_gauvin_drag_coefficient, clift_gauvin_drag_coefficient_f32

Gives the drag on a sphere over a very wide range of flow speed. Use it when the flow can be fast.

Call form: C<clift_gauvin_drag_coefficient(re)>. The single precision call is C<clift_gauvin_drag_coefficient_f32(...)>. Both return one Perl number.

Inputs:

Input C<re>: the particle Reynolds number (number, unit: no unit). Limits: It must be finite, more than 0, and at most 3e5.

Returns: a Perl number. The drag coefficient C<Cd> (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: C<re> is not finite, or is 0 or less. Correct the input value.

Error C<OutOfRange>: C<re> is above 3e5. Use an input inside the range of the method, or use another function.

Error C<NoValue>: The result is too large for the number type. Use smaller, or less extreme, input values.

Example:

    use Math::RiceMath::FluidParticles qw(clift_gauvin_drag_coefficient clift_gauvin_drag_coefficient_f32);
    printf "%.6g\n", clift_gauvin_drag_coefficient(100);
    printf "%.6g\n", clift_gauvin_drag_coefficient_f32(100);

=head2 haider_levenspiel_drag_coefficient, haider_levenspiel_drag_coefficient_f32

Gives the drag on a sphere with the sphere form of the Haider and Levenspiel fit.

Call form: C<haider_levenspiel_drag_coefficient(re)>. The single precision call is C<haider_levenspiel_drag_coefficient_f32(...)>. Both return one Perl number.

Inputs:

Input C<re>: the particle Reynolds number (number, unit: no unit). Limits: It must be finite, more than 0, and at most 2.6e5.

Returns: a Perl number. The drag coefficient C<Cd> (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: C<re> is not finite, or is 0 or less. Correct the input value.

Error C<OutOfRange>: C<re> is above 2.6e5. Use an input inside the range of the method, or use another function.

Error C<NoValue>: The result is too large for the number type. Use smaller, or less extreme, input values.

Example:

    use Math::RiceMath::FluidParticles qw(haider_levenspiel_drag_coefficient haider_levenspiel_drag_coefficient_f32);
    printf "%.6g\n", haider_levenspiel_drag_coefficient(100);
    printf "%.6g\n", haider_levenspiel_drag_coefficient_f32(100);

=head2 morrison_drag_coefficient, morrison_drag_coefficient_f32

Gives the drag on a sphere for the widest range of the sphere fits of this library.

Call form: C<morrison_drag_coefficient(re)>. The single precision call is C<morrison_drag_coefficient_f32(...)>. Both return one Perl number.

Inputs:

Input C<re>: the particle Reynolds number (number, unit: no unit). Limits: It must be finite, more than 0, and at most 1e6.

Returns: a Perl number. The drag coefficient C<Cd> (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: C<re> is not finite, or is 0 or less. Correct the input value.

Error C<OutOfRange>: C<re> is above 1e6. Use an input inside the range of the method, or use another function.

Error C<NoValue>: The result is too large for the number type. Use smaller, or less extreme, input values.

Example:

    use Math::RiceMath::FluidParticles qw(morrison_drag_coefficient morrison_drag_coefficient_f32);
    printf "%.6g\n", morrison_drag_coefficient(1000);
    printf "%.6g\n", morrison_drag_coefficient_f32(1000);

=head2 cheng_drag_coefficient, cheng_drag_coefficient_f32

Gives the drag on a sphere with a short formula by Cheng. Use it when you want a simple explicit formula.

Call form: C<cheng_drag_coefficient(re)>. The single precision call is C<cheng_drag_coefficient_f32(...)>. Both return one Perl number.

Inputs:

Input C<re>: the particle Reynolds number (number, unit: no unit). Limits: It must be finite, more than 0, and at most 2e5.

Returns: a Perl number. The drag coefficient C<Cd> (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: C<re> is not finite, or is 0 or less. Correct the input value.

Error C<OutOfRange>: C<re> is above 2e5. Use an input inside the range of the method, or use another function.

Error C<NoValue>: The result is too large for the number type. Use smaller, or less extreme, input values.

Example:

    use Math::RiceMath::FluidParticles qw(cheng_drag_coefficient cheng_drag_coefficient_f32);
    printf "%.6g\n", cheng_drag_coefficient(100);
    printf "%.6g\n", cheng_drag_coefficient_f32(100);

=head2 khan_richardson_drag_coefficient, khan_richardson_drag_coefficient_f32

Gives the drag on a sphere with a short formula by Khan and Richardson.

Call form: C<khan_richardson_drag_coefficient(re)>. The single precision call is C<khan_richardson_drag_coefficient_f32(...)>. Both return one Perl number.

Inputs:

Input C<re>: the particle Reynolds number (number, unit: no unit). Limits: It must be finite, more than 0, and at most 1e5.

Returns: a Perl number. The drag coefficient C<Cd> (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: C<re> is not finite, or is 0 or less. Correct the input value.

Error C<OutOfRange>: C<re> is above 1e5. Use an input inside the range of the method, or use another function.

Error C<NoValue>: The result is too large for the number type. Use smaller, or less extreme, input values.

Example:

    use Math::RiceMath::FluidParticles qw(khan_richardson_drag_coefficient khan_richardson_drag_coefficient_f32);
    printf "%.6g\n", khan_richardson_drag_coefficient(100);
    printf "%.6g\n", khan_richardson_drag_coefficient_f32(100);

=head2 swamee_ojha_drag_coefficient, swamee_ojha_drag_coefficient_f32

Gives the drag on a sphere with a short formula by Swamee and Ojha.

Call form: C<swamee_ojha_drag_coefficient(re)>. The single precision call is C<swamee_ojha_drag_coefficient_f32(...)>. Both return one Perl number.

Inputs:

Input C<re>: the particle Reynolds number (number, unit: no unit). Limits: It must be finite, more than 0, and at most 1.5e5.

Returns: a Perl number. The drag coefficient C<Cd> (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: C<re> is not finite, or is 0 or less. Correct the input value.

Error C<OutOfRange>: C<re> is above 1.5e5. Use an input inside the range of the method, or use another function.

Error C<NoValue>: The result is too large for the number type. Use smaller, or less extreme, input values.

Example:

    use Math::RiceMath::FluidParticles qw(swamee_ojha_drag_coefficient swamee_ojha_drag_coefficient_f32);
    printf "%.6g\n", swamee_ojha_drag_coefficient(100);
    printf "%.6g\n", swamee_ojha_drag_coefficient_f32(100);

=head2 rouse_drag_coefficient, rouse_drag_coefficient_f32

Gives the drag on a sphere with the simple formula that Rouse proposed.

Call form: C<rouse_drag_coefficient(re)>. The single precision call is C<rouse_drag_coefficient_f32(...)>. Both return one Perl number.

Inputs:

Input C<re>: the particle Reynolds number (number, unit: no unit). Limits: It must be finite, more than 0, and at most 2e5.

Returns: a Perl number. The drag coefficient C<Cd> (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: C<re> is not finite, or is 0 or less. Correct the input value.

Error C<OutOfRange>: C<re> is above 2e5. Use an input inside the range of the method, or use another function.

Error C<NoValue>: The result is too large for the number type. Use smaller, or less extreme, input values.

Example:

    use Math::RiceMath::FluidParticles qw(rouse_drag_coefficient rouse_drag_coefficient_f32);
    printf "%.6g\n", rouse_drag_coefficient(100);
    printf "%.6g\n", rouse_drag_coefficient_f32(100);

=head2 hadamard_rybczynski_factor, hadamard_rybczynski_factor_f32

Gives the factor by which a drop or a bubble has less drag than a solid sphere. The factor is 2/3 for a gas bubble and tends to 1 for a solid sphere.

Call form: C<hadamard_rybczynski_factor(viscosity_ratio)>. The single precision call is C<hadamard_rybczynski_factor_f32(...)>. Both return one Perl number.

Inputs:

Input C<viscosity_ratio>: viscosity of the drop divided by viscosity of the fluid around it (number, unit: no unit). Limits: It must be 0 or more.

Returns: a Perl number. The factor C<f> (no unit), from 2/3 up to less than 1. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: C<viscosity_ratio> is not finite or is below 0. Correct the input value.

Example:

    use Math::RiceMath::FluidParticles qw(hadamard_rybczynski_factor hadamard_rybczynski_factor_f32);
    printf "%.6g\n", hadamard_rybczynski_factor(0.5);
    printf "%.6g\n", hadamard_rybczynski_factor_f32(0.5);

=head2 hadamard_rybczynski_drag_coefficient, hadamard_rybczynski_drag_coefficient_f32

Gives the drag coefficient of a small drop or bubble in slow flow.

Call form: C<hadamard_rybczynski_drag_coefficient(re, viscosity_ratio)>. The single precision call is C<hadamard_rybczynski_drag_coefficient_f32(...)>. Both return one Perl number.

Inputs:

Input C<re>: the particle Reynolds number (number, unit: no unit). Limits: It must be more than 0 and not more than 1.

Input C<viscosity_ratio>: viscosity of the drop divided by viscosity of the fluid around it (number, unit: no unit). Limits: It must be 0 or more.

Returns: a Perl number. The drag coefficient C<Cd> (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not finite, C<re> is 0 or less, or C<viscosity_ratio> is below 0. Correct the input value.

Error C<OutOfRange>: C<re> is more than 1. Use an input inside the range of the method, or use another function.

Example:

    use Math::RiceMath::FluidParticles qw(hadamard_rybczynski_drag_coefficient hadamard_rybczynski_drag_coefficient_f32);
    printf "%.6g\n", hadamard_rybczynski_drag_coefficient(0.1, 0.5);
    printf "%.6g\n", hadamard_rybczynski_drag_coefficient_f32(0.1, 0.5);

=head2 haider_levenspiel_shape_drag_coefficient, haider_levenspiel_shape_drag_coefficient_f32

Gives the drag on a grain that is not round, when you know its sphericity.

Call form: C<haider_levenspiel_shape_drag_coefficient(re, sphericity)>. The single precision call is C<haider_levenspiel_shape_drag_coefficient_f32(...)>. Both return one Perl number.

Inputs:

Input C<re>: the particle Reynolds number (number, unit: no unit). Limits: It must be finite, more than 0, and at most 2.6e5.

Input C<sphericity>: how close the particle is to a sphere (number, unit: no unit). Limits: 1 is a sphere. It must be at least 0.026 and at most 1.

Returns: a Perl number. The drag coefficient C<Cd> (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: C<re> or C<sphericity> is not finite, or is 0 or less, or C<sphericity> is above 1. Correct the input value.

Error C<OutOfRange>: C<re> is above 2.6e5. Use an input inside the range of the method, or use another function.

Error C<OutOfRange>: C<sphericity> is below 0.026. Use an input inside the range of the method, or use another function.

Error C<NoValue>: The result is too large for the number type. Use smaller, or less extreme, input values.

Example:

    use Math::RiceMath::FluidParticles qw(haider_levenspiel_shape_drag_coefficient haider_levenspiel_shape_drag_coefficient_f32);
    printf "%.6g\n", haider_levenspiel_shape_drag_coefficient(100, 0.8);
    printf "%.6g\n", haider_levenspiel_shape_drag_coefficient_f32(100, 0.8);

=head2 ganser_drag_coefficient, ganser_drag_coefficient_f32

Gives the drag on a grain of about equal size in all directions (such as a cube or a rounded stone), when you know its sphericity.

Call form: C<ganser_drag_coefficient(re, sphericity)>. The single precision call is C<ganser_drag_coefficient_f32(...)>. Both return one Perl number.

Inputs:

Input C<re>: the particle Reynolds number (number, unit: no unit). Limits: It must be finite, more than 0, and at most 1e5.

Input C<sphericity>: how close the particle is to a sphere (number, unit: no unit). Limits: 1 is a sphere. It must be at least 0.1 and at most 1.

Returns: a Perl number. The drag coefficient C<Cd> (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: C<re> or C<sphericity> is not finite, or is 0 or less, or C<sphericity> is above 1. Correct the input value.

Error C<OutOfRange>: C<re> is above 1e5. Use an input inside the range of the method, or use another function.

Error C<OutOfRange>: C<sphericity> is below 0.1. Use an input inside the range of the method, or use another function.

Error C<NoValue>: The result is too large for the number type. Use smaller, or less extreme, input values.

Example:

    use Math::RiceMath::FluidParticles qw(ganser_drag_coefficient ganser_drag_coefficient_f32);
    printf "%.6g\n", ganser_drag_coefficient(100, 0.8);
    printf "%.6g\n", ganser_drag_coefficient_f32(100, 0.8);

=head2 holzer_sommerfeld_drag_coefficient, holzer_sommerfeld_drag_coefficient_f32

Gives the drag coefficient of a particle that is not round. It uses two shape numbers.

Call form: C<holzer_sommerfeld_drag_coefficient(re, sphericity, crosswise_sphericity)>. The single precision call is C<holzer_sommerfeld_drag_coefficient_f32(...)>. Both return one Perl number.

Inputs:

Input C<re>: the particle Reynolds number (number, unit: no unit). Limits: It must be more than 0 and not more than 300000.

Input C<sphericity>: how close the particle is to a sphere (number, unit: no unit). Limits: It must be more than 0 and not more than 1.

Input C<crosswise_sphericity>: the same measure for the view across the flow (number, unit: no unit). Limits: It must be more than 0 and not more than 1.

Returns: a Perl number. The drag coefficient C<Cd> (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not finite or not in its range. Correct the input value.

Error C<OutOfRange>: C<re> is more than 300000. Use an input inside the range of the method, or use another function.

Error C<NoValue>: The result is too large for the number type. Use smaller, or less extreme, input values.

Example:

    use Math::RiceMath::FluidParticles qw(holzer_sommerfeld_drag_coefficient holzer_sommerfeld_drag_coefficient_f32);
    printf "%.6g\n", holzer_sommerfeld_drag_coefficient(100, 0.8, 0.7);
    printf "%.6g\n", holzer_sommerfeld_drag_coefficient_f32(100, 0.8, 0.7);

=head2 tran_cong_drag_coefficient, tran_cong_drag_coefficient_f32

Gives the drag coefficient of a particle that is not round. It uses the size of its shadow and how round the shadow is.

Call form: C<tran_cong_drag_coefficient(re, diameter_ratio, circularity)>. The single precision call is C<tran_cong_drag_coefficient_f32(...)>. Both return one Perl number.

Inputs:

Input C<re>: the particle Reynolds number (number, unit: no unit). Limits: It must be more than 0 and not more than 1500.

Input C<diameter_ratio>: diameter of the circle with the same area as the shadow, divided by the diameter of the sphere with the same volume (number, unit: no unit). Limits: It must be more than 0.

Input C<circularity>: how round the shadow is (number, unit: no unit). Limits: It must be more than 0 and not more than 1.

Returns: a Perl number. The drag coefficient C<Cd> (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not finite or not in its range. Correct the input value.

Error C<OutOfRange>: C<re> is more than 1500. Use an input inside the range of the method, or use another function.

Error C<NoValue>: The result is too large for the number type. Use smaller, or less extreme, input values.

Example:

    use Math::RiceMath::FluidParticles qw(tran_cong_drag_coefficient tran_cong_drag_coefficient_f32);
    printf "%.6g\n", tran_cong_drag_coefficient(100, 0.9, 0.9);
    printf "%.6g\n", tran_cong_drag_coefficient_f32(100, 0.9, 0.9);

=head2 terminal_reynolds_number, terminal_reynolds_number_f32

Finds the Reynolds number of a particle that falls at its steady speed. Use it when you pick the drag law yourself.

Call form: C<terminal_reynolds_number(ar, re_max, drag)>. The single precision call is C<terminal_reynolds_number_f32(...)>. Both return one Perl number.

Inputs:

Input C<ar>: the Archimedes number (number, unit: no unit). Limits: It must be finite and 0 or more.

Input C<re_max>: the largest Reynolds number that your drag law accepts (number, unit: no unit). Limits: It must be finite and more than 0.

Input C<drag>: your drag function (code ref, unit: no unit). Limits: It takes C<Re> and gives C<Cd>, or an error.

Returns: a Perl number. The Reynolds number at the steady speed (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: C<ar> or C<re_max> is not valid. Correct the input value.

Error C<OutOfRange>: The answer is above C<re_max>. Use an input inside the range of the method, or use another function.

Example:

    use Math::RiceMath::FluidParticles qw(terminal_reynolds_number terminal_reynolds_number_f32 schiller_naumann_drag_coefficient);
    printf "%.6g\n", terminal_reynolds_number(100, 1000, sub { schiller_naumann_drag_coefficient($_[0]) });
    printf "%.6g\n", terminal_reynolds_number_f32(100, 1000, sub { schiller_naumann_drag_coefficient($_[0]) });

=head2 terminal_velocity, terminal_velocity_f32

Tells you how fast a particle falls at a steady speed in a fluid, with the drag law that you give. Use it for sand in water, dust in air and similar jobs.

Call form: C<terminal_velocity(diameter, rho_particle, rho_fluid, mu, g, re_max, drag)>. The single precision call is C<terminal_velocity_f32(...)>. Both return one Perl number.

Inputs:

Input C<diameter>: particle diameter (number, unit: m). Limits: It must be more than 0.

Input C<rho_particle>: particle density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<rho_fluid>: fluid density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<mu>: fluid viscosity (number, unit: Pa s). Limits: It must be more than 0.

Input C<g>: gravity (number, unit: m/s^2). Limits: It must be more than 0.

Input C<re_max>: the largest Reynolds number that your drag law accepts (number, unit: no unit). Limits: It must be more than 0.

Input C<drag>: your drag function (code ref, unit: no unit). Limits: It takes C<Re> and gives C<Cd>, or an error.

Returns: a Perl number. The steady speed, in m/s. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not finite, or is 0 or less. Correct the input value.

Error C<OutOfRange>: The answer is above C<re_max>. Use an input inside the range of the method, or use another function.

Example:

    use Math::RiceMath::FluidParticles qw(terminal_velocity terminal_velocity_f32 schiller_naumann_drag_coefficient);
    printf "%.6g\n", terminal_velocity(0.0001, 2650, 1000, 0.001, 9.80665, 1000, sub { schiller_naumann_drag_coefficient($_[0]) });
    printf "%.6g\n", terminal_velocity_f32(0.0001, 2650, 1000, 0.001, 9.80665, 1000, sub { schiller_naumann_drag_coefficient($_[0]) });

=head2 stokes_terminal_velocity, stokes_terminal_velocity_f32

Tells you how fast a small particle falls in a thick fluid. It is the quick closed formula for slow flow.

Call form: C<stokes_terminal_velocity(diameter, rho_particle, rho_fluid, mu, g)>. The single precision call is C<stokes_terminal_velocity_f32(...)>. Both return one Perl number.

Inputs:

Input C<diameter>: particle diameter (number, unit: m). Limits: It must be more than 0.

Input C<rho_particle>: particle density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<rho_fluid>: fluid density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<mu>: fluid viscosity (number, unit: Pa s). Limits: It must be more than 0.

Input C<g>: gravity (number, unit: m/s^2). Limits: It must be more than 0.

Returns: a Perl number. The steady speed, in m/s. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not finite, or is 0 or less. Correct the input value.

Example:

    use Math::RiceMath::FluidParticles qw(stokes_terminal_velocity stokes_terminal_velocity_f32);
    printf "%.6g\n", stokes_terminal_velocity(5e-05, 2650, 1000, 0.001, 9.80665);
    printf "%.6g\n", stokes_terminal_velocity_f32(5e-05, 2650, 1000, 0.001, 9.80665);

=head2 hadamard_rybczynski_terminal_velocity, hadamard_rybczynski_terminal_velocity_f32

Tells you how fast a small drop or bubble rises or falls at a steady speed in slow flow.

Call form: C<hadamard_rybczynski_terminal_velocity(diameter, rho_particle, rho_fluid, mu, mu_particle, g)>. The single precision call is C<hadamard_rybczynski_terminal_velocity_f32(...)>. Both return one Perl number.

Inputs:

Input C<diameter>: drop diameter (number, unit: m). Limits: It must be more than 0.

Input C<rho_particle>: drop density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<rho_fluid>: fluid density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<mu>: fluid viscosity (number, unit: Pa s). Limits: It must be more than 0.

Input C<mu_particle>: drop viscosity (number, unit: Pa s). Limits: It must be 0 or more.

Input C<g>: gravity (number, unit: m/s^2). Limits: It must be more than 0.

Returns: a Perl number. The steady speed, in m/s. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not finite or not in its range. Correct the input value.

Error C<OutOfRange>: The Reynolds number of the answer is more than 1. Use an input inside the range of the method, or use another function.

Error C<NoValue>: The result is too large for the number type. Use smaller, or less extreme, input values.

Example:

    use Math::RiceMath::FluidParticles qw(hadamard_rybczynski_terminal_velocity hadamard_rybczynski_terminal_velocity_f32);
    printf "%.6g\n", hadamard_rybczynski_terminal_velocity(5e-05, 1500, 1000, 0.001, 0.002, 9.80665);
    printf "%.6g\n", hadamard_rybczynski_terminal_velocity_f32(5e-05, 1500, 1000, 0.001, 0.002, 9.80665);

=head2 stokes_relaxation_time, stokes_relaxation_time_f32

Tells you how long a particle needs to adjust to a new fluid speed. A short time means that it follows the fluid fast.

Call form: C<stokes_relaxation_time(diameter, rho_particle, mu)>. The single precision call is C<stokes_relaxation_time_f32(...)>. Both return one Perl number.

Inputs:

Input C<diameter>: particle diameter (number, unit: m). Limits: It must be more than 0.

Input C<rho_particle>: particle density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<mu>: fluid viscosity (number, unit: Pa s). Limits: It must be more than 0.

Returns: a Perl number. The relaxation time C<tau>, in s. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not finite, or is 0 or less. Correct the input value.

Example:

    use Math::RiceMath::FluidParticles qw(stokes_relaxation_time stokes_relaxation_time_f32);
    printf "%.6g\n", stokes_relaxation_time(0.0001, 2650, 0.001);
    printf "%.6g\n", stokes_relaxation_time_f32(0.0001, 2650, 0.001);

=head2 stokes_transient_velocity, stokes_transient_velocity_f32

Tells you how fast a particle moves some time after it starts to fall or to slow down.

Call form: C<stokes_transient_velocity(time, tau, v0, v_terminal)>. The single precision call is C<stokes_transient_velocity_f32(...)>. Both return one Perl number.

Inputs:

Input C<time>: time since the start (number, unit: s). Limits: It must be 0 or more.

Input C<tau>: the relaxation time (number, unit: s). Limits: It must be more than 0.

Input C<v0>: the speed at the start (number, unit: m/s). Limits: It must be finite.

Input C<v_terminal>: the steady speed (number, unit: m/s). Limits: It must be finite.

Returns: a Perl number. The speed at C<time>, in m/s. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not finite, C<time> is negative, or C<tau> is 0 or less. Correct the input value.

Example:

    use Math::RiceMath::FluidParticles qw(stokes_transient_velocity stokes_transient_velocity_f32);
    printf "%.6g\n", stokes_transient_velocity(0.01, 0.001, 0, 0.1);
    printf "%.6g\n", stokes_transient_velocity_f32(0.01, 0.001, 0, 0.1);

=head2 stokes_transient_distance, stokes_transient_distance_f32

Tells you how far a particle has moved some time after it starts to fall or to slow down.

Call form: C<stokes_transient_distance(time, tau, v0, v_terminal)>. The single precision call is C<stokes_transient_distance_f32(...)>. Both return one Perl number.

Inputs:

Input C<time>: time since the start (number, unit: s). Limits: It must be 0 or more.

Input C<tau>: the relaxation time (number, unit: s). Limits: It must be more than 0.

Input C<v0>: the speed at the start (number, unit: m/s). Limits: It must be finite.

Input C<v_terminal>: the steady speed (number, unit: m/s). Limits: It must be finite.

Returns: a Perl number. The distance moved, in m. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not finite, C<time> is negative, or C<tau> is 0 or less. Correct the input value.

Example:

    use Math::RiceMath::FluidParticles qw(stokes_transient_distance stokes_transient_distance_f32);
    printf "%.6g\n", stokes_transient_distance(0.01, 0.001, 0, 0.1);
    printf "%.6g\n", stokes_transient_distance_f32(0.01, 0.001, 0, 0.1);

=head2 richardson_zaki_exponent, richardson_zaki_exponent_f32

Gives the exponent that tells how strongly a crowd of particles slows the settling. It also counts the effect of the tube wall.

Call form: C<richardson_zaki_exponent(re, wall_ratio)>. The single precision call is C<richardson_zaki_exponent_f32(...)>. Both return one Perl number.

Inputs:

Input C<re>: the particle Reynolds number (number, unit: no unit). Limits: It must be finite and 0 or more.

Input C<wall_ratio>: particle diameter divided by tube diameter (number, unit: no unit). Limits: It must be 0 or more and less than 1.

Returns: a Perl number. The exponent C<n> (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: C<re> or C<wall_ratio> is not finite or is out of its limits. Correct the input value.

Example:

    use Math::RiceMath::FluidParticles qw(richardson_zaki_exponent richardson_zaki_exponent_f32);
    printf "%.6g\n", richardson_zaki_exponent(10, 0.05);
    printf "%.6g\n", richardson_zaki_exponent_f32(10, 0.05);

=head2 garside_al_dibouni_exponent, garside_al_dibouni_exponent_f32

Gives the exponent for the slowdown of a crowd of particles, with the method of Garside and Al-Dibouni.

Call form: C<garside_al_dibouni_exponent(re)>. The single precision call is C<garside_al_dibouni_exponent_f32(...)>. Both return one Perl number.

Inputs:

Input C<re>: the particle Reynolds number (number, unit: no unit). Limits: It must be finite and 0 or more.

Returns: a Perl number. The exponent C<n> (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: C<re> is not finite or is negative. Correct the input value.

Example:

    use Math::RiceMath::FluidParticles qw(garside_al_dibouni_exponent garside_al_dibouni_exponent_f32);
    printf "%.6g\n", garside_al_dibouni_exponent(10);
    printf "%.6g\n", garside_al_dibouni_exponent_f32(10);

=head2 rowe_exponent, rowe_exponent_f32

Gives the exponent for the slowdown of a crowd of particles, with the method of Rowe.

Call form: C<rowe_exponent(re)>. The single precision call is C<rowe_exponent_f32(...)>. Both return one Perl number.

Inputs:

Input C<re>: the particle Reynolds number (number, unit: no unit). Limits: It must be finite and 0 or more.

Returns: a Perl number. The exponent C<n> (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: C<re> is not finite or is negative. Correct the input value.

Example:

    use Math::RiceMath::FluidParticles qw(rowe_exponent rowe_exponent_f32);
    printf "%.6g\n", rowe_exponent(10);
    printf "%.6g\n", rowe_exponent_f32(10);

=head2 hindered_settling_velocity, hindered_settling_velocity_f32

Tells you how fast a particle settles in a crowd, when you know how fast it settles alone.

Call form: C<hindered_settling_velocity(v_terminal, voidage, n)>. The single precision call is C<hindered_settling_velocity_f32(...)>. Both return one Perl number.

Inputs:

Input C<v_terminal>: the speed of one particle alone (number, unit: m/s). Limits: It must be finite.

Input C<voidage>: the part of the volume that is fluid (number, unit: no unit). Limits: It must be more than 0 and at most 1.

Input C<n>: the exponent from one of the exponent functions (number, unit: no unit). Limits: It must be 0 or more.

Returns: a Perl number. The hindered speed, in m/s. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not finite or is out of its limits. Correct the input value.

Example:

    use Math::RiceMath::FluidParticles qw(hindered_settling_velocity hindered_settling_velocity_f32);
    printf "%.6g\n", hindered_settling_velocity(0.05, 0.5, 4.0);
    printf "%.6g\n", hindered_settling_velocity_f32(0.05, 0.5, 4.0);

=head2 expanded_bed_voidage, expanded_bed_voidage_f32

Tells you how open a bed of particles becomes when fluid flows up through it at a given speed.

Call form: C<expanded_bed_voidage(velocity, v_terminal, n)>. The single precision call is C<expanded_bed_voidage_f32(...)>. Both return one Perl number.

Inputs:

Input C<velocity>: the upward fluid speed (number, unit: m/s). Limits: It must be finite and 0 or more.

Input C<v_terminal>: the speed of one particle alone (number, unit: m/s). Limits: It must be more than 0.

Input C<n>: the exponent (number, unit: no unit). Limits: It must be more than 0.

Returns: a Perl number. The voidage (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not finite or is out of its limits. Correct the input value.

Error C<NoValue>: C<velocity> is above C<v_terminal>. Use smaller, or less extreme, input values.

Example:

    use Math::RiceMath::FluidParticles qw(expanded_bed_voidage expanded_bed_voidage_f32);
    printf "%.6g\n", expanded_bed_voidage(0.02, 0.05, 4.0);
    printf "%.6g\n", expanded_bed_voidage_f32(0.02, 0.05, 4.0);

=head2 francis_wall_factor, francis_wall_factor_f32

Tells you how much a tube wall slows a falling sphere. The answer is a factor from 0 to 1 that you multiply with the speed in an unbounded fluid.

Call form: C<francis_wall_factor(wall_ratio)>. The single precision call is C<francis_wall_factor_f32(...)>. Both return one Perl number.

Inputs:

Input C<wall_ratio>: particle diameter divided by tube diameter (number, unit: no unit). Limits: It must be 0 or more and less than 1.

Returns: a Perl number. The wall factor (no unit): the speed in the tube divided by the speed in an unbounded fluid. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: C<wall_ratio> is not finite, is below 0, or is 1 or more. Correct the input value.

Example:

    use Math::RiceMath::FluidParticles qw(francis_wall_factor francis_wall_factor_f32);
    printf "%.6g\n", francis_wall_factor(0.1);
    printf "%.6g\n", francis_wall_factor_f32(0.1);

=head2 haberman_sayre_wall_factor, haberman_sayre_wall_factor_f32

Tells you how much a tube wall slows a falling sphere, with the Haberman-Sayre form. Use it as a second opinion next to the Francis factor.

Call form: C<haberman_sayre_wall_factor(wall_ratio)>. The single precision call is C<haberman_sayre_wall_factor_f32(...)>. Both return one Perl number.

Inputs:

Input C<wall_ratio>: particle diameter divided by tube diameter (number, unit: no unit). Limits: It must be 0 or more and less than 1.

Returns: a Perl number. The wall factor (no unit): the speed in the tube divided by the speed in an unbounded fluid. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: C<wall_ratio> is not finite, is below 0, or is 1 or more. Correct the input value.

Example:

    use Math::RiceMath::FluidParticles qw(haberman_sayre_wall_factor haberman_sayre_wall_factor_f32);
    printf "%.6g\n", haberman_sayre_wall_factor(0.1);
    printf "%.6g\n", haberman_sayre_wall_factor_f32(0.1);

=head2 munroe_wall_factor, munroe_wall_factor_f32

Tells you how much a tube wall slows a falling sphere, with the Munroe form. This form is the simplest of the wall factors.

Call form: C<munroe_wall_factor(wall_ratio)>. The single precision call is C<munroe_wall_factor_f32(...)>. Both return one Perl number.

Inputs:

Input C<wall_ratio>: particle diameter divided by tube diameter (number, unit: no unit). Limits: It must be 0 or more and less than 1.

Returns: a Perl number. The wall factor (no unit): the speed in the tube divided by the speed in an unbounded fluid. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: C<wall_ratio> is not finite, is below 0, or is 1 or more. Correct the input value.

Example:

    use Math::RiceMath::FluidParticles qw(munroe_wall_factor munroe_wall_factor_f32);
    printf "%.6g\n", munroe_wall_factor(0.1);
    printf "%.6g\n", munroe_wall_factor_f32(0.1);

=head2 di_felice_wall_factor, di_felice_wall_factor_f32

Tells you how much a tube wall slows a falling sphere, with a form that also depends on the Reynolds number.

Call form: C<di_felice_wall_factor(re, wall_ratio)>. The single precision call is C<di_felice_wall_factor_f32(...)>. Both return one Perl number.

Inputs:

Input C<re>: the particle Reynolds number (number, unit: no unit). Limits: It must be 0 or more.

Input C<wall_ratio>: particle diameter divided by tube diameter (number, unit: no unit). Limits: It must be 0 or more and less than 1.

Returns: a Perl number. The wall factor (no unit): the speed in the tube divided by the speed in an unbounded fluid. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not finite, C<re> is below 0, or C<wall_ratio> is below 0 or 1 or more. Correct the input value.

Example:

    use Math::RiceMath::FluidParticles qw(di_felice_wall_factor di_felice_wall_factor_f32);
    printf "%.6g\n", di_felice_wall_factor(10, 0.1);
    printf "%.6g\n", di_felice_wall_factor_f32(10, 0.1);

=head2 ergun_pressure_gradient, ergun_pressure_gradient_f32

Tells you how much pressure you lose for each metre of a packed bed. Use it to size a pump or a column.

Call form: C<ergun_pressure_gradient(diameter, voidage, velocity, rho_fluid, mu)>. The single precision call is C<ergun_pressure_gradient_f32(...)>. Both return one Perl number.

Inputs:

Input C<diameter>: grain diameter (number, unit: m). Limits: It must be more than 0.

Input C<voidage>: the part of the bed volume that is empty (number, unit: no unit). Limits: It must be more than 0 and less than 1.

Input C<velocity>: speed of the fluid if the bed were empty (number, unit: m/s). Limits: It must be 0 or more.

Input C<rho_fluid>: fluid density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<mu>: fluid viscosity (number, unit: Pa s). Limits: It must be more than 0.

Returns: a Perl number. The pressure drop for each metre of bed, in Pa/m. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not finite or is out of its limits. Correct the input value.

Example:

    use Math::RiceMath::FluidParticles qw(ergun_pressure_gradient ergun_pressure_gradient_f32);
    printf "%.6g\n", ergun_pressure_gradient(0.001, 0.4, 0.01, 1000, 0.001);
    printf "%.6g\n", ergun_pressure_gradient_f32(0.001, 0.4, 0.01, 1000, 0.001);

=head2 kta_pressure_gradient, kta_pressure_gradient_f32

Tells you the pressure loss for each metre of a packed bed, with the KTA rule. Use it for beds with a voidage in a narrow band.

Call form: C<kta_pressure_gradient(diameter, voidage, velocity, rho_fluid, mu)>. The single precision call is C<kta_pressure_gradient_f32(...)>. Both return one Perl number.

Inputs:

Input C<diameter>: grain diameter (number, unit: m). Limits: It must be more than 0.

Input C<voidage>: the part of the bed volume that is empty (number, unit: no unit). Limits: It must be more than 0 and less than 1.

Input C<velocity>: speed of the fluid if the bed were empty (number, unit: m/s). Limits: It must be 0 or more.

Input C<rho_fluid>: fluid density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<mu>: fluid viscosity (number, unit: Pa s). Limits: It must be more than 0.

Returns: a Perl number. The pressure drop for each metre of bed, in Pa/m. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not finite or is out of its limits. Correct the input value.

Error C<OutOfRange>: C<voidage> is below 0.36 or above 0.42. Use an input inside the range of the method, or use another function.

Example:

    use Math::RiceMath::FluidParticles qw(kta_pressure_gradient kta_pressure_gradient_f32);
    printf "%.6g\n", kta_pressure_gradient(0.001, 0.4, 0.01, 1000, 0.001);
    printf "%.6g\n", kta_pressure_gradient_f32(0.001, 0.4, 0.01, 1000, 0.001);

=head2 kozeny_carman_pressure_gradient, kozeny_carman_pressure_gradient_f32

Tells you the pressure loss for each metre of a packed bed when the flow is slow.

Call form: C<kozeny_carman_pressure_gradient(diameter, voidage, velocity, rho_fluid, mu)>. The single precision call is C<kozeny_carman_pressure_gradient_f32(...)>. Both return one Perl number.

Inputs:

Input C<diameter>: grain diameter (number, unit: m). Limits: It must be more than 0.

Input C<voidage>: the part of the bed volume that is empty (number, unit: no unit). Limits: It must be more than 0 and less than 1.

Input C<velocity>: speed of the fluid if the bed were empty (number, unit: m/s). Limits: It must be 0 or more.

Input C<rho_fluid>: fluid density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<mu>: fluid viscosity (number, unit: Pa s). Limits: It must be more than 0.

Returns: a Perl number. The pressure drop for each metre of bed, in Pa/m. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not finite or is out of its limits. Correct the input value.

Example:

    use Math::RiceMath::FluidParticles qw(kozeny_carman_pressure_gradient kozeny_carman_pressure_gradient_f32);
    printf "%.6g\n", kozeny_carman_pressure_gradient(0.001, 0.4, 0.0001, 1000, 0.001);
    printf "%.6g\n", kozeny_carman_pressure_gradient_f32(0.001, 0.4, 0.0001, 1000, 0.001);

=head2 ergun_superficial_velocity, ergun_superficial_velocity_f32

Tells you how fast the fluid can flow through a packed bed for a pressure loss that you allow.

Call form: C<ergun_superficial_velocity(diameter, voidage, gradient, rho_fluid, mu)>. The single precision call is C<ergun_superficial_velocity_f32(...)>. Both return one Perl number.

Inputs:

Input C<diameter>: grain diameter (number, unit: m). Limits: It must be more than 0.

Input C<voidage>: the part of the bed volume that is empty (number, unit: no unit). Limits: It must be more than 0 and less than 1.

Input C<gradient>: the allowed pressure drop for each metre (number, unit: Pa/m). Limits: It must be 0 or more.

Input C<rho_fluid>: fluid density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<mu>: fluid viscosity (number, unit: Pa s). Limits: It must be more than 0.

Returns: a Perl number. The speed of the fluid if the bed were empty, in m/s. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not finite or is out of its limits. Correct the input value.

Example:

    use Math::RiceMath::FluidParticles qw(ergun_superficial_velocity ergun_superficial_velocity_f32);
    printf "%.6g\n", ergun_superficial_velocity(0.001, 0.4, 10000, 1000, 0.001);
    printf "%.6g\n", ergun_superficial_velocity_f32(0.001, 0.4, 10000, 1000, 0.001);

=head2 ergun_minimum_fluidization_reynolds, ergun_minimum_fluidization_reynolds_f32

Tells you at which flow the bed starts to float, when you know the grain shape and the bed voidage.

Call form: C<ergun_minimum_fluidization_reynolds(ar, voidage, sphericity)>. The single precision call is C<ergun_minimum_fluidization_reynolds_f32(...)>. Both return one Perl number.

Inputs:

Input C<ar>: the Archimedes number (number, unit: no unit). Limits: It must be finite and 0 or more.

Input C<voidage>: the empty part of the bed at that point (number, unit: no unit). Limits: It must be more than 0 and less than 1.

Input C<sphericity>: how close the grain is to a sphere (number, unit: no unit). Limits: It must be more than 0 and at most 1.

Returns: a Perl number. The Reynolds number at minimum fluidization (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not finite or is out of its limits. Correct the input value.

Example:

    use Math::RiceMath::FluidParticles qw(ergun_minimum_fluidization_reynolds ergun_minimum_fluidization_reynolds_f32);
    printf "%.6g\n", ergun_minimum_fluidization_reynolds(100000, 0.4, 0.8);
    printf "%.6g\n", ergun_minimum_fluidization_reynolds_f32(100000, 0.4, 0.8);

=head2 wen_yu_minimum_fluidization_reynolds, wen_yu_minimum_fluidization_reynolds_f32

Tells you at which flow the bed starts to float, with the fit of Wen and Yu. You only need the Archimedes number.

Call form: C<wen_yu_minimum_fluidization_reynolds(ar)>. The single precision call is C<wen_yu_minimum_fluidization_reynolds_f32(...)>. Both return one Perl number.

Inputs:

Input C<ar>: the Archimedes number (number, unit: no unit). Limits: It must be finite and 0 or more.

Returns: a Perl number. The Reynolds number at minimum fluidization (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: C<ar> is not finite or is negative. Correct the input value.

Example:

    use Math::RiceMath::FluidParticles qw(wen_yu_minimum_fluidization_reynolds wen_yu_minimum_fluidization_reynolds_f32);
    printf "%.6g\n", wen_yu_minimum_fluidization_reynolds(100000);
    printf "%.6g\n", wen_yu_minimum_fluidization_reynolds_f32(100000);

=head2 chitester_minimum_fluidization_reynolds, chitester_minimum_fluidization_reynolds_f32

Tells you at which flow the bed starts to float, with the fit of Chitester and others. You only need the Archimedes number.

Call form: C<chitester_minimum_fluidization_reynolds(ar)>. The single precision call is C<chitester_minimum_fluidization_reynolds_f32(...)>. Both return one Perl number.

Inputs:

Input C<ar>: the Archimedes number (number, unit: no unit). Limits: It must be finite and 0 or more.

Returns: a Perl number. The Reynolds number at minimum fluidization (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: C<ar> is not finite or is negative. Correct the input value.

Example:

    use Math::RiceMath::FluidParticles qw(chitester_minimum_fluidization_reynolds chitester_minimum_fluidization_reynolds_f32);
    printf "%.6g\n", chitester_minimum_fluidization_reynolds(100000);
    printf "%.6g\n", chitester_minimum_fluidization_reynolds_f32(100000);

=head2 grace_minimum_fluidization_reynolds, grace_minimum_fluidization_reynolds_f32

Tells you at which flow the bed starts to float, with the fit of Grace. You only need the Archimedes number.

Call form: C<grace_minimum_fluidization_reynolds(ar)>. The single precision call is C<grace_minimum_fluidization_reynolds_f32(...)>. Both return one Perl number.

Inputs:

Input C<ar>: the Archimedes number (number, unit: no unit). Limits: It must be finite and 0 or more.

Returns: a Perl number. The Reynolds number at minimum fluidization (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: C<ar> is not finite or is negative. Correct the input value.

Example:

    use Math::RiceMath::FluidParticles qw(grace_minimum_fluidization_reynolds grace_minimum_fluidization_reynolds_f32);
    printf "%.6g\n", grace_minimum_fluidization_reynolds(100000);
    printf "%.6g\n", grace_minimum_fluidization_reynolds_f32(100000);

=head2 drag_coefficient, drag_coefficient_f32

Gives the drag coefficient with the law that you choose. Use it when the law is a setting of your program.

Call form: C<drag_coefficient(law, re)>. The single precision call is C<drag_coefficient_f32(...)>. Both return one Perl number.

Inputs:

Input C<law>: the drag law (C<DragLaw>) (name, code or array ref, unit: no unit). Limits: Some laws carry a sphericity or other shape values.

Input C<re>: the particle Reynolds number (number, unit: no unit). Limits: It must be more than 0 and in the range of the law.

Returns: a Perl number. The drag coefficient C<Cd> (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not valid for the law. Correct the input value.

Error C<OutOfRange>: An input is outside the range of the law. Use an input inside the range of the method, or use another function.

Example:

    use Math::RiceMath::FluidParticles qw(drag_coefficient drag_coefficient_f32);
    printf "%.6g\n", drag_coefficient('schiller_naumann', 100);
    printf "%.6g\n", drag_coefficient_f32('schiller_naumann', 100);

=head2 settling_velocity, settling_velocity_f32

Tells you how fast a particle falls at a steady speed, with the drag law that you choose.

Call form: C<settling_velocity(law, diameter, rho_particle, rho_fluid, mu, g)>. The single precision call is C<settling_velocity_f32(...)>. Both return one Perl number.

Inputs:

Input C<law>: the drag law (C<DragLaw>) (name, code or array ref, unit: no unit). Limits: Some laws carry a sphericity or other shape values. The type lists the laws that this function accepts.

Input C<diameter>: particle diameter (number, unit: m). Limits: It must be more than 0.

Input C<rho_particle>: particle density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<rho_fluid>: fluid density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<mu>: fluid viscosity (number, unit: Pa s). Limits: It must be more than 0.

Input C<g>: gravity (number, unit: m/s^2). Limits: It must be more than 0.

Returns: a Perl number. The steady speed, in m/s. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not valid. Correct the input value.

Error C<OutOfRange>: The answer is outside the range of the law. Use an input inside the range of the method, or use another function.

Example:

    use Math::RiceMath::FluidParticles qw(settling_velocity settling_velocity_f32);
    printf "%.6g\n", settling_velocity('schiller_naumann', 0.0001, 2650, 1000, 0.001, 9.80665);
    printf "%.6g\n", settling_velocity_f32('schiller_naumann', 0.0001, 2650, 1000, 0.001, 9.80665);

=head2 power_law_particle_reynolds_number, power_law_particle_reynolds_number_f32

Gives the particle Reynolds number in a power-law fluid.

Call form: C<power_law_particle_reynolds_number(velocity, diameter, rho_fluid, consistency, flow_index)>. The single precision call is C<power_law_particle_reynolds_number_f32(...)>. Both return one Perl number.

Inputs:

Input C<velocity>: velocity (number, unit: m/s). Limits: It must be finite.

Input C<diameter>: particle diameter (number, unit: m). Limits: It must be more than 0.

Input C<rho_fluid>: fluid density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<consistency>: consistency of the power-law fluid (number, unit: Pa s^n). Limits: It must be more than 0.

Input C<flow_index>: flow index n (number, unit: no unit). Limits: It must be more than 0.

Returns: a Perl number. No unit. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not valid. Correct the input value.

Error C<OutOfRange>: An input is outside the range of the method.

Error C<NoValue>: The result does not fit in the number type.

Example:

    use Math::RiceMath::FluidParticles qw(power_law_particle_reynolds_number power_law_particle_reynolds_number_f32);
    printf "%.6g\n", power_law_particle_reynolds_number(0.01, 0.001, 1000, 1, 0.8);
    printf "%.6g\n", power_law_particle_reynolds_number_f32(0.01, 0.001, 1000, 1, 0.8);

=head2 power_law_drag_coefficient_amu, power_law_drag_coefficient_amu_f32

Gives the creeping-flow drag coefficient in a power-law fluid (Acharya and others).

Call form: C<power_law_drag_coefficient_amu(re, flow_index)>. The single precision call is C<power_law_drag_coefficient_amu_f32(...)>. Both return one Perl number.

Inputs:

Input C<re>: Reynolds number (number, unit: no unit). Limits: It must be more than 0 and at most 1.

Input C<flow_index>: flow index n (number, unit: no unit). Limits: It must be from 0.1 to 1.

Returns: a Perl number. Dimensionless factor. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not valid. Correct the input value.

Error C<OutOfRange>: An input is outside the range of the method.

Error C<NoValue>: The result does not fit in the number type.

Example:

    use Math::RiceMath::FluidParticles qw(power_law_drag_coefficient_amu power_law_drag_coefficient_amu_f32);
    printf "%.6g\n", power_law_drag_coefficient_amu(0.5, 0.8);
    printf "%.6g\n", power_law_drag_coefficient_amu_f32(0.5, 0.8);

=head2 power_law_drag_coefficient_kmy, power_law_drag_coefficient_kmy_f32

Gives the creeping-flow drag coefficient in a power-law fluid (Kawase and Moo-Young).

Call form: C<power_law_drag_coefficient_kmy(re, flow_index)>. The single precision call is C<power_law_drag_coefficient_kmy_f32(...)>. Both return one Perl number.

Inputs:

Input C<re>: Reynolds number (number, unit: no unit). Limits: It must be more than 0 and at most 1.

Input C<flow_index>: flow index n (number, unit: no unit). Limits: It must be from 0.1 to 1.

Returns: a Perl number. Dimensionless factor. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not valid. Correct the input value.

Error C<OutOfRange>: An input is outside the range of the method.

Error C<NoValue>: The result does not fit in the number type.

Example:

    use Math::RiceMath::FluidParticles qw(power_law_drag_coefficient_kmy power_law_drag_coefficient_kmy_f32);
    printf "%.6g\n", power_law_drag_coefficient_kmy(0.5, 0.8);
    printf "%.6g\n", power_law_drag_coefficient_kmy_f32(0.5, 0.8);

=head2 power_law_terminal_velocity_amu, power_law_terminal_velocity_amu_f32

Gives the creeping terminal velocity in a power-law fluid (Acharya and others).

Call form: C<power_law_terminal_velocity_amu(diameter, rho_particle, rho_fluid, consistency, flow_index, g)>. The single precision call is C<power_law_terminal_velocity_amu_f32(...)>. Both return one Perl number.

Inputs:

Input C<diameter>: particle diameter (number, unit: m). Limits: It must be more than 0.

Input C<rho_particle>: particle density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<rho_fluid>: fluid density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<consistency>: consistency of the power-law fluid (number, unit: Pa s^n). Limits: It must be more than 0.

Input C<flow_index>: flow index n (number, unit: no unit). Limits: It must be from 0.1 to 1.

Input C<g>: gravity (number, unit: m/s^2). Limits: It must be more than 0.

Returns: a Perl number. Speed (m/s). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not valid. Correct the input value.

Error C<OutOfRange>: An input is outside the range of the method.

Error C<NoValue>: The result does not fit in the number type.

Example:

    use Math::RiceMath::FluidParticles qw(power_law_terminal_velocity_amu power_law_terminal_velocity_amu_f32);
    printf "%.6g\n", power_law_terminal_velocity_amu(0.001, 2500, 1000, 1, 0.8, 9.81);
    printf "%.6g\n", power_law_terminal_velocity_amu_f32(0.001, 2500, 1000, 1, 0.8, 9.81);

=head2 power_law_terminal_velocity_kmy, power_law_terminal_velocity_kmy_f32

Gives the creeping terminal velocity in a power-law fluid (Kawase and Moo-Young).

Call form: C<power_law_terminal_velocity_kmy(diameter, rho_particle, rho_fluid, consistency, flow_index, g)>. The single precision call is C<power_law_terminal_velocity_kmy_f32(...)>. Both return one Perl number.

Inputs:

Input C<diameter>: particle diameter (number, unit: m). Limits: It must be more than 0.

Input C<rho_particle>: particle density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<rho_fluid>: fluid density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<consistency>: consistency of the power-law fluid (number, unit: Pa s^n). Limits: It must be more than 0.

Input C<flow_index>: flow index n (number, unit: no unit). Limits: It must be from 0.1 to 1.

Input C<g>: gravity (number, unit: m/s^2). Limits: It must be more than 0.

Returns: a Perl number. Speed (m/s). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not valid. Correct the input value.

Error C<OutOfRange>: An input is outside the range of the method.

Error C<NoValue>: The result does not fit in the number type.

Example:

    use Math::RiceMath::FluidParticles qw(power_law_terminal_velocity_kmy power_law_terminal_velocity_kmy_f32);
    printf "%.6g\n", power_law_terminal_velocity_kmy(0.001, 2500, 1000, 1, 0.8, 9.81);
    printf "%.6g\n", power_law_terminal_velocity_kmy_f32(0.001, 2500, 1000, 1, 0.8, 9.81);

=head2 gravity_yield_number, gravity_yield_number_f32

Gives the gravity yield number of a sphere. The two densities must differ.

Call form: C<gravity_yield_number(yield_stress, diameter, rho_particle, rho_fluid, g)>. The single precision call is C<gravity_yield_number_f32(...)>. Both return one Perl number.

Inputs:

Input C<yield_stress>: yield stress (number, unit: Pa). Limits: It must be at least 0.

Input C<diameter>: particle diameter (number, unit: m). Limits: It must be more than 0.

Input C<rho_particle>: particle density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<rho_fluid>: fluid density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<g>: gravity (number, unit: m/s^2). Limits: It must be more than 0.

Returns: a Perl number. No unit. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not valid. Correct the input value.

Error C<OutOfRange>: An input is outside the range of the method.

Error C<NoValue>: The result does not fit in the number type.

Example:

    use Math::RiceMath::FluidParticles qw(gravity_yield_number gravity_yield_number_f32);
    printf "%.6g\n", gravity_yield_number(5, 0.001, 2500, 1000, 9.81);
    printf "%.6g\n", gravity_yield_number_f32(5, 0.001, 2500, 1000, 9.81);

=head2 eotvos_number, eotvos_number_f32

Gives the Eotvos number.

Call form: C<eotvos_number(diameter, rho_particle, rho_fluid, surface_tension, g)>. The single precision call is C<eotvos_number_f32(...)>. Both return one Perl number.

Inputs:

Input C<diameter>: particle diameter (number, unit: m). Limits: It must be more than 0.

Input C<rho_particle>: particle density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<rho_fluid>: fluid density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<surface_tension>: surface tension (number, unit: N/m). Limits: It must be more than 0.

Input C<g>: gravity (number, unit: m/s^2). Limits: It must be more than 0.

Returns: a Perl number. No unit. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not valid. Correct the input value.

Error C<OutOfRange>: An input is outside the range of the method.

Error C<NoValue>: The result does not fit in the number type.

Example:

    use Math::RiceMath::FluidParticles qw(eotvos_number eotvos_number_f32);
    printf "%.6g\n", eotvos_number(0.001, 2500, 1000, 0.072, 9.81);
    printf "%.6g\n", eotvos_number_f32(0.001, 2500, 1000, 0.072, 9.81);

=head2 morton_number, morton_number_f32

Gives the Morton number.

Call form: C<morton_number(rho_particle, rho_fluid, mu, surface_tension, g)>. The single precision call is C<morton_number_f32(...)>. Both return one Perl number.

Inputs:

Input C<rho_particle>: particle density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<rho_fluid>: fluid density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<mu>: viscosity of the continuous phase (number, unit: Pa s). Limits: It must be more than 0.

Input C<surface_tension>: surface tension (number, unit: N/m). Limits: It must be more than 0.

Input C<g>: gravity (number, unit: m/s^2). Limits: It must be more than 0.

Returns: a Perl number. No unit. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not valid. Correct the input value.

Error C<OutOfRange>: An input is outside the range of the method.

Error C<NoValue>: The result does not fit in the number type.

Example:

    use Math::RiceMath::FluidParticles qw(morton_number morton_number_f32);
    printf "%.6g\n", morton_number(2500, 1000, 0.001, 0.072, 9.81);
    printf "%.6g\n", morton_number_f32(2500, 1000, 0.001, 0.072, 9.81);

=head2 mendelson_bubble_velocity, mendelson_bubble_velocity_f32

Gives the bubble rise velocity of Mendelson.

Call form: C<mendelson_bubble_velocity(diameter, rho_fluid, surface_tension, g)>. The single precision call is C<mendelson_bubble_velocity_f32(...)>. Both return one Perl number.

Inputs:

Input C<diameter>: particle diameter (number, unit: m). Limits: It must be more than 0.

Input C<rho_fluid>: fluid density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<surface_tension>: surface tension (number, unit: N/m). Limits: It must be more than 0.

Input C<g>: gravity (number, unit: m/s^2). Limits: It must be more than 0.

Returns: a Perl number. Speed (m/s). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not valid. Correct the input value.

Error C<OutOfRange>: An input is outside the range of the method.

Error C<NoValue>: The result does not fit in the number type.

Example:

    use Math::RiceMath::FluidParticles qw(mendelson_bubble_velocity mendelson_bubble_velocity_f32);
    printf "%.6g\n", mendelson_bubble_velocity(0.001, 1000, 0.072, 9.81);
    printf "%.6g\n", mendelson_bubble_velocity_f32(0.001, 1000, 0.072, 9.81);

=head2 davies_taylor_bubble_velocity, davies_taylor_bubble_velocity_f32

Gives the rise velocity of a spherical-cap bubble.

Call form: C<davies_taylor_bubble_velocity(curvature_radius, g)>. The single precision call is C<davies_taylor_bubble_velocity_f32(...)>. Both return one Perl number.

Inputs:

Input C<curvature_radius>: radius of curvature of the cap (number, unit: m). Limits: It must be more than 0.

Input C<g>: gravity (number, unit: m/s^2). Limits: It must be more than 0.

Returns: a Perl number. Speed (m/s). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not valid. Correct the input value.

Error C<OutOfRange>: An input is outside the range of the method.

Error C<NoValue>: The result does not fit in the number type.

Example:

    use Math::RiceMath::FluidParticles qw(davies_taylor_bubble_velocity davies_taylor_bubble_velocity_f32);
    printf "%.6g\n", davies_taylor_bubble_velocity(0.02, 9.81);
    printf "%.6g\n", davies_taylor_bubble_velocity_f32(0.02, 9.81);

=head2 bubble_drag_coefficient_tomiyama_clean, bubble_drag_coefficient_tomiyama_clean_f32

Gives the bubble drag coefficient of Tomiyama for a pure system.

Call form: C<bubble_drag_coefficient_tomiyama_clean(re, eotvos)>. The single precision call is C<bubble_drag_coefficient_tomiyama_clean_f32(...)>. Both return one Perl number.

Inputs:

Input C<re>: Reynolds number (number, unit: no unit). Limits: It must be more than 0.

Input C<eotvos>: Eotvos number (number, unit: no unit). Limits: It must be at least 0.

Returns: a Perl number. Dimensionless factor. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not valid. Correct the input value.

Error C<OutOfRange>: An input is outside the range of the method.

Error C<NoValue>: The result does not fit in the number type.

Example:

    use Math::RiceMath::FluidParticles qw(bubble_drag_coefficient_tomiyama_clean bubble_drag_coefficient_tomiyama_clean_f32);
    printf "%.6g\n", bubble_drag_coefficient_tomiyama_clean(100, 4);
    printf "%.6g\n", bubble_drag_coefficient_tomiyama_clean_f32(100, 4);

=head2 bubble_drag_coefficient_tomiyama_contaminated, bubble_drag_coefficient_tomiyama_contaminated_f32

Gives the bubble drag coefficient of Tomiyama for a contaminated system.

Call form: C<bubble_drag_coefficient_tomiyama_contaminated(re, eotvos)>. The single precision call is C<bubble_drag_coefficient_tomiyama_contaminated_f32(...)>. Both return one Perl number.

Inputs:

Input C<re>: Reynolds number (number, unit: no unit). Limits: It must be more than 0.

Input C<eotvos>: Eotvos number (number, unit: no unit). Limits: It must be at least 0.

Returns: a Perl number. Dimensionless factor. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not valid. Correct the input value.

Error C<OutOfRange>: An input is outside the range of the method.

Error C<NoValue>: The result does not fit in the number type.

Example:

    use Math::RiceMath::FluidParticles qw(bubble_drag_coefficient_tomiyama_contaminated bubble_drag_coefficient_tomiyama_contaminated_f32);
    printf "%.6g\n", bubble_drag_coefficient_tomiyama_contaminated(100, 4);
    printf "%.6g\n", bubble_drag_coefficient_tomiyama_contaminated_f32(100, 4);

=head2 distorted_drag_coefficient_ishii_zuber, distorted_drag_coefficient_ishii_zuber_f32

Gives the drag coefficient of a distorted bubble or drop (Ishii and Zuber).

Call form: C<distorted_drag_coefficient_ishii_zuber(eotvos)>. The single precision call is C<distorted_drag_coefficient_ishii_zuber_f32(...)>. Both return one Perl number.

Inputs:

Input C<eotvos>: Eotvos number (number, unit: no unit). Limits: It must be more than 0.

Returns: a Perl number. Dimensionless factor. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not valid. Correct the input value.

Error C<OutOfRange>: An input is outside the range of the method.

Error C<NoValue>: The result does not fit in the number type.

Example:

    use Math::RiceMath::FluidParticles qw(distorted_drag_coefficient_ishii_zuber distorted_drag_coefficient_ishii_zuber_f32);
    printf "%.6g\n", distorted_drag_coefficient_ishii_zuber(4);
    printf "%.6g\n", distorted_drag_coefficient_ishii_zuber_f32(4);

=head2 grace_terminal_velocity, grace_terminal_velocity_f32

Gives the terminal velocity of a bubble or drop by the correlation of Grace. It needs Mo < 1e-3, Eo < 40, H > 2 and Re > 0.1.

Call form: C<grace_terminal_velocity(diameter, rho_particle, rho_fluid, mu, surface_tension, g)>. The single precision call is C<grace_terminal_velocity_f32(...)>. Both return one Perl number.

Inputs:

Input C<diameter>: particle diameter (number, unit: m). Limits: It must be more than 0.

Input C<rho_particle>: particle density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<rho_fluid>: fluid density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<mu>: viscosity of the continuous phase (number, unit: Pa s). Limits: It must be more than 0.

Input C<surface_tension>: surface tension (number, unit: N/m). Limits: It must be more than 0.

Input C<g>: gravity (number, unit: m/s^2). Limits: It must be more than 0.

Returns: a Perl number. Speed (m/s). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not valid. Correct the input value.

Error C<OutOfRange>: An input is outside the range of the method.

Error C<NoValue>: The result does not fit in the number type.

Example:

    use Math::RiceMath::FluidParticles qw(grace_terminal_velocity grace_terminal_velocity_f32);
    printf "%.6g\n", grace_terminal_velocity(0.005, 1.2, 998, 0.001, 0.072, 9.81);
    printf "%.6g\n", grace_terminal_velocity_f32(0.005, 1.2, 998, 0.001, 0.072, 9.81);

=head2 random_bed_voidage_jeschar, random_bed_voidage_jeschar_f32

Gives the voidage of a random bed of spheres (Jeschar).

Call form: C<random_bed_voidage_jeschar(diameter_ratio)>. The single precision call is C<random_bed_voidage_jeschar_f32(...)>. Both return one Perl number.

Inputs:

Input C<diameter_ratio>: particle diameter over vessel diameter (number, unit: no unit). Limits: It must be more than 0 and at most 0.5.

Returns: a Perl number. Voidage (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not valid. Correct the input value.

Error C<OutOfRange>: An input is outside the range of the method.

Error C<NoValue>: The result does not fit in the number type.

Example:

    use Math::RiceMath::FluidParticles qw(random_bed_voidage_jeschar random_bed_voidage_jeschar_f32);
    printf "%.6g\n", random_bed_voidage_jeschar(0.1);
    printf "%.6g\n", random_bed_voidage_jeschar_f32(0.1);

=head2 random_bed_voidage_dixon, random_bed_voidage_dixon_f32

Gives the voidage of a random bed of spheres (Dixon).

Call form: C<random_bed_voidage_dixon(diameter_ratio)>. The single precision call is C<random_bed_voidage_dixon_f32(...)>. Both return one Perl number.

Inputs:

Input C<diameter_ratio>: particle diameter over vessel diameter (number, unit: no unit). Limits: It must be more than 0 and at most 0.5.

Returns: a Perl number. Voidage (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not valid. Correct the input value.

Error C<OutOfRange>: An input is outside the range of the method.

Error C<NoValue>: The result does not fit in the number type.

Example:

    use Math::RiceMath::FluidParticles qw(random_bed_voidage_dixon random_bed_voidage_dixon_f32);
    printf "%.6g\n", random_bed_voidage_dixon(0.1);
    printf "%.6g\n", random_bed_voidage_dixon_f32(0.1);

=head2 basset_history_force, basset_history_force_f32

Gives the Basset history force on a sphere from a list of past relative velocities.

Call form: C<basset_history_force(\@relative_velocity, dt, diameter, rho_fluid, mu)>. The single precision call is C<basset_history_force_f32(...)>. Both return one Perl number.

Inputs:

Input C<relative_velocity>: array reference with the relative velocity at each time step (number, unit: m/s). Limits: It must have at least one value, and each value must be finite.

Input C<dt>: time step (number, unit: s). Limits: It must be more than 0.

Input C<diameter>: particle diameter (number, unit: m). Limits: It must be more than 0.

Input C<rho_fluid>: fluid density (number, unit: kg/m^3). Limits: It must be more than 0.

Input C<mu>: fluid viscosity (number, unit: Pa s). Limits: It must be more than 0.

Returns: a Perl number. The history force (unit: N). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not valid. Correct the input value.

Error C<NoValue>: The result does not fit in the number type.

Example:

    use Math::RiceMath::FluidParticles qw(basset_history_force basset_history_force_f32);
    printf "%.6g\n", basset_history_force( [ 0.0, 0.01, 0.02 ], 0.01, 0.0001, 1000, 0.001 );
    printf "%.6g\n", basset_history_force_f32( [ 0.0, 0.01, 0.02 ], 0.01, 0.0001, 1000, 0.001 );

=head2 particle_trajectory_step, particle_trajectory_step_f32

Moves a sphere one time step in a plane. The state is C<[x, y, vx, vy]>.

Call form: C<particle_trajectory_step(\@state, diameter, rho_particle, rho_fluid, mu, g, \@fluid_velocity, dt, drag)>. The single precision call is C<particle_trajectory_step_f32(...)>. Both return an array reference with 4 numbers.

Inputs:

Input C<state>: array reference C<[x, y, vx, vy]> (unit: m and m/s). Limits: 4 finite values.

Input C<diameter>, C<rho_particle>, C<rho_fluid>, C<mu>, C<g>: sphere and fluid values in SI units. Limits: each must be more than 0.

Input C<fluid_velocity>: array reference with 2 numbers (unit: m/s).

Input C<dt>: time step (number, unit: s). Limits: It must be more than 0.

Input C<drag>: code reference. It takes the Reynolds number and returns the drag coefficient. An exception in it does not cross the C call; it is thrown again when the call returns.

Returns: an array reference C<[x, y, vx, vy]> after the step. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not valid. Correct the input value.

Error C<NoValue>: The result does not fit in the number type.

Example:

    use Math::RiceMath::FluidParticles qw(particle_trajectory_step);
    my $next = particle_trajectory_step( [ 0, 0, 0, 0 ], 0.0001, 2650, 1000, 0.001, 9.80665,
        [ 0, 0 ], 0.001, sub { 24 / $_[0] } );

=head2 almedeij_drag_coefficient, almedeij_drag_coefficient_f32

Gives the drag coefficient of a sphere with the fit of Almedeij.

Call form: C<almedeij_drag_coefficient(re)>. The single precision call is C<almedeij_drag_coefficient_f32(...)>. Both return one Perl number.

Inputs:

Input C<re>: the particle Reynolds number (number, unit: no unit). Limits: It must be finite, more than 0, and at most 1e6.

Returns: a Perl number. Drag coefficient Cd. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not valid. Correct the input value.

Error C<OutOfRange>: An input is outside the range of the method.

Error C<NoValue>: The result does not fit in the number type.

Example:

    use Math::RiceMath::FluidParticles qw(almedeij_drag_coefficient almedeij_drag_coefficient_f32);
    printf "%.6g\n", almedeij_drag_coefficient(100);
    printf "%.6g\n", almedeij_drag_coefficient_f32(100);

=head2 ceylan_drag_coefficient, ceylan_drag_coefficient_f32

Gives the drag coefficient of a sphere with the fit of Ceylan.

Call form: C<ceylan_drag_coefficient(re)>. The single precision call is C<ceylan_drag_coefficient_f32(...)>. Both return one Perl number.

Inputs:

Input C<re>: the particle Reynolds number (number, unit: no unit). Limits: It must be finite, at least 0.1, and at most 1e6.

Returns: a Perl number. Drag coefficient Cd. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not valid. Correct the input value.

Error C<OutOfRange>: An input is outside the range of the method.

Error C<NoValue>: The result does not fit in the number type.

Example:

    use Math::RiceMath::FluidParticles qw(ceylan_drag_coefficient ceylan_drag_coefficient_f32);
    printf "%.6g\n", ceylan_drag_coefficient(100);
    printf "%.6g\n", ceylan_drag_coefficient_f32(100);

=head2 engelund_hansen_drag_coefficient, engelund_hansen_drag_coefficient_f32

Gives the drag coefficient of a sphere with the form of Engelund and Hansen.

Call form: C<engelund_hansen_drag_coefficient(re)>. The single precision call is C<engelund_hansen_drag_coefficient_f32(...)>. Both return one Perl number.

Inputs:

Input C<re>: the particle Reynolds number (number, unit: no unit). Limits: It must be finite and more than 0.

Returns: a Perl number. Drag coefficient Cd. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not valid. Correct the input value.

Error C<OutOfRange>: An input is outside the range of the method.

Error C<NoValue>: The result does not fit in the number type.

Example:

    use Math::RiceMath::FluidParticles qw(engelund_hansen_drag_coefficient engelund_hansen_drag_coefficient_f32);
    printf "%.6g\n", engelund_hansen_drag_coefficient(100);
    printf "%.6g\n", engelund_hansen_drag_coefficient_f32(100);

=head2 graf_drag_coefficient, graf_drag_coefficient_f32

Gives the drag coefficient of a sphere with the form of Graf.

Call form: C<graf_drag_coefficient(re)>. The single precision call is C<graf_drag_coefficient_f32(...)>. Both return one Perl number.

Inputs:

Input C<re>: the particle Reynolds number (number, unit: no unit). Limits: It must be finite and more than 0.

Returns: a Perl number. Drag coefficient Cd. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not valid. Correct the input value.

Error C<OutOfRange>: An input is outside the range of the method.

Error C<NoValue>: The result does not fit in the number type.

Example:

    use Math::RiceMath::FluidParticles qw(graf_drag_coefficient graf_drag_coefficient_f32);
    printf "%.6g\n", graf_drag_coefficient(100);
    printf "%.6g\n", graf_drag_coefficient_f32(100);

=head2 mikhailov_freire_drag_coefficient, mikhailov_freire_drag_coefficient_f32

Gives the drag coefficient of a sphere with the fit of Mikhailov and Freire.

Call form: C<mikhailov_freire_drag_coefficient(re)>. The single precision call is C<mikhailov_freire_drag_coefficient_f32(...)>. Both return one Perl number.

Inputs:

Input C<re>: the particle Reynolds number (number, unit: no unit). Limits: It must be finite and more than 0.

Returns: a Perl number. Drag coefficient Cd. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not valid. Correct the input value.

Error C<OutOfRange>: An input is outside the range of the method.

Error C<NoValue>: The result does not fit in the number type.

Example:

    use Math::RiceMath::FluidParticles qw(mikhailov_freire_drag_coefficient mikhailov_freire_drag_coefficient_f32);
    printf "%.6g\n", mikhailov_freire_drag_coefficient(100);
    printf "%.6g\n", mikhailov_freire_drag_coefficient_f32(100);

=head2 wen_yu_voidage_inertial, wen_yu_voidage_inertial_f32

Gives the voidage of a bed at minimum fluidization in the inertial limit (Wen and Yu).

Call form: C<wen_yu_voidage_inertial(sphericity)>. The single precision call is C<wen_yu_voidage_inertial_f32(...)>. Both return one Perl number.

Inputs:

Input C<sphericity>: the sphericity of the particle (number, unit: no unit). Limits: It must be more than 0.0714 and at most 1.

Returns: a Perl number. Voidage (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not valid. Correct the input value.

Error C<OutOfRange>: An input is outside the range of the method.

Error C<NoValue>: The result does not fit in the number type.

Example:

    use Math::RiceMath::FluidParticles qw(wen_yu_voidage_inertial wen_yu_voidage_inertial_f32);
    printf "%.6g\n", wen_yu_voidage_inertial(0.8);
    printf "%.6g\n", wen_yu_voidage_inertial_f32(0.8);

=head2 wen_yu_voidage_viscous, wen_yu_voidage_viscous_f32

Gives the voidage of a bed at minimum fluidization in the viscous limit (Wen and Yu).

Call form: C<wen_yu_voidage_viscous(sphericity)>. The single precision call is C<wen_yu_voidage_viscous_f32(...)>. Both return one Perl number.

Inputs:

Input C<sphericity>: the sphericity of the particle (number, unit: no unit). Limits: It must be more than 0 and at most 1.

Returns: a Perl number. Voidage (no unit). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not valid. Correct the input value.

Error C<OutOfRange>: An input is outside the range of the method.

Error C<NoValue>: The result does not fit in the number type.

Example:

    use Math::RiceMath::FluidParticles qw(wen_yu_voidage_viscous wen_yu_voidage_viscous_f32);
    printf "%.6g\n", wen_yu_voidage_viscous(0.8);
    printf "%.6g\n", wen_yu_voidage_viscous_f32(0.8);

=head2 fluidized_bed_pressure_drop, fluidized_bed_pressure_drop_f32

Gives the pressure drop of a fluidized bed from the weight of the particles.

Call form: C<fluidized_bed_pressure_drop(height, voidage, rho_particle, rho_fluid, g)>. The single precision call is C<fluidized_bed_pressure_drop_f32(...)>. Both return one Perl number.

Inputs:

Input C<height>: height of the bed (number, unit: m). Limits: It must be finite and more than 0.

Input C<voidage>: voidage of the bed (number, unit: no unit). Limits: It must be finite and more than 0 and less than 1.

Input C<rho_particle>: density of the particle (number, unit: kg/m3). Limits: It must be finite and more than rho_fluid.

Input C<rho_fluid>: density of the fluid (number, unit: kg/m3). Limits: It must be finite and more than 0.

Input C<g>: gravity (number, unit: m/s2). Limits: It must be finite and more than 0.

Returns: a Perl number. Pressure drop (Pa). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not valid. Correct the input value.

Error C<OutOfRange>: An input is outside the range of the method.

Error C<NoValue>: The result does not fit in the number type.

Example:

    use Math::RiceMath::FluidParticles qw(fluidized_bed_pressure_drop fluidized_bed_pressure_drop_f32);
    printf "%.6g\n", fluidized_bed_pressure_drop(1, 0.5, 2500, 1000, 9.81);
    printf "%.6g\n", fluidized_bed_pressure_drop_f32(1, 0.5, 2500, 1000, 9.81);

=head2 bed_height_at_voidage, bed_height_at_voidage_f32

Gives the height of an expanded bed at a new voidage.

Call form: C<bed_height_at_voidage(height0, voidage0, voidage)>. The single precision call is C<bed_height_at_voidage_f32(...)>. Both return one Perl number.

Inputs:

Input C<height0>: height of the bed at the start (number, unit: m). Limits: It must be finite and more than 0.

Input C<voidage0>: voidage of the bed at the start (number, unit: no unit). Limits: It must be finite and more than 0 and less than 1.

Input C<voidage>: voidage of the bed (number, unit: no unit). Limits: It must be finite and more than 0 and less than 1.

Returns: a Perl number. Bed height (m). The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not valid. Correct the input value.

Error C<OutOfRange>: An input is outside the range of the method.

Error C<NoValue>: The result does not fit in the number type.

Example:

    use Math::RiceMath::FluidParticles qw(bed_height_at_voidage bed_height_at_voidage_f32);
    printf "%.6g\n", bed_height_at_voidage(1, 0.4, 0.5);
    printf "%.6g\n", bed_height_at_voidage_f32(1, 0.4, 0.5);

=head2 richardson_minimum_fluidization_reynolds, richardson_minimum_fluidization_reynolds_f32

Gives the Reynolds number at minimum fluidization with the fit of Richardson.

Call form: C<richardson_minimum_fluidization_reynolds(ar)>. The single precision call is C<richardson_minimum_fluidization_reynolds_f32(...)>. Both return one Perl number.

Inputs:

Input C<ar>: the Archimedes number (number, unit: no unit). Limits: It must be finite and 0 or more.

Returns: a Perl number. Minimum-fluidization Re. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not valid. Correct the input value.

Error C<OutOfRange>: An input is outside the range of the method.

Error C<NoValue>: The result does not fit in the number type.

Example:

    use Math::RiceMath::FluidParticles qw(richardson_minimum_fluidization_reynolds richardson_minimum_fluidization_reynolds_f32);
    printf "%.6g\n", richardson_minimum_fluidization_reynolds(100000);
    printf "%.6g\n", richardson_minimum_fluidization_reynolds_f32(100000);

=head2 saxena_vogel_minimum_fluidization_reynolds, saxena_vogel_minimum_fluidization_reynolds_f32

Gives the Reynolds number at minimum fluidization with the fit of Saxena and Vogel.

Call form: C<saxena_vogel_minimum_fluidization_reynolds(ar)>. The single precision call is C<saxena_vogel_minimum_fluidization_reynolds_f32(...)>. Both return one Perl number.

Inputs:

Input C<ar>: the Archimedes number (number, unit: no unit). Limits: It must be finite and 0 or more.

Returns: a Perl number. Minimum-fluidization Re. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not valid. Correct the input value.

Error C<OutOfRange>: An input is outside the range of the method.

Error C<NoValue>: The result does not fit in the number type.

Example:

    use Math::RiceMath::FluidParticles qw(saxena_vogel_minimum_fluidization_reynolds saxena_vogel_minimum_fluidization_reynolds_f32);
    printf "%.6g\n", saxena_vogel_minimum_fluidization_reynolds(100000);
    printf "%.6g\n", saxena_vogel_minimum_fluidization_reynolds_f32(100000);

=head2 babu_minimum_fluidization_reynolds, babu_minimum_fluidization_reynolds_f32

Gives the Reynolds number at minimum fluidization with the fit of Babu.

Call form: C<babu_minimum_fluidization_reynolds(ar)>. The single precision call is C<babu_minimum_fluidization_reynolds_f32(...)>. Both return one Perl number.

Inputs:

Input C<ar>: the Archimedes number (number, unit: no unit). Limits: It must be finite and 0 or more.

Returns: a Perl number. Minimum-fluidization Re. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not valid. Correct the input value.

Error C<OutOfRange>: An input is outside the range of the method.

Error C<NoValue>: The result does not fit in the number type.

Example:

    use Math::RiceMath::FluidParticles qw(babu_minimum_fluidization_reynolds babu_minimum_fluidization_reynolds_f32);
    printf "%.6g\n", babu_minimum_fluidization_reynolds(100000);
    printf "%.6g\n", babu_minimum_fluidization_reynolds_f32(100000);

=head2 thonglimp_minimum_fluidization_reynolds, thonglimp_minimum_fluidization_reynolds_f32

Gives the Reynolds number at minimum fluidization with the fit of Thonglimp.

Call form: C<thonglimp_minimum_fluidization_reynolds(ar)>. The single precision call is C<thonglimp_minimum_fluidization_reynolds_f32(...)>. Both return one Perl number.

Inputs:

Input C<ar>: the Archimedes number (number, unit: no unit). Limits: It must be finite and 0 or more.

Returns: a Perl number. Minimum-fluidization Re. The C<_f32> form gives the f32 result.

Errors thrown:

Error C<InvalidInput>: An input is not valid. Correct the input value.

Error C<OutOfRange>: An input is outside the range of the method.

Error C<NoValue>: The result does not fit in the number type.

Example:

    use Math::RiceMath::FluidParticles qw(thonglimp_minimum_fluidization_reynolds thonglimp_minimum_fluidization_reynolds_f32);
    printf "%.6g\n", thonglimp_minimum_fluidization_reynolds(100000);
    printf "%.6g\n", thonglimp_minimum_fluidization_reynolds_f32(100000);

=head1 ERRORS

A failure in the C library throws an object. Catch it with C<eval>. Save C<$@> at once. Then
test it with C<ref> and C<isa>.

The classes are below C<Math::RiceMath::FluidParticles::Error::>:

=over 4

=item C<InvalidInput>

An input is not finite or not allowed.

=item C<OutOfRange>

An input is outside the range where the method is valid.

=item C<NoValue>

The result cannot be shown in the number type, for example when it is too large.

=item C<NoConvergence>

The solver did not find an answer.

=item C<NullPointer>, C<Panic>, C<UnknownError>

Internal failures. You should not see them.

=item C<LibraryNotFound>

The C library is not found. Install it, or set C<RICEMATH_FLUID_PARTICLES_LIB>.

=back

The object has these methods: C<status>, C<kind>, C<kind_name>, C<field>, C<reason> and
C<position>. It also has C<expected>, C<found>, C<index>, C<expected_value> and
C<found_value>. These five are C<undef> unless the library sets them. The object turns into its
message when you print it. See L<Math::RiceMath::FluidParticles::Error>.

A wrong argument count or an unknown law name throws an ordinary Perl exception (a string), not
an error object.

=head1 NUMBER TYPES AND ACCURACY

The unsuffixed name computes in C C<double> (f64). Its result is a Perl number. The C<_f32>
name rounds each input to C C<float>, computes in f32 and returns the f32 result as a Perl
number. The f32 result has about 7 correct digits. Perl numbers are doubles, so an f32 result is
exact as a double. It is only as close to the true value as f32 allows.

The module contains no formulas. It calls the C library, which is built from the Rust core. So
the Perl numbers have the same bits as the Rust numbers. The core was compared with reference
values from an independent high-precision calculation.

=head1 SEE ALSO

L<Math::RiceMath::FluidParticles::Error>, L<Math::RiceMath::FluidParticles::FFI>,
L<Math::RiceMath>

L<https://github.com/ricemath/ricemath-fluid-particles/blob/HEAD/docs/perl.md>

L<https://ricemath.com/>

=head1 SUPPORT

Report a problem on the issues page:
L<https://github.com/ricemath/ricemath-fluid-particles/issues>

Read this documentation at L<https://metacpan.org/pod/Math::RiceMath::FluidParticles>.

=head1 AUTHOR

Kevin J. Rice <info@ricemath.com>

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice. This library is licensed under MIT OR Apache-2.0.

L<https://justanyone.com>

=cut
