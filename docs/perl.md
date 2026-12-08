# Perl binding

## Status

`Math::RiceMath::FluidParticles` is a source distribution in `perl/`, version
0.1.1. It is not on CPAN. It binds 49 functions, each in double precision and
single precision, with fixture replay against the Rust core.

## Why this route

FFI::Platypus calls the shared C library in `capi/`. The binding contains no
replacement formulas. FFI::Platypus 2.00 or later is the only runtime dependency;
Test2::V0 is needed for tests. Perl 5.20 or later is required. Building the C
library needs Rust and Cargo; using an existing shared library does not.

## Setup

From the repository root, with FFI::Platypus and Test2::V0 available to Perl:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-fluid-particles-capi
perl -Iperl/lib perl/examples/example.pl
```

The default library path is `target/release/libricemath_fluid_particles_capi.so`
on Linux, or the `.dylib` file on macOS. To use another library, set
`RICEMATH_FLUID_PARTICLES_LIB` to its full path before the first call. A missing
or nonexistent override falls back to the checkout library if it exists. For
Windows, supply a compatible DLL explicitly through this variable.

For a local Perl installation, run `perl Makefile.PL`, `make`, and `make install`
inside `perl/`, choosing an installation prefix as needed. The Perl distribution
does not bundle the C library. Set its full path when using an installed binding.
The distribution is built with `make dist`; nothing is uploaded by these steps.

## API

Nothing is exported by default. Import selected functions with
`use Math::RiceMath::FluidParticles qw(stokes_drag_coefficient);`, or call them
with their full package names. Each call returns one Perl number. The unsuffixed
name computes with C `double` (f64); its `_f32` twin rounds inputs to C `float`,
computes in f32, and returns that result as a Perl number. The table lists every
export with its arguments in order. All inputs of one call use consistent units;
SI units are shown below. Re, Ar, Cd, voidage, sphericity, exponents and factors
have no unit. `mu` and `mu_particle` are dynamic viscosities (Pa s), densities are
kg/m³, diameters and lengths are m, and `g` is m/s².

| Functions (f64 and f32) | Arguments | Result |
|---|---|---|
| `stokes_drag_coefficient`, `stokes_drag_coefficient_f32` | `(re)` | Drag coefficient Cd |
| `oseen_drag_coefficient`, `oseen_drag_coefficient_f32` | `(re)` | Drag coefficient Cd |
| `schiller_naumann_drag_coefficient`, `schiller_naumann_drag_coefficient_f32` | `(re)` | Drag coefficient Cd |
| `clift_gauvin_drag_coefficient`, `clift_gauvin_drag_coefficient_f32` | `(re)` | Drag coefficient Cd |
| `haider_levenspiel_drag_coefficient`, `haider_levenspiel_drag_coefficient_f32` | `(re)` | Drag coefficient Cd |
| `morrison_drag_coefficient`, `morrison_drag_coefficient_f32` | `(re)` | Drag coefficient Cd |
| `cheng_drag_coefficient`, `cheng_drag_coefficient_f32` | `(re)` | Drag coefficient Cd |
| `khan_richardson_drag_coefficient`, `khan_richardson_drag_coefficient_f32` | `(re)` | Drag coefficient Cd |
| `swamee_ojha_drag_coefficient`, `swamee_ojha_drag_coefficient_f32` | `(re)` | Drag coefficient Cd |
| `rouse_drag_coefficient`, `rouse_drag_coefficient_f32` | `(re)` | Drag coefficient Cd |
| `ergun_minimum_fluidization_reynolds`, `ergun_minimum_fluidization_reynolds_f32` | `(ar, voidage, sphericity)` | Minimum-fluidization Re |
| `wen_yu_minimum_fluidization_reynolds`, `wen_yu_minimum_fluidization_reynolds_f32` | `(ar)` | Minimum-fluidization Re |
| `chitester_minimum_fluidization_reynolds`, `chitester_minimum_fluidization_reynolds_f32` | `(ar)` | Minimum-fluidization Re |
| `grace_minimum_fluidization_reynolds`, `grace_minimum_fluidization_reynolds_f32` | `(ar)` | Minimum-fluidization Re |
| `richardson_zaki_exponent`, `richardson_zaki_exponent_f32` | `(re, wall_ratio)` | Hindered-settling exponent n |
| `garside_al_dibouni_exponent`, `garside_al_dibouni_exponent_f32` | `(re)` | Hindered-settling exponent n |
| `rowe_exponent`, `rowe_exponent_f32` | `(re)` | Hindered-settling exponent n |
| `hindered_settling_velocity`, `hindered_settling_velocity_f32` | `(v_terminal, voidage, n)` | Velocity (m/s) |
| `expanded_bed_voidage`, `expanded_bed_voidage_f32` | `(velocity, v_terminal, n)` | Voidage |
| `francis_wall_factor`, `francis_wall_factor_f32` | `(wall_ratio)` | Dimensionless factor |
| `haberman_sayre_wall_factor`, `haberman_sayre_wall_factor_f32` | `(wall_ratio)` | Dimensionless factor |
| `munroe_wall_factor`, `munroe_wall_factor_f32` | `(wall_ratio)` | Dimensionless factor |
| `di_felice_wall_factor`, `di_felice_wall_factor_f32` | `(re, wall_ratio)` | Dimensionless factor |
| `particle_reynolds_number`, `particle_reynolds_number_f32` | `(velocity, diameter, rho_fluid, mu)` | Particle Re |
| `packed_bed_reynolds_number`, `packed_bed_reynolds_number_f32` | `(velocity, diameter, rho_fluid, mu, voidage)` | Packed-bed Re |
| `archimedes_number`, `archimedes_number_f32` | `(diameter, rho_particle, rho_fluid, mu, g)` | Ar |
| `dimensionless_diameter`, `dimensionless_diameter_f32` | `(diameter, rho_particle, rho_fluid, mu, g)` | Dimensionless diameter |
| `dimensionless_velocity`, `dimensionless_velocity_f32` | `(velocity, rho_particle, rho_fluid, mu, g)` | Dimensionless velocity |
| `stokes_number`, `stokes_number_f32` | `(velocity, diameter, rho_particle, mu, length)` | Stokes number |
| `ferguson_church_dimensionless_velocity`, `ferguson_church_dimensionless_velocity_f32` | `(d_star, c1, c2)` | Dimensionless settling velocity |
| `ergun_pressure_gradient`, `ergun_pressure_gradient_f32` | `(diameter, voidage, velocity, rho_fluid, mu)` | Pressure gradient (Pa/m) |
| `kta_pressure_gradient`, `kta_pressure_gradient_f32` | `(diameter, voidage, velocity, rho_fluid, mu)` | Pressure gradient (Pa/m) |
| `kozeny_carman_pressure_gradient`, `kozeny_carman_pressure_gradient_f32` | `(diameter, voidage, velocity, rho_fluid, mu)` | Pressure gradient (Pa/m) |
| `ergun_superficial_velocity`, `ergun_superficial_velocity_f32` | `(diameter, voidage, gradient, rho_fluid, mu)` | Velocity (m/s) |
| `stokes_terminal_velocity`, `stokes_terminal_velocity_f32` | `(diameter, rho_particle, rho_fluid, mu, g)` | Velocity (m/s) |
| `hadamard_rybczynski_factor`, `hadamard_rybczynski_factor_f32` | `(viscosity_ratio)` | Dimensionless factor |
| `hadamard_rybczynski_drag_coefficient`, `hadamard_rybczynski_drag_coefficient_f32` | `(re, viscosity_ratio)` | Drag coefficient Cd |
| `hadamard_rybczynski_terminal_velocity`, `hadamard_rybczynski_terminal_velocity_f32` | `(diameter, rho_particle, rho_fluid, mu, mu_particle, g)` | Velocity (m/s) |
| `haider_levenspiel_shape_drag_coefficient`, `haider_levenspiel_shape_drag_coefficient_f32` | `(re, sphericity)` | Drag coefficient Cd |
| `ganser_drag_coefficient`, `ganser_drag_coefficient_f32` | `(re, sphericity)` | Drag coefficient Cd |
| `holzer_sommerfeld_drag_coefficient`, `holzer_sommerfeld_drag_coefficient_f32` | `(re, sphericity, crosswise_sphericity)` | Drag coefficient Cd |
| `tran_cong_drag_coefficient`, `tran_cong_drag_coefficient_f32` | `(re, diameter_ratio, circularity)` | Drag coefficient Cd |
| `stokes_relaxation_time`, `stokes_relaxation_time_f32` | `(diameter, rho_particle, mu)` | Relaxation time (s) |
| `stokes_transient_velocity`, `stokes_transient_velocity_f32` | `(time, tau, v0, v_terminal)` | Velocity (m/s) |
| `stokes_transient_distance`, `stokes_transient_distance_f32` | `(time, tau, v0, v_terminal)` | Distance (m) |
| `drag_coefficient`, `drag_coefficient_f32` | `(law, re)` | Drag coefficient Cd |
| `settling_velocity`, `settling_velocity_f32` | `(law, diameter, rho_particle, rho_fluid, mu, g)` | Velocity (m/s) |
| `terminal_reynolds_number`, `terminal_reynolds_number_f32` | `(ar, re_max, drag)` | Terminal Re |
| `terminal_velocity`, `terminal_velocity_f32` | `(diameter, rho_particle, rho_fluid, mu, g, re_max, drag)` | Velocity (m/s) |

The `law` argument is a name, an integer code from 0 to 11, or an array reference
`[name, sphericity]`. Codes in order are `stokes`, `oseen`, `schiller_naumann`,
`clift_gauvin`, `haider_levenspiel`, `morrison`, `cheng`, `khan_richardson`,
`swamee_ojha`, `rouse`, `haider_levenspiel_shape`, and `ganser`. Supply sphericity
for the last two, for example `['ganser', 0.8]`.

The last argument `drag` of the two terminal solver functions is a Perl code
reference: it takes Re and returns Cd. For example,
`terminal_reynolds_number(1, 1, sub { stokes_drag_coefficient($_[0]) })`.
The callback must be valid over the bracket up to `re_max`. A callback exception
is caught at the FFI boundary, then rethrown unchanged after the C call returns.
For f32 solves, use an f32 drag function if you need f32 callback arithmetic.

Inputs must be finite and satisfy the correlation's domain and range. The
binding follows the core checks and does not extrapolate. See the
[C API](c-api.md) and function specifications in `spec/` for those limits.

## Errors

C failures throw an object derived from
`Math::RiceMath::FluidParticles::Error`. Catch it with `eval`, save `$@`
immediately, then use `ref` and `->isa` as in the example. Subclasses are
`InvalidInput`, `OutOfRange`, `NoValue`, `NoConvergence`, `NullPointer`, `Panic`,
`UnknownError`, and `LibraryNotFound`, under that error package.

For C failures, accessors are `status` (encoded C status), `kind`, `kind_name`,
`field`, `reason`, and `position` (zero-based C argument position, or -1).
Optional detail fields `expected`, `found`, `index`, `expected_value`, and
`found_value` are undef unless the C detail marks them present. Stringifying
an error produces its message. `LibraryNotFound` provides `kind_name` and
`reason`; it has no C status. Each call owns its error detail; no shared last
error is stored. Wrong argument counts and invalid law names throw ordinary
Perl exceptions, so do not assume every caught exception is an error object.

## Lint and tests

Run `nice -n 10 tools/gate.sh` from the repository root. The gate builds the C
library, checks every Perl source with `perl -c`, checks module POD with
`podchecker -warnings -warnings`, runs perlcritic at severity 3 with
`perl/.perlcriticrc`, and compares perltidy output using `perl/.perltidyrc`.
A necessary lint exception uses the named policy and reason syntax
`## no critic (Policy::Name) -- reason` on the smallest applicable scope.

The prove step runs every test under `perl/t/` with `-I perl/lib`. The gate
creates Rust fixture results and supplies `RICEMATH_FLUID_PARTICLES_LIB` and
`RICEMATH_FLUID_PARTICLES_RESULTS` for replay. It skips binding tests with a
reason if FFI::Platypus or Test2::V0 is missing. For just the documentation and
distribution checks after building the shared library:

```sh
prove -I perl/lib perl/t/20-docs.t perl/t/21-dist.t
```

`20-docs.t` compares this document's Perl block with the script, checks every
output line with a numbered diagnostic, and checks every export name.
`21-dist.t` copies `perl/` to a temporary directory outside the checkout and runs
`perl Makefile.PL`, `make distcheck`, and `make dist`. It checks the archive for
the example and both tests. It skips with a reason when make is unavailable.
All build products stay in that temporary directory, which is cleaned on exit.

## Example

Run `perl -Iperl/lib perl/examples/example.pl` from the repository root.
The example uses consistent SI units, prints five typical results from different
modules, and catches one range error. The source is checked against this block:

```perl
#!/usr/bin/perl
use strict;
use warnings;

use Math::RiceMath::FluidParticles qw(
    particle_reynolds_number stokes_drag_coefficient settling_velocity
    ergun_pressure_gradient wen_yu_minimum_fluidization_reynolds_f32
);

printf "Particle Reynolds number: %.6f\n", particle_reynolds_number( 0.01, 0.0001, 1000, 0.001 );
printf "Stokes drag coefficient: %.6f\n",  stokes_drag_coefficient(0.25);
printf "Settling velocity (m/s): %.6f\n",
    settling_velocity( 'schiller_naumann', 0.0001, 2650, 1000, 0.001, 9.80665 );
printf "Ergun pressure gradient (Pa/m): %.6f\n",
    ergun_pressure_gradient( 0.001, 0.4, 0.01, 1000, 0.001 );
printf "Wen-Yu minimum fluidization Re (f32): %.6f\n",
    wen_yu_minimum_fluidization_reynolds_f32(1000);

my $unexpected = eval { stokes_drag_coefficient(10) };
my $error      = $@;
if (  !defined $unexpected
    && ref $error
    && $error->isa('Math::RiceMath::FluidParticles::Error::OutOfRange') )
{
    printf "Caught error: %s (%s)\n", $error->kind_name, $error->field;
}
else {
    die "Expected an OutOfRange error\n";
}
```

<!-- expected output of perl/examples/example.pl -->
```text
Particle Reynolds number: 1.000000
Stokes drag coefficient: 96.000000
Settling velocity (m/s): 0.007967
Ergun pressure gradient (Pa/m): 10078.125000
Wen-Yu minimum fluidization Re (f32): 0.600000
Caught error: out_of_range (re)
```
