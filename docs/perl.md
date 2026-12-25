# Math::RiceMath::FluidParticles, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-particles/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-particles/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-particles/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-particles/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-particles/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-particles/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-particles/blob/main/cobol/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-particles/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-particles/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#vb)

This library calculates how small particles move through a fluid. A fluid is a gas or a liquid. For example, you can ask how fast a grain of sand sinks in a river. You can also ask how much pressure you lose when water flows through a tube that is full of gravel. Engineers, scientists and students use it to size filters, settling tanks and fluidized beds. You give it sizes, densities and fluid properties in SI units (metres, kilograms, seconds). It gives you a number back, or an error that says what is wrong with your input. It never guesses outside the range where a published method is valid.

This page is for Perl. The module `Math::RiceMath::FluidParticles` has 49 functions. Each function has a double precision form (f64) and a single precision form (f32). The f32 form has the suffix `_f32`.

## Install

Install the prebuilt C library from the [project releases](https://github.com/ricemath/ricemath-fluid-particles/releases), or install it on your system. Set `RICEMATH_FLUID_PARTICLES_LIB` to its full path when it is not in the default location.

Install the Perl module from [MetaCPAN](https://metacpan.org/pod/Math::RiceMath::FluidParticles):

```sh
cpanm Math::RiceMath::FluidParticles
```

Build the C library from source only if you do not use a prebuilt or system library. The next steps use Rust and Cargo.

- **Supported versions:** Perl 5.20 or later. The module is version 0.1.2.
- **Platforms:** Linux and macOS. On Windows, you must supply a compatible DLL yourself (see below).
- **Needs:** the Perl module `FFI::Platypus` 2.00 or later. Tests also need `Test2::V0`. Building the C library from source needs Rust and Cargo.

From the repository root, build the C library and run the example:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-fluid-particles-capi
perl -Iperl/lib perl/examples/example.pl
```

The module looks for `target/release/libricemath_fluid_particles_capi.so` (Linux) or the `.dylib` file (macOS) in the checkout. To use another library, set `RICEMATH_FLUID_PARTICLES_LIB` to its full path before the first call. If that path does not exist, the module uses the library of the checkout, if it exists.

To install the module on your machine, run `perl Makefile.PL`, `make` and `make install` in the `perl/` folder. Choose a prefix if you need one. The installed module does not contain the C library, so set the full path of the library in `RICEMATH_FLUID_PARTICLES_LIB`. The command `make dist` makes an archive. It uploads nothing.

**Import line.** Nothing is exported by default. Import the functions that you need:

```text
use Math::RiceMath::FluidParticles qw(stokes_drag_coefficient);
```

You can also call a function with its full package name, for example `Math::RiceMath::FluidParticles::stokes_drag_coefficient(0.1)`.

## Quick start

This program prints five results and catches one error. It is the file `perl/examples/example.pl`.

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

This second program shows the error object in full. The input `10` is too large for the Stokes law.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidParticles qw(stokes_drag_coefficient);

my $value = eval { stokes_drag_coefficient(10) };
my $error = $@;
if ( ref $error && $error->isa('Math::RiceMath::FluidParticles::Error') ) {
    print 'class: ',     ref $error,        "\n";
    print 'kind_name: ', $error->kind_name, "\n";
    print 'field: ',     $error->field,     "\n";
    print 'position: ',  $error->position,  "\n";
    print 'reason: ',    $error->reason,    "\n";
    print "message: $error\n";
}
```

```text
class: Math::RiceMath::FluidParticles::Error::OutOfRange
kind_name: out_of_range
field: re
position: 0
reason: above the upper end of the stated range of the correlation
message: out_of_range: re: above the upper end of the stated range of the correlation
```

## Functions

Use SI units in all inputs: metres, kilograms, seconds and pascals. Inputs must be finite and inside the range of the method. The functions never extrapolate. The unsuffixed name uses C `double`. The `_f32` name rounds the inputs to C `float`, computes in f32 and returns the result as a Perl number.

| Function | Arguments | Result |
|---|---|---|
| [`stokes_drag_coefficient`](#stokes_drag_coefficient), `stokes_drag_coefficient_f32` | `(re)` | Drag coefficient Cd |
| [`oseen_drag_coefficient`](#oseen_drag_coefficient), `oseen_drag_coefficient_f32` | `(re)` | Drag coefficient Cd |
| [`schiller_naumann_drag_coefficient`](#schiller_naumann_drag_coefficient), `schiller_naumann_drag_coefficient_f32` | `(re)` | Drag coefficient Cd |
| [`clift_gauvin_drag_coefficient`](#clift_gauvin_drag_coefficient), `clift_gauvin_drag_coefficient_f32` | `(re)` | Drag coefficient Cd |
| [`haider_levenspiel_drag_coefficient`](#haider_levenspiel_drag_coefficient), `haider_levenspiel_drag_coefficient_f32` | `(re)` | Drag coefficient Cd |
| [`morrison_drag_coefficient`](#morrison_drag_coefficient), `morrison_drag_coefficient_f32` | `(re)` | Drag coefficient Cd |
| [`cheng_drag_coefficient`](#cheng_drag_coefficient), `cheng_drag_coefficient_f32` | `(re)` | Drag coefficient Cd |
| [`khan_richardson_drag_coefficient`](#khan_richardson_drag_coefficient), `khan_richardson_drag_coefficient_f32` | `(re)` | Drag coefficient Cd |
| [`swamee_ojha_drag_coefficient`](#swamee_ojha_drag_coefficient), `swamee_ojha_drag_coefficient_f32` | `(re)` | Drag coefficient Cd |
| [`rouse_drag_coefficient`](#rouse_drag_coefficient), `rouse_drag_coefficient_f32` | `(re)` | Drag coefficient Cd |
| [`ergun_minimum_fluidization_reynolds`](#ergun_minimum_fluidization_reynolds), `ergun_minimum_fluidization_reynolds_f32` | `(ar, voidage, sphericity)` | Minimum-fluidization Re |
| [`wen_yu_minimum_fluidization_reynolds`](#wen_yu_minimum_fluidization_reynolds), `wen_yu_minimum_fluidization_reynolds_f32` | `(ar)` | Minimum-fluidization Re |
| [`chitester_minimum_fluidization_reynolds`](#chitester_minimum_fluidization_reynolds), `chitester_minimum_fluidization_reynolds_f32` | `(ar)` | Minimum-fluidization Re |
| [`grace_minimum_fluidization_reynolds`](#grace_minimum_fluidization_reynolds), `grace_minimum_fluidization_reynolds_f32` | `(ar)` | Minimum-fluidization Re |
| [`richardson_zaki_exponent`](#richardson_zaki_exponent), `richardson_zaki_exponent_f32` | `(re, wall_ratio)` | Hindered-settling exponent n |
| [`garside_al_dibouni_exponent`](#garside_al_dibouni_exponent), `garside_al_dibouni_exponent_f32` | `(re)` | Hindered-settling exponent n |
| [`rowe_exponent`](#rowe_exponent), `rowe_exponent_f32` | `(re)` | Hindered-settling exponent n |
| [`hindered_settling_velocity`](#hindered_settling_velocity), `hindered_settling_velocity_f32` | `(v_terminal, voidage, n)` | Velocity (m/s) |
| [`expanded_bed_voidage`](#expanded_bed_voidage), `expanded_bed_voidage_f32` | `(velocity, v_terminal, n)` | Voidage |
| [`francis_wall_factor`](#francis_wall_factor), `francis_wall_factor_f32` | `(wall_ratio)` | Dimensionless factor |
| [`haberman_sayre_wall_factor`](#haberman_sayre_wall_factor), `haberman_sayre_wall_factor_f32` | `(wall_ratio)` | Dimensionless factor |
| [`munroe_wall_factor`](#munroe_wall_factor), `munroe_wall_factor_f32` | `(wall_ratio)` | Dimensionless factor |
| [`di_felice_wall_factor`](#di_felice_wall_factor), `di_felice_wall_factor_f32` | `(re, wall_ratio)` | Dimensionless factor |
| [`particle_reynolds_number`](#particle_reynolds_number), `particle_reynolds_number_f32` | `(velocity, diameter, rho_fluid, mu)` | Particle Re |
| [`packed_bed_reynolds_number`](#packed_bed_reynolds_number), `packed_bed_reynolds_number_f32` | `(velocity, diameter, rho_fluid, mu, voidage)` | Packed-bed Re |
| [`archimedes_number`](#archimedes_number), `archimedes_number_f32` | `(diameter, rho_particle, rho_fluid, mu, g)` | Ar |
| [`dimensionless_diameter`](#dimensionless_diameter), `dimensionless_diameter_f32` | `(diameter, rho_particle, rho_fluid, mu, g)` | Dimensionless diameter |
| [`dimensionless_velocity`](#dimensionless_velocity), `dimensionless_velocity_f32` | `(velocity, rho_particle, rho_fluid, mu, g)` | Dimensionless velocity |
| [`stokes_number`](#stokes_number), `stokes_number_f32` | `(velocity, diameter, rho_particle, mu, length)` | Stokes number |
| [`ferguson_church_dimensionless_velocity`](#ferguson_church_dimensionless_velocity), `ferguson_church_dimensionless_velocity_f32` | `(d_star, c1, c2)` | Dimensionless settling velocity |
| [`ergun_pressure_gradient`](#ergun_pressure_gradient), `ergun_pressure_gradient_f32` | `(diameter, voidage, velocity, rho_fluid, mu)` | Pressure gradient (Pa/m) |
| [`kta_pressure_gradient`](#kta_pressure_gradient), `kta_pressure_gradient_f32` | `(diameter, voidage, velocity, rho_fluid, mu)` | Pressure gradient (Pa/m) |
| [`kozeny_carman_pressure_gradient`](#kozeny_carman_pressure_gradient), `kozeny_carman_pressure_gradient_f32` | `(diameter, voidage, velocity, rho_fluid, mu)` | Pressure gradient (Pa/m) |
| [`ergun_superficial_velocity`](#ergun_superficial_velocity), `ergun_superficial_velocity_f32` | `(diameter, voidage, gradient, rho_fluid, mu)` | Velocity (m/s) |
| [`stokes_terminal_velocity`](#stokes_terminal_velocity), `stokes_terminal_velocity_f32` | `(diameter, rho_particle, rho_fluid, mu, g)` | Velocity (m/s) |
| [`hadamard_rybczynski_factor`](#hadamard_rybczynski_factor), `hadamard_rybczynski_factor_f32` | `(viscosity_ratio)` | Dimensionless factor |
| [`hadamard_rybczynski_drag_coefficient`](#hadamard_rybczynski_drag_coefficient), `hadamard_rybczynski_drag_coefficient_f32` | `(re, viscosity_ratio)` | Drag coefficient Cd |
| [`hadamard_rybczynski_terminal_velocity`](#hadamard_rybczynski_terminal_velocity), `hadamard_rybczynski_terminal_velocity_f32` | `(diameter, rho_particle, rho_fluid, mu, mu_particle, g)` | Velocity (m/s) |
| [`haider_levenspiel_shape_drag_coefficient`](#haider_levenspiel_shape_drag_coefficient), `haider_levenspiel_shape_drag_coefficient_f32` | `(re, sphericity)` | Drag coefficient Cd |
| [`ganser_drag_coefficient`](#ganser_drag_coefficient), `ganser_drag_coefficient_f32` | `(re, sphericity)` | Drag coefficient Cd |
| [`holzer_sommerfeld_drag_coefficient`](#holzer_sommerfeld_drag_coefficient), `holzer_sommerfeld_drag_coefficient_f32` | `(re, sphericity, crosswise_sphericity)` | Drag coefficient Cd |
| [`tran_cong_drag_coefficient`](#tran_cong_drag_coefficient), `tran_cong_drag_coefficient_f32` | `(re, diameter_ratio, circularity)` | Drag coefficient Cd |
| [`stokes_relaxation_time`](#stokes_relaxation_time), `stokes_relaxation_time_f32` | `(diameter, rho_particle, mu)` | Relaxation time (s) |
| [`stokes_transient_velocity`](#stokes_transient_velocity), `stokes_transient_velocity_f32` | `(time, tau, v0, v_terminal)` | Velocity (m/s) |
| [`stokes_transient_distance`](#stokes_transient_distance), `stokes_transient_distance_f32` | `(time, tau, v0, v_terminal)` | Distance (m) |
| [`drag_coefficient`](#drag_coefficient), `drag_coefficient_f32` | `(law, re)` | Drag coefficient Cd |
| [`settling_velocity`](#settling_velocity), `settling_velocity_f32` | `(law, diameter, rho_particle, rho_fluid, mu, g)` | Velocity (m/s) |
| [`terminal_reynolds_number`](#terminal_reynolds_number), `terminal_reynolds_number_f32` | `(ar, re_max, drag)` | Terminal Re |
| [`terminal_velocity`](#terminal_velocity), `terminal_velocity_f32` | `(diameter, rho_particle, rho_fluid, mu, g, re_max, drag)` | Velocity (m/s) |
| [`power_law_particle_reynolds_number`](#power_law_particle_reynolds_number), `power_law_particle_reynolds_number_f32` | `(velocity, diameter, rho_fluid, consistency, flow_index)` | No unit |
| [`power_law_drag_coefficient_amu`](#power_law_drag_coefficient_amu), `power_law_drag_coefficient_amu_f32` | `(re, flow_index)` | Dimensionless factor |
| [`power_law_drag_coefficient_kmy`](#power_law_drag_coefficient_kmy), `power_law_drag_coefficient_kmy_f32` | `(re, flow_index)` | Dimensionless factor |
| [`power_law_terminal_velocity_amu`](#power_law_terminal_velocity_amu), `power_law_terminal_velocity_amu_f32` | `(diameter, rho_particle, rho_fluid, consistency, flow_index, g)` | Speed (m/s) |
| [`power_law_terminal_velocity_kmy`](#power_law_terminal_velocity_kmy), `power_law_terminal_velocity_kmy_f32` | `(diameter, rho_particle, rho_fluid, consistency, flow_index, g)` | Speed (m/s) |
| [`gravity_yield_number`](#gravity_yield_number), `gravity_yield_number_f32` | `(yield_stress, diameter, rho_particle, rho_fluid, g)` | No unit |
| [`eotvos_number`](#eotvos_number), `eotvos_number_f32` | `(diameter, rho_particle, rho_fluid, surface_tension, g)` | No unit |
| [`morton_number`](#morton_number), `morton_number_f32` | `(rho_particle, rho_fluid, mu, surface_tension, g)` | No unit |
| [`mendelson_bubble_velocity`](#mendelson_bubble_velocity), `mendelson_bubble_velocity_f32` | `(diameter, rho_fluid, surface_tension, g)` | Speed (m/s) |
| [`davies_taylor_bubble_velocity`](#davies_taylor_bubble_velocity), `davies_taylor_bubble_velocity_f32` | `(curvature_radius, g)` | Speed (m/s) |
| [`bubble_drag_coefficient_tomiyama_clean`](#bubble_drag_coefficient_tomiyama_clean), `bubble_drag_coefficient_tomiyama_clean_f32` | `(re, eotvos)` | Dimensionless factor |
| [`bubble_drag_coefficient_tomiyama_contaminated`](#bubble_drag_coefficient_tomiyama_contaminated), `bubble_drag_coefficient_tomiyama_contaminated_f32` | `(re, eotvos)` | Dimensionless factor |
| [`distorted_drag_coefficient_ishii_zuber`](#distorted_drag_coefficient_ishii_zuber), `distorted_drag_coefficient_ishii_zuber_f32` | `(eotvos)` | Dimensionless factor |
| [`grace_terminal_velocity`](#grace_terminal_velocity), `grace_terminal_velocity_f32` | `(diameter, rho_particle, rho_fluid, mu, surface_tension, g)` | Speed (m/s) |
| [`random_bed_voidage_jeschar`](#random_bed_voidage_jeschar), `random_bed_voidage_jeschar_f32` | `(diameter_ratio)` | Voidage (no unit) |
| [`random_bed_voidage_dixon`](#random_bed_voidage_dixon), `random_bed_voidage_dixon_f32` | `(diameter_ratio)` | Voidage (no unit) |
| [`almedeij_drag_coefficient`](#almedeij_drag_coefficient), `almedeij_drag_coefficient_f32` | `(re)` | Drag coefficient Cd |
| [`ceylan_drag_coefficient`](#ceylan_drag_coefficient), `ceylan_drag_coefficient_f32` | `(re)` | Drag coefficient Cd |
| [`engelund_hansen_drag_coefficient`](#engelund_hansen_drag_coefficient), `engelund_hansen_drag_coefficient_f32` | `(re)` | Drag coefficient Cd |
| [`graf_drag_coefficient`](#graf_drag_coefficient), `graf_drag_coefficient_f32` | `(re)` | Drag coefficient Cd |
| [`mikhailov_freire_drag_coefficient`](#mikhailov_freire_drag_coefficient), `mikhailov_freire_drag_coefficient_f32` | `(re)` | Drag coefficient Cd |
| [`wen_yu_voidage_inertial`](#wen_yu_voidage_inertial), `wen_yu_voidage_inertial_f32` | `(sphericity)` | Voidage |
| [`wen_yu_voidage_viscous`](#wen_yu_voidage_viscous), `wen_yu_voidage_viscous_f32` | `(sphericity)` | Voidage |
| [`fluidized_bed_pressure_drop`](#fluidized_bed_pressure_drop), `fluidized_bed_pressure_drop_f32` | `(height, voidage, rho_particle, rho_fluid, g)` | Pressure drop (Pa) |
| [`bed_height_at_voidage`](#bed_height_at_voidage), `bed_height_at_voidage_f32` | `(height0, voidage0, voidage)` | Bed height (m) |
| [`richardson_minimum_fluidization_reynolds`](#richardson_minimum_fluidization_reynolds), `richardson_minimum_fluidization_reynolds_f32` | `(ar)` | Minimum-fluidization Re |
| [`saxena_vogel_minimum_fluidization_reynolds`](#saxena_vogel_minimum_fluidization_reynolds), `saxena_vogel_minimum_fluidization_reynolds_f32` | `(ar)` | Minimum-fluidization Re |
| [`babu_minimum_fluidization_reynolds`](#babu_minimum_fluidization_reynolds), `babu_minimum_fluidization_reynolds_f32` | `(ar)` | Minimum-fluidization Re |
| [`thonglimp_minimum_fluidization_reynolds`](#thonglimp_minimum_fluidization_reynolds), `thonglimp_minimum_fluidization_reynolds_f32` | `(ar)` | Minimum-fluidization Re |

**The `law` argument.** `drag_coefficient` and `settling_velocity` take a drag law. The `law` is a name, an integer code from 0 to 11, or an array reference `[name, sphericity]`. The codes in order are `stokes`, `oseen`, `schiller_naumann`, `clift_gauvin`, `haider_levenspiel`, `morrison`, `cheng`, `khan_richardson`, `swamee_ojha`, `rouse`, `haider_levenspiel_shape` and `ganser`. The last two need a sphericity, for example `['ganser', 0.8]`. A wrong law name throws an ordinary Perl exception.

**The `drag` argument.** `terminal_reynolds_number` and `terminal_velocity` take a Perl code reference as last argument. The code reference takes Re and returns Cd, for example `sub { stokes_drag_coefficient($_[0]) }`. It must be valid for every Re up to `re_max`. If the code reference dies, the module catches the exception at the library boundary and throws it again, unchanged, when the C call returns. For an f32 solve, give an f32 drag function if you want f32 arithmetic inside the callback.

## Dimensionless numbers

### `particle_reynolds_number`

**In plain words:** Tells you if the flow around a moving particle is smooth or turbulent. You need it before you pick a drag law.

- **Call:** `particle_reynolds_number(velocity, diameter, rho_fluid, mu)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `particle_reynolds_number_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `velocity` | number | m/s | speed of the particle against the fluid | It must be finite. |
  | `diameter` | number | m | particle diameter | It must be more than 0. |
  | `rho_fluid` | number | kg/m^3 | fluid density | It must be more than 0. |
  | `mu` | number | Pa s | fluid viscosity | It must be more than 0. |

- **Result:** a Perl number. The Reynolds number `Re` (no unit). The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: An input is not finite, or a positive input is 0 or less. Correct the input value.
  - `NoValue`: The result is too large for the number type. Use smaller, or less extreme, input values.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(particle_reynolds_number particle_reynolds_number_f32);
  printf "%.6g\n", particle_reynolds_number(0.01, 0.0001, 1000, 0.001);
  printf "%.6g\n", particle_reynolds_number_f32(0.01, 0.0001, 1000, 0.001);
  ```

  ```text
  1
  1
  ```
- **Method:** It multiplies density, speed and diameter, and divides by the viscosity.

### `packed_bed_reynolds_number`

**In plain words:** Tells you if the flow between the grains of a packed bed is smooth or turbulent. Use it for a bed of particles, not for one particle.

- **Call:** `packed_bed_reynolds_number(velocity, diameter, rho_fluid, mu, voidage)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `packed_bed_reynolds_number_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `velocity` | number | m/s | speed of the fluid if the bed were empty | It must be finite. |
  | `diameter` | number | m | grain diameter | It must be more than 0. |
  | `rho_fluid` | number | kg/m^3 | fluid density | It must be more than 0. |
  | `mu` | number | Pa s | fluid viscosity | It must be more than 0. |
  | `voidage` | number | no unit | the part of the bed volume that is empty | It must be more than 0 and less than 1. |

- **Result:** a Perl number. The bed Reynolds number `Re'` (no unit). The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: An input is not finite, or a positive input is 0 or less. Correct the input value.
  - `InvalidInput`: `voidage` is 0 or less, or 1 or more. Correct the input value.
  - `NoValue`: The result is too large for the number type. Use smaller, or less extreme, input values.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(packed_bed_reynolds_number packed_bed_reynolds_number_f32);
  printf "%.6g\n", packed_bed_reynolds_number(0.01, 0.0001, 1000, 0.001, 0.4);
  printf "%.6g\n", packed_bed_reynolds_number_f32(0.01, 0.0001, 1000, 0.001, 0.4);
  ```

  ```text
  1.66667
  1.66667
  ```
- **Method:** It takes the particle Reynolds number and divides it by one minus the voidage.

### `archimedes_number`

**In plain words:** Tells you how strongly gravity drives a particle through a fluid, compared with the drag of the fluid. You need it to find the terminal speed.

- **Call:** `archimedes_number(diameter, rho_particle, rho_fluid, mu, g)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `archimedes_number_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number | m | particle diameter | It must be more than 0. |
  | `rho_particle` | number | kg/m^3 | particle density | It must be more than 0. |
  | `rho_fluid` | number | kg/m^3 | fluid density | It must be more than 0. |
  | `mu` | number | Pa s | fluid viscosity | It must be more than 0. |
  | `g` | number | m/s^2 | gravity | It must be more than 0. |

- **Result:** a Perl number. The Archimedes number `Ar` (no unit). The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: An input is not finite, or is 0 or less. Correct the input value.
  - `NoValue`: The result is too large for the number type. Use smaller, or less extreme, input values.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(archimedes_number archimedes_number_f32);
  printf "%.6g\n", archimedes_number(0.0001, 2650, 1000, 0.001, 9.80665);
  printf "%.6g\n", archimedes_number_f32(0.0001, 2650, 1000, 0.001, 9.80665);
  ```

  ```text
  16.181
  16.181
  ```
- **Method:** It combines the density difference, gravity, diameter and viscosity in one number.

### `dimensionless_diameter`

**In plain words:** Gives a diameter without a unit, built from the fluid and the particle. Use it to read settling charts that use this diameter.

- **Call:** `dimensionless_diameter(diameter, rho_particle, rho_fluid, mu, g)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `dimensionless_diameter_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number | m | particle diameter | It must be more than 0. |
  | `rho_particle` | number | kg/m^3 | particle density | It must be more than 0. |
  | `rho_fluid` | number | kg/m^3 | fluid density | It must be more than 0. |
  | `mu` | number | Pa s | fluid viscosity | It must be more than 0. |
  | `g` | number | m/s^2 | gravity | It must be more than 0. |

- **Result:** a Perl number. The dimensionless diameter `d*` (no unit). The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: An input is not finite, or a positive input is 0 or less. Correct the input value.
  - `NoValue`: The result is too large for the number type. Use smaller, or less extreme, input values.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(dimensionless_diameter dimensionless_diameter_f32);
  printf "%.6g\n", dimensionless_diameter(0.0001, 2650, 1000, 0.001, 9.80665);
  printf "%.6g\n", dimensionless_diameter_f32(0.0001, 2650, 1000, 0.001, 9.80665);
  ```

  ```text
  2.52931
  2.52931
  ```
- **Method:** It gives d (g rho_fluid |rho_particle - rho_fluid| / mu^2)^(1/3).

### `dimensionless_velocity`

**In plain words:** Gives a speed without a unit, built from the fluid and the particle. Use it to read settling charts that use this speed.

- **Call:** `dimensionless_velocity(velocity, rho_particle, rho_fluid, mu, g)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `dimensionless_velocity_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `velocity` | number | m/s | particle speed | It must be finite. |
  | `rho_particle` | number | kg/m^3 | particle density | It must be more than 0. |
  | `rho_fluid` | number | kg/m^3 | fluid density | It must be more than 0. |
  | `mu` | number | Pa s | fluid viscosity | It must be more than 0. |
  | `g` | number | m/s^2 | gravity | It must be more than 0. |

- **Result:** a Perl number. The dimensionless velocity `w*` (no unit). The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: An input is not finite, or a positive input is 0 or less. Correct the input value.
  - `NoValue`: The two densities are equal, or the result is too large for the number type. Use smaller, or less extreme, input values.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(dimensionless_velocity dimensionless_velocity_f32);
  printf "%.6g\n", dimensionless_velocity(0.01, 2650, 1000, 0.001, 9.80665);
  printf "%.6g\n", dimensionless_velocity_f32(0.01, 2650, 1000, 0.001, 9.80665);
  ```

  ```text
  0.395365
  0.395365
  ```
- **Method:** It gives |v| (rho_fluid^2 / (g mu |rho_particle - rho_fluid|))^(1/3).

### `stokes_number`

**In plain words:** Tells you if a particle follows the fluid or goes straight on when the fluid turns. A small number means that the particle follows the fluid.

- **Call:** `stokes_number(velocity, diameter, rho_particle, mu, length)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `stokes_number_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `velocity` | number | m/s | particle speed | It must be finite. |
  | `diameter` | number | m | particle diameter | It must be more than 0. |
  | `rho_particle` | number | kg/m^3 | particle density | It must be more than 0. |
  | `mu` | number | Pa s | fluid viscosity | It must be more than 0. |
  | `length` | number | m | the size of the obstacle or the pipe | It must be more than 0. |

- **Result:** a Perl number. The Stokes number `St` (no unit). The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: An input is not finite, or a positive input is 0 or less. Correct the input value.
  - `NoValue`: The result is too large for the number type. Use smaller, or less extreme, input values.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(stokes_number stokes_number_f32);
  printf "%.6g\n", stokes_number(0.01, 0.0001, 2650, 0.001, 0.05);
  printf "%.6g\n", stokes_number_f32(0.01, 0.0001, 2650, 0.001, 0.05);
  ```

  ```text
  0.000294444
  0.000294444
  ```
- **Method:** It gives rho_particle d^2 |v| / (18 mu length).

### `ferguson_church_dimensionless_velocity`

**In plain words:** Gives the settling speed of a particle without a unit, from its dimensionless diameter. One formula works for fine and for coarse grains.

- **Call:** `ferguson_church_dimensionless_velocity(d_star, c1, c2)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `ferguson_church_dimensionless_velocity_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d_star` | number | no unit | the dimensionless diameter | It must be 0 or more. |
  | `c1` | number | no unit | the constant of the viscous term | It must be more than 0. Use 18 for a sphere. |
  | `c2` | number | no unit | the constant of the inertial term | It must be more than 0. Use 1 for a sphere. |

- **Result:** a Perl number. The dimensionless settling velocity (no unit). The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: An input is not finite, `d_star` is below 0, or `c1` or `c2` is 0 or less. Correct the input value.
  - `NoValue`: The result is too large for the number type. Use smaller, or less extreme, input values.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(ferguson_church_dimensionless_velocity ferguson_church_dimensionless_velocity_f32);
  printf "%.6g\n", ferguson_church_dimensionless_velocity(5, 18, 1);
  printf "%.6g\n", ferguson_church_dimensionless_velocity_f32(5, 18, 1);
  ```

  ```text
  0.903099
  0.903099
  ```
- **Method:** It gives d*^2 / (c1 + sqrt(0.75 c2 d*^3)).

## Drag of a sphere

### `stokes_drag_coefficient`

**In plain words:** Gives the drag on a sphere when the flow is very slow and smooth. Use it for tiny particles in a thick fluid.

- **Call:** `stokes_drag_coefficient(re)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `stokes_drag_coefficient_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | no unit | the particle Reynolds number | It must be finite, more than 0, and at most 1. |

- **Result:** a Perl number. The drag coefficient `Cd` (no unit). The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: `re` is not finite, or is 0 or less. Correct the input value.
  - `OutOfRange`: `re` is above 1. Use an input inside the range of the method, or use another function.
  - `NoValue`: The result is too large for the number type. Use smaller, or less extreme, input values.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(stokes_drag_coefficient stokes_drag_coefficient_f32);
  printf "%.6g\n", stokes_drag_coefficient(0.1);
  printf "%.6g\n", stokes_drag_coefficient_f32(0.1);
  ```

  ```text
  240
  240
  ```
- **Method:** It divides 24 by the Reynolds number.

### `oseen_drag_coefficient`

**In plain words:** Gives the drag on a sphere for slow flow, a little more exact than the Stokes value.

- **Call:** `oseen_drag_coefficient(re)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `oseen_drag_coefficient_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | no unit | the particle Reynolds number | It must be finite, more than 0, and at most 5. |

- **Result:** a Perl number. The drag coefficient `Cd` (no unit). The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: `re` is not finite, or is 0 or less. Correct the input value.
  - `OutOfRange`: `re` is above 5. Use an input inside the range of the method, or use another function.
  - `NoValue`: The result is too large for the number type. Use smaller, or less extreme, input values.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(oseen_drag_coefficient oseen_drag_coefficient_f32);
  printf "%.6g\n", oseen_drag_coefficient(0.1);
  printf "%.6g\n", oseen_drag_coefficient_f32(0.1);
  ```

  ```text
  244.5
  244.5
  ```
- **Method:** It is the Stokes value with one correction term.

### `schiller_naumann_drag_coefficient`

**In plain words:** Gives the drag on a sphere for flow from slow up to fast but not yet chaotic. It is a good default for many sand and droplet jobs.

- **Call:** `schiller_naumann_drag_coefficient(re)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `schiller_naumann_drag_coefficient_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | no unit | the particle Reynolds number | It must be finite, more than 0, and at most 1000. |

- **Result:** a Perl number. The drag coefficient `Cd` (no unit). The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: `re` is not finite, or is 0 or less. Correct the input value.
  - `OutOfRange`: `re` is above 1000. Use an input inside the range of the method, or use another function.
  - `NoValue`: The result is too large for the number type. Use smaller, or less extreme, input values.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(schiller_naumann_drag_coefficient schiller_naumann_drag_coefficient_f32);
  printf "%.6g\n", schiller_naumann_drag_coefficient(100);
  printf "%.6g\n", schiller_naumann_drag_coefficient_f32(100);
  ```

  ```text
  1.09173
  1.09173
  ```
- **Method:** It is the Stokes value with a correction for faster flow.

### `clift_gauvin_drag_coefficient`

**In plain words:** Gives the drag on a sphere over a very wide range of flow speed. Use it when the flow can be fast.

- **Call:** `clift_gauvin_drag_coefficient(re)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `clift_gauvin_drag_coefficient_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | no unit | the particle Reynolds number | It must be finite, more than 0, and at most 3e5. |

- **Result:** a Perl number. The drag coefficient `Cd` (no unit). The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: `re` is not finite, or is 0 or less. Correct the input value.
  - `OutOfRange`: `re` is above 3e5. Use an input inside the range of the method, or use another function.
  - `NoValue`: The result is too large for the number type. Use smaller, or less extreme, input values.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(clift_gauvin_drag_coefficient clift_gauvin_drag_coefficient_f32);
  printf "%.6g\n", clift_gauvin_drag_coefficient(100);
  printf "%.6g\n", clift_gauvin_drag_coefficient_f32(100);
  ```

  ```text
  1.07039
  1.07039
  ```
- **Method:** It uses a published curve fit of measured data.

### `haider_levenspiel_drag_coefficient`

**In plain words:** Gives the drag on a sphere with the sphere form of the Haider and Levenspiel fit.

- **Call:** `haider_levenspiel_drag_coefficient(re)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `haider_levenspiel_drag_coefficient_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | no unit | the particle Reynolds number | It must be finite, more than 0, and at most 2.6e5. |

- **Result:** a Perl number. The drag coefficient `Cd` (no unit). The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: `re` is not finite, or is 0 or less. Correct the input value.
  - `OutOfRange`: `re` is above 2.6e5. Use an input inside the range of the method, or use another function.
  - `NoValue`: The result is too large for the number type. Use smaller, or less extreme, input values.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(haider_levenspiel_drag_coefficient haider_levenspiel_drag_coefficient_f32);
  printf "%.6g\n", haider_levenspiel_drag_coefficient(100);
  printf "%.6g\n", haider_levenspiel_drag_coefficient_f32(100);
  ```

  ```text
  1.09474
  1.09474
  ```
- **Method:** It uses a published curve fit of measured data.

### `morrison_drag_coefficient`

**In plain words:** Gives the drag on a sphere for the widest range of the sphere fits of this library.

- **Call:** `morrison_drag_coefficient(re)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `morrison_drag_coefficient_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | no unit | the particle Reynolds number | It must be finite, more than 0, and at most 1e6. |

- **Result:** a Perl number. The drag coefficient `Cd` (no unit). The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: `re` is not finite, or is 0 or less. Correct the input value.
  - `OutOfRange`: `re` is above 1e6. Use an input inside the range of the method, or use another function.
  - `NoValue`: The result is too large for the number type. Use smaller, or less extreme, input values.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(morrison_drag_coefficient morrison_drag_coefficient_f32);
  printf "%.6g\n", morrison_drag_coefficient(1000);
  printf "%.6g\n", morrison_drag_coefficient_f32(1000);
  ```

  ```text
  0.484056
  0.484056
  ```
- **Method:** It uses a published curve fit of measured data.

### `cheng_drag_coefficient`

**In plain words:** Gives the drag on a sphere with a short formula by Cheng. Use it when you want a simple explicit formula.

- **Call:** `cheng_drag_coefficient(re)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `cheng_drag_coefficient_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | no unit | the particle Reynolds number | It must be finite, more than 0, and at most 2e5. |

- **Result:** a Perl number. The drag coefficient `Cd` (no unit). The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: `re` is not finite, or is 0 or less. Correct the input value.
  - `OutOfRange`: `re` is above 2e5. Use an input inside the range of the method, or use another function.
  - `NoValue`: The result is too large for the number type. Use smaller, or less extreme, input values.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(cheng_drag_coefficient cheng_drag_coefficient_f32);
  printf "%.6g\n", cheng_drag_coefficient(100);
  printf "%.6g\n", cheng_drag_coefficient_f32(100);
  ```

  ```text
  1.10238
  1.10238
  ```
- **Method:** It adds two simple terms that follow the Reynolds number.

### `khan_richardson_drag_coefficient`

**In plain words:** Gives the drag on a sphere with a short formula by Khan and Richardson.

- **Call:** `khan_richardson_drag_coefficient(re)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `khan_richardson_drag_coefficient_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | no unit | the particle Reynolds number | It must be finite, more than 0, and at most 1e5. |

- **Result:** a Perl number. The drag coefficient `Cd` (no unit). The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: `re` is not finite, or is 0 or less. Correct the input value.
  - `OutOfRange`: `re` is above 1e5. Use an input inside the range of the method, or use another function.
  - `NoValue`: The result is too large for the number type. Use smaller, or less extreme, input values.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(khan_richardson_drag_coefficient khan_richardson_drag_coefficient_f32);
  printf "%.6g\n", khan_richardson_drag_coefficient(100);
  printf "%.6g\n", khan_richardson_drag_coefficient_f32(100);
  ```

  ```text
  1.0409
  1.0409
  ```
- **Method:** It uses a published explicit curve fit.

### `swamee_ojha_drag_coefficient`

**In plain words:** Gives the drag on a sphere with a short formula by Swamee and Ojha.

- **Call:** `swamee_ojha_drag_coefficient(re)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `swamee_ojha_drag_coefficient_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | no unit | the particle Reynolds number | It must be finite, more than 0, and at most 1.5e5. |

- **Result:** a Perl number. The drag coefficient `Cd` (no unit). The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: `re` is not finite, or is 0 or less. Correct the input value.
  - `OutOfRange`: `re` is above 1.5e5. Use an input inside the range of the method, or use another function.
  - `NoValue`: The result is too large for the number type. Use smaller, or less extreme, input values.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(swamee_ojha_drag_coefficient swamee_ojha_drag_coefficient_f32);
  printf "%.6g\n", swamee_ojha_drag_coefficient(100);
  printf "%.6g\n", swamee_ojha_drag_coefficient_f32(100);
  ```

  ```text
  1.18424
  1.18424
  ```
- **Method:** It uses a published explicit curve fit.

### `rouse_drag_coefficient`

**In plain words:** Gives the drag on a sphere with the simple formula that Rouse proposed.

- **Call:** `rouse_drag_coefficient(re)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `rouse_drag_coefficient_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | no unit | the particle Reynolds number | It must be finite, more than 0, and at most 2e5. |

- **Result:** a Perl number. The drag coefficient `Cd` (no unit). The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: `re` is not finite, or is 0 or less. Correct the input value.
  - `OutOfRange`: `re` is above 2e5. Use an input inside the range of the method, or use another function.
  - `NoValue`: The result is too large for the number type. Use smaller, or less extreme, input values.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(rouse_drag_coefficient rouse_drag_coefficient_f32);
  printf "%.6g\n", rouse_drag_coefficient(100);
  printf "%.6g\n", rouse_drag_coefficient_f32(100);
  ```

  ```text
  0.88
  0.88
  ```
- **Method:** It uses a published explicit curve fit.

### `hadamard_rybczynski_factor`

**In plain words:** Gives the factor by which a drop or a bubble has less drag than a solid sphere. The factor is 2/3 for a gas bubble and tends to 1 for a solid sphere.

- **Call:** `hadamard_rybczynski_factor(viscosity_ratio)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `hadamard_rybczynski_factor_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `viscosity_ratio` | number | no unit | viscosity of the drop divided by viscosity of the fluid around it | It must be 0 or more. |

- **Result:** a Perl number. The factor `f` (no unit), from 2/3 up to less than 1. The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: `viscosity_ratio` is not finite or is below 0. Correct the input value.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(hadamard_rybczynski_factor hadamard_rybczynski_factor_f32);
  printf "%.6g\n", hadamard_rybczynski_factor(0.5);
  printf "%.6g\n", hadamard_rybczynski_factor_f32(0.5);
  ```

  ```text
  0.777778
  0.777778
  ```
- **Method:** It gives (2 + 3 k) / (3 (1 + k)), where k is `viscosity_ratio`.

### `hadamard_rybczynski_drag_coefficient`

**In plain words:** Gives the drag coefficient of a small drop or bubble in slow flow.

- **Call:** `hadamard_rybczynski_drag_coefficient(re, viscosity_ratio)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `hadamard_rybczynski_drag_coefficient_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | no unit | the particle Reynolds number | It must be more than 0 and not more than 1. |
  | `viscosity_ratio` | number | no unit | viscosity of the drop divided by viscosity of the fluid around it | It must be 0 or more. |

- **Result:** a Perl number. The drag coefficient `Cd` (no unit). The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: An input is not finite, `re` is 0 or less, or `viscosity_ratio` is below 0. Correct the input value.
  - `OutOfRange`: `re` is more than 1. Use an input inside the range of the method, or use another function.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(hadamard_rybczynski_drag_coefficient hadamard_rybczynski_drag_coefficient_f32);
  printf "%.6g\n", hadamard_rybczynski_drag_coefficient(0.1, 0.5);
  printf "%.6g\n", hadamard_rybczynski_drag_coefficient_f32(0.1, 0.5);
  ```

  ```text
  186.667
  186.667
  ```
- **Method:** It multiplies the Stokes drag, 24 / Re, by the Hadamard-Rybczynski factor.

## Drag of a particle that is not round

### `haider_levenspiel_shape_drag_coefficient`

**In plain words:** Gives the drag on a grain that is not round, when you know its sphericity.

- **Call:** `haider_levenspiel_shape_drag_coefficient(re, sphericity)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `haider_levenspiel_shape_drag_coefficient_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | no unit | the particle Reynolds number | It must be finite, more than 0, and at most 2.6e5. |
  | `sphericity` | number | no unit | how close the particle is to a sphere | 1 is a sphere. It must be at least 0.026 and at most 1. |

- **Result:** a Perl number. The drag coefficient `Cd` (no unit). The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: `re` or `sphericity` is not finite, or is 0 or less, or `sphericity` is above 1. Correct the input value.
  - `OutOfRange`: `re` is above 2.6e5. Use an input inside the range of the method, or use another function.
  - `OutOfRange`: `sphericity` is below 0.026. Use an input inside the range of the method, or use another function.
  - `NoValue`: The result is too large for the number type. Use smaller, or less extreme, input values.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(haider_levenspiel_shape_drag_coefficient haider_levenspiel_shape_drag_coefficient_f32);
  printf "%.6g\n", haider_levenspiel_shape_drag_coefficient(100, 0.8);
  printf "%.6g\n", haider_levenspiel_shape_drag_coefficient_f32(100, 0.8);
  ```

  ```text
  1.3017
  1.3017
  ```
- **Method:** It uses a published curve fit that has the sphericity as a parameter.

### `ganser_drag_coefficient`

**In plain words:** Gives the drag on a grain of about equal size in all directions (such as a cube or a rounded stone), when you know its sphericity.

- **Call:** `ganser_drag_coefficient(re, sphericity)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `ganser_drag_coefficient_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | no unit | the particle Reynolds number | It must be finite, more than 0, and at most 1e5. |
  | `sphericity` | number | no unit | how close the particle is to a sphere | 1 is a sphere. It must be at least 0.1 and at most 1. |

- **Result:** a Perl number. The drag coefficient `Cd` (no unit). The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: `re` or `sphericity` is not finite, or is 0 or less, or `sphericity` is above 1. Correct the input value.
  - `OutOfRange`: `re` is above 1e5. Use an input inside the range of the method, or use another function.
  - `OutOfRange`: `sphericity` is below 0.1. Use an input inside the range of the method, or use another function.
  - `NoValue`: The result is too large for the number type. Use smaller, or less extreme, input values.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(ganser_drag_coefficient ganser_drag_coefficient_f32);
  printf "%.6g\n", ganser_drag_coefficient(100, 0.8);
  printf "%.6g\n", ganser_drag_coefficient_f32(100, 0.8);
  ```

  ```text
  1.5204
  1.5204
  ```
- **Method:** It uses a published curve fit for isometric particles.

### `holzer_sommerfeld_drag_coefficient`

**In plain words:** Gives the drag coefficient of a particle that is not round. It uses two shape numbers.

- **Call:** `holzer_sommerfeld_drag_coefficient(re, sphericity, crosswise_sphericity)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `holzer_sommerfeld_drag_coefficient_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | no unit | the particle Reynolds number | It must be more than 0 and not more than 300000. |
  | `sphericity` | number | no unit | how close the particle is to a sphere | It must be more than 0 and not more than 1. |
  | `crosswise_sphericity` | number | no unit | the same measure for the view across the flow | It must be more than 0 and not more than 1. |

- **Result:** a Perl number. The drag coefficient `Cd` (no unit). The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: An input is not finite or not in its range. Correct the input value.
  - `OutOfRange`: `re` is more than 300000. Use an input inside the range of the method, or use another function.
  - `NoValue`: The result is too large for the number type. Use smaller, or less extreme, input values.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(holzer_sommerfeld_drag_coefficient holzer_sommerfeld_drag_coefficient_f32);
  printf "%.6g\n", holzer_sommerfeld_drag_coefficient(100, 0.8, 0.7);
  printf "%.6g\n", holzer_sommerfeld_drag_coefficient_f32(100, 0.8, 0.7);
  ```

  ```text
  1.6981
  1.6981
  ```
- **Method:** It uses the Holzer-Sommerfeld sum of four terms in Re and the two sphericities.

### `tran_cong_drag_coefficient`

**In plain words:** Gives the drag coefficient of a particle that is not round. It uses the size of its shadow and how round the shadow is.

- **Call:** `tran_cong_drag_coefficient(re, diameter_ratio, circularity)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `tran_cong_drag_coefficient_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | no unit | the particle Reynolds number | It must be more than 0 and not more than 1500. |
  | `diameter_ratio` | number | no unit | diameter of the circle with the same area as the shadow, divided by the diameter of the sphere with the same volume | It must be more than 0. |
  | `circularity` | number | no unit | how round the shadow is | It must be more than 0 and not more than 1. |

- **Result:** a Perl number. The drag coefficient `Cd` (no unit). The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: An input is not finite or not in its range. Correct the input value.
  - `OutOfRange`: `re` is more than 1500. Use an input inside the range of the method, or use another function.
  - `NoValue`: The result is too large for the number type. Use smaller, or less extreme, input values.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(tran_cong_drag_coefficient tran_cong_drag_coefficient_f32);
  printf "%.6g\n", tran_cong_drag_coefficient(100, 0.9, 0.9);
  printf "%.6g\n", tran_cong_drag_coefficient_f32(100, 0.9, 0.9);
  ```

  ```text
  0.969156
  0.969156
  ```
- **Method:** It uses the Tran-Cong form: a viscous term in 24 r / Re and an inertial term.

## Terminal velocity

### `terminal_reynolds_number`

**In plain words:** Finds the Reynolds number of a particle that falls at its steady speed. Use it when you pick the drag law yourself.

- **Call:** `terminal_reynolds_number(ar, re_max, drag)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `terminal_reynolds_number_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ar` | number | no unit | the Archimedes number | It must be finite and 0 or more. |
  | `re_max` | number | no unit | the largest Reynolds number that your drag law accepts | It must be finite and more than 0. |
  | `drag` | code ref | no unit | your drag function | It takes `Re` and gives `Cd`, or an error. |

- **Result:** a Perl number. The Reynolds number at the steady speed (no unit). The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: `ar` or `re_max` is not valid. Correct the input value.
  - `OutOfRange`: The answer is above `re_max`. Use an input inside the range of the method, or use another function.
  - Any error class: Your drag function gives an error. The function passes that error on. The error object is thrown unchanged. Correct the drag function.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(terminal_reynolds_number terminal_reynolds_number_f32 schiller_naumann_drag_coefficient);
  printf "%.6g\n", terminal_reynolds_number(100, 1000, sub { schiller_naumann_drag_coefficient($_[0]) });
  printf "%.6g\n", terminal_reynolds_number_f32(100, 1000, sub { schiller_naumann_drag_coefficient($_[0]) });
  ```

  ```text
  4.00026
  4.00026
  ```
- **Method:** It solves the balance of gravity and drag by bracketing and bisection.

### `terminal_velocity`

**In plain words:** Tells you how fast a particle falls at a steady speed in a fluid, with the drag law that you give. Use it for sand in water, dust in air and similar jobs.

- **Call:** `terminal_velocity(diameter, rho_particle, rho_fluid, mu, g, re_max, drag)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `terminal_velocity_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number | m | particle diameter | It must be more than 0. |
  | `rho_particle` | number | kg/m^3 | particle density | It must be more than 0. |
  | `rho_fluid` | number | kg/m^3 | fluid density | It must be more than 0. |
  | `mu` | number | Pa s | fluid viscosity | It must be more than 0. |
  | `g` | number | m/s^2 | gravity | It must be more than 0. |
  | `re_max` | number | no unit | the largest Reynolds number that your drag law accepts | It must be more than 0. |
  | `drag` | code ref | no unit | your drag function | It takes `Re` and gives `Cd`, or an error. |

- **Result:** a Perl number. The steady speed, in m/s. The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: An input is not finite, or is 0 or less. Correct the input value.
  - `OutOfRange`: The answer is above `re_max`. Use an input inside the range of the method, or use another function.
  - Any error class: Your drag function gives an error. The function passes that error on. The error object is thrown unchanged. Correct the drag function.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(terminal_velocity terminal_velocity_f32 schiller_naumann_drag_coefficient);
  printf "%.6g\n", terminal_velocity(0.0001, 2650, 1000, 0.001, 9.80665, 1000, sub { schiller_naumann_drag_coefficient($_[0]) });
  printf "%.6g\n", terminal_velocity_f32(0.0001, 2650, 1000, 0.001, 9.80665, 1000, sub { schiller_naumann_drag_coefficient($_[0]) });
  ```

  ```text
  0.00796711
  0.00796711
  ```
- **Method:** It finds the Reynolds number from the force balance, then turns it into a speed.

### `stokes_terminal_velocity`

**In plain words:** Tells you how fast a small particle falls in a thick fluid. It is the quick closed formula for slow flow.

- **Call:** `stokes_terminal_velocity(diameter, rho_particle, rho_fluid, mu, g)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `stokes_terminal_velocity_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number | m | particle diameter | It must be more than 0. |
  | `rho_particle` | number | kg/m^3 | particle density | It must be more than 0. |
  | `rho_fluid` | number | kg/m^3 | fluid density | It must be more than 0. |
  | `mu` | number | Pa s | fluid viscosity | It must be more than 0. |
  | `g` | number | m/s^2 | gravity | It must be more than 0. |

- **Result:** a Perl number. The steady speed, in m/s. The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: An input is not finite, or is 0 or less. Correct the input value.
  - Any error class: The particle Reynolds number of the answer is above 1 (`OutOfRange`, named `diameter`). The error object is thrown unchanged. Correct the drag function.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(stokes_terminal_velocity stokes_terminal_velocity_f32);
  printf "%.6g\n", stokes_terminal_velocity(5e-05, 2650, 1000, 0.001, 9.80665);
  printf "%.6g\n", stokes_terminal_velocity_f32(5e-05, 2650, 1000, 0.001, 9.80665);
  ```

  ```text
  0.00224736
  0.00224736
  ```
- **Method:** It uses the Stokes formula: gravity times diameter squared times the density difference, divided by 18 times the viscosity.

### `hadamard_rybczynski_terminal_velocity`

**In plain words:** Tells you how fast a small drop or bubble rises or falls at a steady speed in slow flow.

- **Call:** `hadamard_rybczynski_terminal_velocity(diameter, rho_particle, rho_fluid, mu, mu_particle, g)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `hadamard_rybczynski_terminal_velocity_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number | m | drop diameter | It must be more than 0. |
  | `rho_particle` | number | kg/m^3 | drop density | It must be more than 0. |
  | `rho_fluid` | number | kg/m^3 | fluid density | It must be more than 0. |
  | `mu` | number | Pa s | fluid viscosity | It must be more than 0. |
  | `mu_particle` | number | Pa s | drop viscosity | It must be 0 or more. |
  | `g` | number | m/s^2 | gravity | It must be more than 0. |

- **Result:** a Perl number. The steady speed, in m/s. The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: An input is not finite or not in its range. Correct the input value.
  - `OutOfRange`: The Reynolds number of the answer is more than 1. Use an input inside the range of the method, or use another function.
  - `NoValue`: The result is too large for the number type. Use smaller, or less extreme, input values.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(hadamard_rybczynski_terminal_velocity hadamard_rybczynski_terminal_velocity_f32);
  printf "%.6g\n", hadamard_rybczynski_terminal_velocity(5e-05, 1500, 1000, 0.001, 0.002, 9.80665);
  printf "%.6g\n", hadamard_rybczynski_terminal_velocity_f32(5e-05, 1500, 1000, 0.001, 0.002, 9.80665);
  ```

  ```text
  0.000766145
  0.000766144
  ```
- **Method:** It gives g d^2 |rho_particle - rho_fluid| / (18 mu f), where f is the Hadamard-Rybczynski factor.

## Settling over time

### `stokes_relaxation_time`

**In plain words:** Tells you how long a particle needs to adjust to a new fluid speed. A short time means that it follows the fluid fast.

- **Call:** `stokes_relaxation_time(diameter, rho_particle, mu)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `stokes_relaxation_time_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number | m | particle diameter | It must be more than 0. |
  | `rho_particle` | number | kg/m^3 | particle density | It must be more than 0. |
  | `mu` | number | Pa s | fluid viscosity | It must be more than 0. |

- **Result:** a Perl number. The relaxation time `tau`, in s. The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: An input is not finite, or is 0 or less. Correct the input value.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(stokes_relaxation_time stokes_relaxation_time_f32);
  printf "%.6g\n", stokes_relaxation_time(0.0001, 2650, 0.001);
  printf "%.6g\n", stokes_relaxation_time_f32(0.0001, 2650, 0.001);
  ```

  ```text
  0.00147222
  0.00147222
  ```
- **Method:** It uses the Stokes formula: density times diameter squared, divided by 18 times the viscosity.

### `stokes_transient_velocity`

**In plain words:** Tells you how fast a particle moves some time after it starts to fall or to slow down.

- **Call:** `stokes_transient_velocity(time, tau, v0, v_terminal)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `stokes_transient_velocity_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `time` | number | s | time since the start | It must be 0 or more. |
  | `tau` | number | s | the relaxation time | It must be more than 0. |
  | `v0` | number | m/s | the speed at the start | It must be finite. |
  | `v_terminal` | number | m/s | the steady speed | It must be finite. |

- **Result:** a Perl number. The speed at `time`, in m/s. The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: An input is not finite, `time` is negative, or `tau` is 0 or less. Correct the input value.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(stokes_transient_velocity stokes_transient_velocity_f32);
  printf "%.6g\n", stokes_transient_velocity(0.01, 0.001, 0, 0.1);
  printf "%.6g\n", stokes_transient_velocity_f32(0.01, 0.001, 0, 0.1);
  ```

  ```text
  0.0999955
  0.0999955
  ```
- **Method:** The speed moves from `v0` to `v_terminal` with an exponential decay.

### `stokes_transient_distance`

**In plain words:** Tells you how far a particle has moved some time after it starts to fall or to slow down.

- **Call:** `stokes_transient_distance(time, tau, v0, v_terminal)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `stokes_transient_distance_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `time` | number | s | time since the start | It must be 0 or more. |
  | `tau` | number | s | the relaxation time | It must be more than 0. |
  | `v0` | number | m/s | the speed at the start | It must be finite. |
  | `v_terminal` | number | m/s | the steady speed | It must be finite. |

- **Result:** a Perl number. The distance moved, in m. The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: An input is not finite, `time` is negative, or `tau` is 0 or less. Correct the input value.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(stokes_transient_distance stokes_transient_distance_f32);
  printf "%.6g\n", stokes_transient_distance(0.01, 0.001, 0, 0.1);
  printf "%.6g\n", stokes_transient_distance_f32(0.01, 0.001, 0, 0.1);
  ```

  ```text
  0.000900005
  0.000900005
  ```
- **Method:** It adds up the speed over time in closed form.

## Hindered settling and bed expansion

### `richardson_zaki_exponent`

**In plain words:** Gives the exponent that tells how strongly a crowd of particles slows the settling. It also counts the effect of the tube wall.

- **Call:** `richardson_zaki_exponent(re, wall_ratio)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `richardson_zaki_exponent_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | no unit | the particle Reynolds number | It must be finite and 0 or more. |
  | `wall_ratio` | number | no unit | particle diameter divided by tube diameter | It must be 0 or more and less than 1. |

- **Result:** a Perl number. The exponent `n` (no unit). The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: `re` or `wall_ratio` is not finite or is out of its limits. Correct the input value.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(richardson_zaki_exponent richardson_zaki_exponent_f32);
  printf "%.6g\n", richardson_zaki_exponent(10, 0.05);
  printf "%.6g\n", richardson_zaki_exponent_f32(10, 0.05);
  ```

  ```text
  4.24966
  4.24966
  ```
- **Method:** It uses the published Richardson and Zaki fit.

### `garside_al_dibouni_exponent`

**In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Garside and Al-Dibouni.

- **Call:** `garside_al_dibouni_exponent(re)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `garside_al_dibouni_exponent_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | no unit | the particle Reynolds number | It must be finite and 0 or more. |

- **Result:** a Perl number. The exponent `n` (no unit). The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: `re` is not finite or is negative. Correct the input value.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(garside_al_dibouni_exponent garside_al_dibouni_exponent_f32);
  printf "%.6g\n", garside_al_dibouni_exponent(10);
  printf "%.6g\n", garside_al_dibouni_exponent_f32(10);
  ```

  ```text
  4.03755
  4.03755
  ```
- **Method:** It uses the published Garside and Al-Dibouni fit.

### `rowe_exponent`

**In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Rowe.

- **Call:** `rowe_exponent(re)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `rowe_exponent_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | no unit | the particle Reynolds number | It must be finite and 0 or more. |

- **Result:** a Perl number. The exponent `n` (no unit). The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: `re` is not finite or is negative. Correct the input value.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(rowe_exponent rowe_exponent_f32);
  printf "%.6g\n", rowe_exponent(10);
  printf "%.6g\n", rowe_exponent_f32(10);
  ```

  ```text
  3.53087
  3.53087
  ```
- **Method:** It uses the published Rowe fit.

### `hindered_settling_velocity`

**In plain words:** Tells you how fast a particle settles in a crowd, when you know how fast it settles alone.

- **Call:** `hindered_settling_velocity(v_terminal, voidage, n)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `hindered_settling_velocity_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `v_terminal` | number | m/s | the speed of one particle alone | It must be finite. |
  | `voidage` | number | no unit | the part of the volume that is fluid | It must be more than 0 and at most 1. |
  | `n` | number | no unit | the exponent from one of the exponent functions | It must be 0 or more. |

- **Result:** a Perl number. The hindered speed, in m/s. The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: An input is not finite or is out of its limits. Correct the input value.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(hindered_settling_velocity hindered_settling_velocity_f32);
  printf "%.6g\n", hindered_settling_velocity(0.05, 0.5, 4.0);
  printf "%.6g\n", hindered_settling_velocity_f32(0.05, 0.5, 4.0);
  ```

  ```text
  0.003125
  0.003125
  ```
- **Method:** It multiplies the single-particle speed by the voidage to the power `n`.

### `expanded_bed_voidage`

**In plain words:** Tells you how open a bed of particles becomes when fluid flows up through it at a given speed.

- **Call:** `expanded_bed_voidage(velocity, v_terminal, n)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `expanded_bed_voidage_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `velocity` | number | m/s | the upward fluid speed | It must be finite and 0 or more. |
  | `v_terminal` | number | m/s | the speed of one particle alone | It must be more than 0. |
  | `n` | number | no unit | the exponent | It must be more than 0. |

- **Result:** a Perl number. The voidage (no unit). The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: An input is not finite or is out of its limits. Correct the input value.
  - `NoValue`: `velocity` is above `v_terminal`. Use smaller, or less extreme, input values.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(expanded_bed_voidage expanded_bed_voidage_f32);
  printf "%.6g\n", expanded_bed_voidage(0.02, 0.05, 4.0);
  printf "%.6g\n", expanded_bed_voidage_f32(0.02, 0.05, 4.0);
  ```

  ```text
  0.795271
  0.795271
  ```
- **Method:** It reverses the hindered settling formula: the voidage is the speed ratio to the power 1 over `n`.

### `francis_wall_factor`

**In plain words:** Tells you how much a tube wall slows a falling sphere. The answer is a factor from 0 to 1 that you multiply with the speed in an unbounded fluid.

- **Call:** `francis_wall_factor(wall_ratio)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `francis_wall_factor_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `wall_ratio` | number | no unit | particle diameter divided by tube diameter | It must be 0 or more and less than 1. |

- **Result:** a Perl number. The wall factor (no unit): the speed in the tube divided by the speed in an unbounded fluid. The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: `wall_ratio` is not finite, is below 0, or is 1 or more. Correct the input value.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(francis_wall_factor francis_wall_factor_f32);
  printf "%.6g\n", francis_wall_factor(0.1);
  printf "%.6g\n", francis_wall_factor_f32(0.1);
  ```

  ```text
  0.797095
  0.797095
  ```
- **Method:** It uses the Francis form, ((1 - l) / (1 - 0.475 l))^4, where l is `wall_ratio`.

### `haberman_sayre_wall_factor`

**In plain words:** Tells you how much a tube wall slows a falling sphere, with the Haberman-Sayre form. Use it as a second opinion next to the Francis factor.

- **Call:** `haberman_sayre_wall_factor(wall_ratio)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `haberman_sayre_wall_factor_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `wall_ratio` | number | no unit | particle diameter divided by tube diameter | It must be 0 or more and less than 1. |

- **Result:** a Perl number. The wall factor (no unit): the speed in the tube divided by the speed in an unbounded fluid. The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: `wall_ratio` is not finite, is below 0, or is 1 or more. Correct the input value.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(haberman_sayre_wall_factor haberman_sayre_wall_factor_f32);
  printf "%.6g\n", haberman_sayre_wall_factor(0.1);
  printf "%.6g\n", haberman_sayre_wall_factor_f32(0.1);
  ```

  ```text
  0.791576
  0.791576
  ```
- **Method:** It evaluates the Haberman-Sayre polynomial in l and divides it by 1 - 0.75857 l^5, where l is `wall_ratio`.

### `munroe_wall_factor`

**In plain words:** Tells you how much a tube wall slows a falling sphere, with the Munroe form. This form is the simplest of the wall factors.

- **Call:** `munroe_wall_factor(wall_ratio)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `munroe_wall_factor_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `wall_ratio` | number | no unit | particle diameter divided by tube diameter | It must be 0 or more and less than 1. |

- **Result:** a Perl number. The wall factor (no unit): the speed in the tube divided by the speed in an unbounded fluid. The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: `wall_ratio` is not finite, is below 0, or is 1 or more. Correct the input value.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(munroe_wall_factor munroe_wall_factor_f32);
  printf "%.6g\n", munroe_wall_factor(0.1);
  printf "%.6g\n", munroe_wall_factor_f32(0.1);
  ```

  ```text
  0.968377
  0.968377
  ```
- **Method:** It gives 1 - l^1.5, where l is `wall_ratio`.

### `di_felice_wall_factor`

**In plain words:** Tells you how much a tube wall slows a falling sphere, with a form that also depends on the Reynolds number.

- **Call:** `di_felice_wall_factor(re, wall_ratio)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `di_felice_wall_factor_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | no unit | the particle Reynolds number | It must be 0 or more. |
  | `wall_ratio` | number | no unit | particle diameter divided by tube diameter | It must be 0 or more and less than 1. |

- **Result:** a Perl number. The wall factor (no unit): the speed in the tube divided by the speed in an unbounded fluid. The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: An input is not finite, `re` is below 0, or `wall_ratio` is below 0 or 1 or more. Correct the input value.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(di_felice_wall_factor di_felice_wall_factor_f32);
  printf "%.6g\n", di_felice_wall_factor(10, 0.1);
  printf "%.6g\n", di_felice_wall_factor_f32(10, 0.1);
  ```

  ```text
  0.861575
  0.861575
  ```
- **Method:** It uses the Di Felice form, ((1 - l) / (1 - 0.33 l))^((3.3 + 0.085 Re) / (1 + 0.1 Re)).

## Packed bed pressure drop

### `ergun_pressure_gradient`

**In plain words:** Tells you how much pressure you lose for each metre of a packed bed. Use it to size a pump or a column.

- **Call:** `ergun_pressure_gradient(diameter, voidage, velocity, rho_fluid, mu)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `ergun_pressure_gradient_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number | m | grain diameter | It must be more than 0. |
  | `voidage` | number | no unit | the part of the bed volume that is empty | It must be more than 0 and less than 1. |
  | `velocity` | number | m/s | speed of the fluid if the bed were empty | It must be 0 or more. |
  | `rho_fluid` | number | kg/m^3 | fluid density | It must be more than 0. |
  | `mu` | number | Pa s | fluid viscosity | It must be more than 0. |

- **Result:** a Perl number. The pressure drop for each metre of bed, in Pa/m. The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: An input is not finite or is out of its limits. Correct the input value.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(ergun_pressure_gradient ergun_pressure_gradient_f32);
  printf "%.6g\n", ergun_pressure_gradient(0.001, 0.4, 0.01, 1000, 0.001);
  printf "%.6g\n", ergun_pressure_gradient_f32(0.001, 0.4, 0.01, 1000, 0.001);
  ```

  ```text
  10078.1
  10078.1
  ```
- **Method:** It adds a viscous term and an inertial term (the Ergun equation).

### `kta_pressure_gradient`

**In plain words:** Tells you the pressure loss for each metre of a packed bed, with the KTA rule. Use it for beds with a voidage in a narrow band.

- **Call:** `kta_pressure_gradient(diameter, voidage, velocity, rho_fluid, mu)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `kta_pressure_gradient_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number | m | grain diameter | It must be more than 0. |
  | `voidage` | number | no unit | the part of the bed volume that is empty | It must be more than 0 and less than 1. |
  | `velocity` | number | m/s | speed of the fluid if the bed were empty | It must be 0 or more. |
  | `rho_fluid` | number | kg/m^3 | fluid density | It must be more than 0. |
  | `mu` | number | Pa s | fluid viscosity | It must be more than 0. |

- **Result:** a Perl number. The pressure drop for each metre of bed, in Pa/m. The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: An input is not finite or is out of its limits. Correct the input value.
  - `OutOfRange`: `voidage` is below 0.36 or above 0.42. Use an input inside the range of the method, or use another function.
  - Any error class: The bed Reynolds number is outside 1 to 1e5 (`OutOfRange`, named `velocity`). The error object is thrown unchanged. Correct the drag function.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(kta_pressure_gradient kta_pressure_gradient_f32);
  printf "%.6g\n", kta_pressure_gradient(0.001, 0.4, 0.01, 1000, 0.001);
  printf "%.6g\n", kta_pressure_gradient_f32(0.001, 0.4, 0.01, 1000, 0.001);
  ```

  ```text
  11122.8
  11122.8
  ```
- **Method:** It uses the KTA correlation.

### `kozeny_carman_pressure_gradient`

**In plain words:** Tells you the pressure loss for each metre of a packed bed when the flow is slow.

- **Call:** `kozeny_carman_pressure_gradient(diameter, voidage, velocity, rho_fluid, mu)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `kozeny_carman_pressure_gradient_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number | m | grain diameter | It must be more than 0. |
  | `voidage` | number | no unit | the part of the bed volume that is empty | It must be more than 0 and less than 1. |
  | `velocity` | number | m/s | speed of the fluid if the bed were empty | It must be 0 or more. |
  | `rho_fluid` | number | kg/m^3 | fluid density | It must be more than 0. |
  | `mu` | number | Pa s | fluid viscosity | It must be more than 0. |

- **Result:** a Perl number. The pressure drop for each metre of bed, in Pa/m. The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: An input is not finite or is out of its limits. Correct the input value.
  - Any error class: The bed Reynolds number is above 10 (`OutOfRange`, named `velocity`). The error object is thrown unchanged. Correct the drag function.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(kozeny_carman_pressure_gradient kozeny_carman_pressure_gradient_f32);
  printf "%.6g\n", kozeny_carman_pressure_gradient(0.001, 0.4, 0.0001, 1000, 0.001);
  printf "%.6g\n", kozeny_carman_pressure_gradient_f32(0.001, 0.4, 0.0001, 1000, 0.001);
  ```

  ```text
  101.25
  101.25
  ```
- **Method:** It uses the Kozeny-Carman equation, which holds for slow flow.

### `ergun_superficial_velocity`

**In plain words:** Tells you how fast the fluid can flow through a packed bed for a pressure loss that you allow.

- **Call:** `ergun_superficial_velocity(diameter, voidage, gradient, rho_fluid, mu)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `ergun_superficial_velocity_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number | m | grain diameter | It must be more than 0. |
  | `voidage` | number | no unit | the part of the bed volume that is empty | It must be more than 0 and less than 1. |
  | `gradient` | number | Pa/m | the allowed pressure drop for each metre | It must be 0 or more. |
  | `rho_fluid` | number | kg/m^3 | fluid density | It must be more than 0. |
  | `mu` | number | Pa s | fluid viscosity | It must be more than 0. |

- **Result:** a Perl number. The speed of the fluid if the bed were empty, in m/s. The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: An input is not finite or is out of its limits. Correct the input value.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(ergun_superficial_velocity ergun_superficial_velocity_f32);
  printf "%.6g\n", ergun_superficial_velocity(0.001, 0.4, 10000, 1000, 0.001);
  printf "%.6g\n", ergun_superficial_velocity_f32(0.001, 0.4, 10000, 1000, 0.001);
  ```

  ```text
  0.00993327
  0.00993327
  ```
- **Method:** It solves the Ergun equation for the speed.

## Minimum fluidization

### `ergun_minimum_fluidization_reynolds`

**In plain words:** Tells you at which flow the bed starts to float, when you know the grain shape and the bed voidage.

- **Call:** `ergun_minimum_fluidization_reynolds(ar, voidage, sphericity)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `ergun_minimum_fluidization_reynolds_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ar` | number | no unit | the Archimedes number | It must be finite and 0 or more. |
  | `voidage` | number | no unit | the empty part of the bed at that point | It must be more than 0 and less than 1. |
  | `sphericity` | number | no unit | how close the grain is to a sphere | It must be more than 0 and at most 1. |

- **Result:** a Perl number. The Reynolds number at minimum fluidization (no unit). The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: An input is not finite or is out of its limits. Correct the input value.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(ergun_minimum_fluidization_reynolds ergun_minimum_fluidization_reynolds_f32);
  printf "%.6g\n", ergun_minimum_fluidization_reynolds(100000, 0.4, 0.8);
  printf "%.6g\n", ergun_minimum_fluidization_reynolds_f32(100000, 0.4, 0.8);
  ```

  ```text
  30.7768
  30.7768
  ```
- **Method:** It solves the Ergun balance between the weight of the bed and the pressure drop.

### `wen_yu_minimum_fluidization_reynolds`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Wen and Yu. You only need the Archimedes number.

- **Call:** `wen_yu_minimum_fluidization_reynolds(ar)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `wen_yu_minimum_fluidization_reynolds_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ar` | number | no unit | the Archimedes number | It must be finite and 0 or more. |

- **Result:** a Perl number. The Reynolds number at minimum fluidization (no unit). The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: `ar` is not finite or is negative. Correct the input value.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(wen_yu_minimum_fluidization_reynolds wen_yu_minimum_fluidization_reynolds_f32);
  printf "%.6g\n", wen_yu_minimum_fluidization_reynolds(100000);
  printf "%.6g\n", wen_yu_minimum_fluidization_reynolds_f32(100000);
  ```

  ```text
  38.5197
  38.5197
  ```
- **Method:** It uses a published curve fit.

### `chitester_minimum_fluidization_reynolds`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Chitester and others. You only need the Archimedes number.

- **Call:** `chitester_minimum_fluidization_reynolds(ar)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `chitester_minimum_fluidization_reynolds_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ar` | number | no unit | the Archimedes number | It must be finite and 0 or more. |

- **Result:** a Perl number. The Reynolds number at minimum fluidization (no unit). The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: `ar` is not finite or is negative. Correct the input value.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(chitester_minimum_fluidization_reynolds chitester_minimum_fluidization_reynolds_f32);
  printf "%.6g\n", chitester_minimum_fluidization_reynolds(100000);
  printf "%.6g\n", chitester_minimum_fluidization_reynolds_f32(100000);
  ```

  ```text
  47.219
  47.219
  ```
- **Method:** It uses a published curve fit.

### `grace_minimum_fluidization_reynolds`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Grace. You only need the Archimedes number.

- **Call:** `grace_minimum_fluidization_reynolds(ar)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `grace_minimum_fluidization_reynolds_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ar` | number | no unit | the Archimedes number | It must be finite and 0 or more. |

- **Result:** a Perl number. The Reynolds number at minimum fluidization (no unit). The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: `ar` is not finite or is negative. Correct the input value.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(grace_minimum_fluidization_reynolds grace_minimum_fluidization_reynolds_f32);
  printf "%.6g\n", grace_minimum_fluidization_reynolds(100000);
  printf "%.6g\n", grace_minimum_fluidization_reynolds_f32(100000);
  ```

  ```text
  42.2251
  42.2251
  ```
- **Method:** It uses a published curve fit.

## Non-Newtonian fluids, bubbles and random beds

The history force and the trajectory step of the Rust crate are not in the C library, so Perl does not have them.

### `power_law_particle_reynolds_number`

Gives the particle Reynolds number in a power-law fluid.

- **Call:** `power_law_particle_reynolds_number(velocity, diameter, rho_fluid, consistency, flow_index)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `power_law_particle_reynolds_number_f32(...)`. Both return one Perl number.
- **Input** `velocity`: velocity (unit: m/s). It must be finite.
- **Input** `diameter`: particle diameter (unit: m). It must be more than 0.
- **Input** `rho_fluid`: fluid density (unit: kg/m^3). It must be more than 0.
- **Input** `consistency`: consistency of the power-law fluid (unit: Pa s^n). It must be more than 0.
- **Input** `flow_index`: flow index n (unit: no unit). It must be more than 0.
- **Returns:** No unit.
- **Errors:** `InvalidInput`, `OutOfRange`, `NoValue`.

```perl
use Math::RiceMath::FluidParticles qw(power_law_particle_reynolds_number power_law_particle_reynolds_number_f32);
printf "%.6g\n", power_law_particle_reynolds_number(0.01, 0.001, 1000, 1, 0.8);
printf "%.6g\n", power_law_particle_reynolds_number_f32(0.01, 0.001, 1000, 1, 0.8);
```

### `power_law_drag_coefficient_amu`

Gives the creeping-flow drag coefficient in a power-law fluid (Acharya and others).

- **Call:** `power_law_drag_coefficient_amu(re, flow_index)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `power_law_drag_coefficient_amu_f32(...)`. Both return one Perl number.
- **Input** `re`: Reynolds number (unit: no unit). It must be more than 0 and at most 1.
- **Input** `flow_index`: flow index n (unit: no unit). It must be from 0.1 to 1.
- **Returns:** Dimensionless factor.
- **Errors:** `InvalidInput`, `OutOfRange`, `NoValue`.

```perl
use Math::RiceMath::FluidParticles qw(power_law_drag_coefficient_amu power_law_drag_coefficient_amu_f32);
printf "%.6g\n", power_law_drag_coefficient_amu(0.5, 0.8);
printf "%.6g\n", power_law_drag_coefficient_amu_f32(0.5, 0.8);
```

### `power_law_drag_coefficient_kmy`

Gives the creeping-flow drag coefficient in a power-law fluid (Kawase and Moo-Young).

- **Call:** `power_law_drag_coefficient_kmy(re, flow_index)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `power_law_drag_coefficient_kmy_f32(...)`. Both return one Perl number.
- **Input** `re`: Reynolds number (unit: no unit). It must be more than 0 and at most 1.
- **Input** `flow_index`: flow index n (unit: no unit). It must be from 0.1 to 1.
- **Returns:** Dimensionless factor.
- **Errors:** `InvalidInput`, `OutOfRange`, `NoValue`.

```perl
use Math::RiceMath::FluidParticles qw(power_law_drag_coefficient_kmy power_law_drag_coefficient_kmy_f32);
printf "%.6g\n", power_law_drag_coefficient_kmy(0.5, 0.8);
printf "%.6g\n", power_law_drag_coefficient_kmy_f32(0.5, 0.8);
```

### `power_law_terminal_velocity_amu`

Gives the creeping terminal velocity in a power-law fluid (Acharya and others).

- **Call:** `power_law_terminal_velocity_amu(diameter, rho_particle, rho_fluid, consistency, flow_index, g)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `power_law_terminal_velocity_amu_f32(...)`. Both return one Perl number.
- **Input** `diameter`: particle diameter (unit: m). It must be more than 0.
- **Input** `rho_particle`: particle density (unit: kg/m^3). It must be more than 0.
- **Input** `rho_fluid`: fluid density (unit: kg/m^3). It must be more than 0.
- **Input** `consistency`: consistency of the power-law fluid (unit: Pa s^n). It must be more than 0.
- **Input** `flow_index`: flow index n (unit: no unit). It must be from 0.1 to 1.
- **Input** `g`: gravity (unit: m/s^2). It must be more than 0.
- **Returns:** Speed (m/s).
- **Errors:** `InvalidInput`, `OutOfRange`, `NoValue`.

```perl
use Math::RiceMath::FluidParticles qw(power_law_terminal_velocity_amu power_law_terminal_velocity_amu_f32);
printf "%.6g\n", power_law_terminal_velocity_amu(0.001, 2500, 1000, 1, 0.8, 9.81);
printf "%.6g\n", power_law_terminal_velocity_amu_f32(0.001, 2500, 1000, 1, 0.8, 9.81);
```

### `power_law_terminal_velocity_kmy`

Gives the creeping terminal velocity in a power-law fluid (Kawase and Moo-Young).

- **Call:** `power_law_terminal_velocity_kmy(diameter, rho_particle, rho_fluid, consistency, flow_index, g)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `power_law_terminal_velocity_kmy_f32(...)`. Both return one Perl number.
- **Input** `diameter`: particle diameter (unit: m). It must be more than 0.
- **Input** `rho_particle`: particle density (unit: kg/m^3). It must be more than 0.
- **Input** `rho_fluid`: fluid density (unit: kg/m^3). It must be more than 0.
- **Input** `consistency`: consistency of the power-law fluid (unit: Pa s^n). It must be more than 0.
- **Input** `flow_index`: flow index n (unit: no unit). It must be from 0.1 to 1.
- **Input** `g`: gravity (unit: m/s^2). It must be more than 0.
- **Returns:** Speed (m/s).
- **Errors:** `InvalidInput`, `OutOfRange`, `NoValue`.

```perl
use Math::RiceMath::FluidParticles qw(power_law_terminal_velocity_kmy power_law_terminal_velocity_kmy_f32);
printf "%.6g\n", power_law_terminal_velocity_kmy(0.001, 2500, 1000, 1, 0.8, 9.81);
printf "%.6g\n", power_law_terminal_velocity_kmy_f32(0.001, 2500, 1000, 1, 0.8, 9.81);
```

### `gravity_yield_number`

Gives the gravity yield number of a sphere. The two densities must differ.

- **Call:** `gravity_yield_number(yield_stress, diameter, rho_particle, rho_fluid, g)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `gravity_yield_number_f32(...)`. Both return one Perl number.
- **Input** `yield_stress`: yield stress (unit: Pa). It must be at least 0.
- **Input** `diameter`: particle diameter (unit: m). It must be more than 0.
- **Input** `rho_particle`: particle density (unit: kg/m^3). It must be more than 0.
- **Input** `rho_fluid`: fluid density (unit: kg/m^3). It must be more than 0.
- **Input** `g`: gravity (unit: m/s^2). It must be more than 0.
- **Returns:** No unit.
- **Errors:** `InvalidInput`, `OutOfRange`, `NoValue`.

```perl
use Math::RiceMath::FluidParticles qw(gravity_yield_number gravity_yield_number_f32);
printf "%.6g\n", gravity_yield_number(5, 0.001, 2500, 1000, 9.81);
printf "%.6g\n", gravity_yield_number_f32(5, 0.001, 2500, 1000, 9.81);
```

### `eotvos_number`

Gives the Eotvos number.

- **Call:** `eotvos_number(diameter, rho_particle, rho_fluid, surface_tension, g)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `eotvos_number_f32(...)`. Both return one Perl number.
- **Input** `diameter`: particle diameter (unit: m). It must be more than 0.
- **Input** `rho_particle`: particle density (unit: kg/m^3). It must be more than 0.
- **Input** `rho_fluid`: fluid density (unit: kg/m^3). It must be more than 0.
- **Input** `surface_tension`: surface tension (unit: N/m). It must be more than 0.
- **Input** `g`: gravity (unit: m/s^2). It must be more than 0.
- **Returns:** No unit.
- **Errors:** `InvalidInput`, `OutOfRange`, `NoValue`.

```perl
use Math::RiceMath::FluidParticles qw(eotvos_number eotvos_number_f32);
printf "%.6g\n", eotvos_number(0.001, 2500, 1000, 0.072, 9.81);
printf "%.6g\n", eotvos_number_f32(0.001, 2500, 1000, 0.072, 9.81);
```

### `morton_number`

Gives the Morton number.

- **Call:** `morton_number(rho_particle, rho_fluid, mu, surface_tension, g)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `morton_number_f32(...)`. Both return one Perl number.
- **Input** `rho_particle`: particle density (unit: kg/m^3). It must be more than 0.
- **Input** `rho_fluid`: fluid density (unit: kg/m^3). It must be more than 0.
- **Input** `mu`: viscosity of the continuous phase (unit: Pa s). It must be more than 0.
- **Input** `surface_tension`: surface tension (unit: N/m). It must be more than 0.
- **Input** `g`: gravity (unit: m/s^2). It must be more than 0.
- **Returns:** No unit.
- **Errors:** `InvalidInput`, `OutOfRange`, `NoValue`.

```perl
use Math::RiceMath::FluidParticles qw(morton_number morton_number_f32);
printf "%.6g\n", morton_number(2500, 1000, 0.001, 0.072, 9.81);
printf "%.6g\n", morton_number_f32(2500, 1000, 0.001, 0.072, 9.81);
```

### `mendelson_bubble_velocity`

Gives the bubble rise velocity of Mendelson.

- **Call:** `mendelson_bubble_velocity(diameter, rho_fluid, surface_tension, g)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `mendelson_bubble_velocity_f32(...)`. Both return one Perl number.
- **Input** `diameter`: particle diameter (unit: m). It must be more than 0.
- **Input** `rho_fluid`: fluid density (unit: kg/m^3). It must be more than 0.
- **Input** `surface_tension`: surface tension (unit: N/m). It must be more than 0.
- **Input** `g`: gravity (unit: m/s^2). It must be more than 0.
- **Returns:** Speed (m/s).
- **Errors:** `InvalidInput`, `OutOfRange`, `NoValue`.

```perl
use Math::RiceMath::FluidParticles qw(mendelson_bubble_velocity mendelson_bubble_velocity_f32);
printf "%.6g\n", mendelson_bubble_velocity(0.001, 1000, 0.072, 9.81);
printf "%.6g\n", mendelson_bubble_velocity_f32(0.001, 1000, 0.072, 9.81);
```

### `davies_taylor_bubble_velocity`

Gives the rise velocity of a spherical-cap bubble.

- **Call:** `davies_taylor_bubble_velocity(curvature_radius, g)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `davies_taylor_bubble_velocity_f32(...)`. Both return one Perl number.
- **Input** `curvature_radius`: radius of curvature of the cap (unit: m). It must be more than 0.
- **Input** `g`: gravity (unit: m/s^2). It must be more than 0.
- **Returns:** Speed (m/s).
- **Errors:** `InvalidInput`, `OutOfRange`, `NoValue`.

```perl
use Math::RiceMath::FluidParticles qw(davies_taylor_bubble_velocity davies_taylor_bubble_velocity_f32);
printf "%.6g\n", davies_taylor_bubble_velocity(0.02, 9.81);
printf "%.6g\n", davies_taylor_bubble_velocity_f32(0.02, 9.81);
```

### `bubble_drag_coefficient_tomiyama_clean`

Gives the bubble drag coefficient of Tomiyama for a pure system.

- **Call:** `bubble_drag_coefficient_tomiyama_clean(re, eotvos)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `bubble_drag_coefficient_tomiyama_clean_f32(...)`. Both return one Perl number.
- **Input** `re`: Reynolds number (unit: no unit). It must be more than 0.
- **Input** `eotvos`: Eotvos number (unit: no unit). It must be at least 0.
- **Returns:** Dimensionless factor.
- **Errors:** `InvalidInput`, `OutOfRange`, `NoValue`.

```perl
use Math::RiceMath::FluidParticles qw(bubble_drag_coefficient_tomiyama_clean bubble_drag_coefficient_tomiyama_clean_f32);
printf "%.6g\n", bubble_drag_coefficient_tomiyama_clean(100, 4);
printf "%.6g\n", bubble_drag_coefficient_tomiyama_clean_f32(100, 4);
```

### `bubble_drag_coefficient_tomiyama_contaminated`

Gives the bubble drag coefficient of Tomiyama for a contaminated system.

- **Call:** `bubble_drag_coefficient_tomiyama_contaminated(re, eotvos)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `bubble_drag_coefficient_tomiyama_contaminated_f32(...)`. Both return one Perl number.
- **Input** `re`: Reynolds number (unit: no unit). It must be more than 0.
- **Input** `eotvos`: Eotvos number (unit: no unit). It must be at least 0.
- **Returns:** Dimensionless factor.
- **Errors:** `InvalidInput`, `OutOfRange`, `NoValue`.

```perl
use Math::RiceMath::FluidParticles qw(bubble_drag_coefficient_tomiyama_contaminated bubble_drag_coefficient_tomiyama_contaminated_f32);
printf "%.6g\n", bubble_drag_coefficient_tomiyama_contaminated(100, 4);
printf "%.6g\n", bubble_drag_coefficient_tomiyama_contaminated_f32(100, 4);
```

### `distorted_drag_coefficient_ishii_zuber`

Gives the drag coefficient of a distorted bubble or drop (Ishii and Zuber).

- **Call:** `distorted_drag_coefficient_ishii_zuber(eotvos)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `distorted_drag_coefficient_ishii_zuber_f32(...)`. Both return one Perl number.
- **Input** `eotvos`: Eotvos number (unit: no unit). It must be more than 0.
- **Returns:** Dimensionless factor.
- **Errors:** `InvalidInput`, `OutOfRange`, `NoValue`.

```perl
use Math::RiceMath::FluidParticles qw(distorted_drag_coefficient_ishii_zuber distorted_drag_coefficient_ishii_zuber_f32);
printf "%.6g\n", distorted_drag_coefficient_ishii_zuber(4);
printf "%.6g\n", distorted_drag_coefficient_ishii_zuber_f32(4);
```

### `grace_terminal_velocity`

Gives the terminal velocity of a bubble or drop by the correlation of Grace. It needs Mo < 1e-3, Eo < 40, H > 2 and Re > 0.1.

- **Call:** `grace_terminal_velocity(diameter, rho_particle, rho_fluid, mu, surface_tension, g)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `grace_terminal_velocity_f32(...)`. Both return one Perl number.
- **Input** `diameter`: particle diameter (unit: m). It must be more than 0.
- **Input** `rho_particle`: particle density (unit: kg/m^3). It must be more than 0.
- **Input** `rho_fluid`: fluid density (unit: kg/m^3). It must be more than 0.
- **Input** `mu`: viscosity of the continuous phase (unit: Pa s). It must be more than 0.
- **Input** `surface_tension`: surface tension (unit: N/m). It must be more than 0.
- **Input** `g`: gravity (unit: m/s^2). It must be more than 0.
- **Returns:** Speed (m/s).
- **Errors:** `InvalidInput`, `OutOfRange`, `NoValue`.

```perl
use Math::RiceMath::FluidParticles qw(grace_terminal_velocity grace_terminal_velocity_f32);
printf "%.6g\n", grace_terminal_velocity(0.005, 1.2, 998, 0.001, 0.072, 9.81);
printf "%.6g\n", grace_terminal_velocity_f32(0.005, 1.2, 998, 0.001, 0.072, 9.81);
```

### `random_bed_voidage_jeschar`

Gives the voidage of a random bed of spheres (Jeschar).

- **Call:** `random_bed_voidage_jeschar(diameter_ratio)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `random_bed_voidage_jeschar_f32(...)`. Both return one Perl number.
- **Input** `diameter_ratio`: particle diameter over vessel diameter (unit: no unit). It must be more than 0 and at most 0.5.
- **Returns:** Voidage (no unit).
- **Errors:** `InvalidInput`, `OutOfRange`, `NoValue`.

```perl
use Math::RiceMath::FluidParticles qw(random_bed_voidage_jeschar random_bed_voidage_jeschar_f32);
printf "%.6g\n", random_bed_voidage_jeschar(0.1);
printf "%.6g\n", random_bed_voidage_jeschar_f32(0.1);
```

### `random_bed_voidage_dixon`

Gives the voidage of a random bed of spheres (Dixon).

- **Call:** `random_bed_voidage_dixon(diameter_ratio)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `random_bed_voidage_dixon_f32(...)`. Both return one Perl number.
- **Input** `diameter_ratio`: particle diameter over vessel diameter (unit: no unit). It must be more than 0 and at most 0.5.
- **Returns:** Voidage (no unit).
- **Errors:** `InvalidInput`, `OutOfRange`, `NoValue`.

```perl
use Math::RiceMath::FluidParticles qw(random_bed_voidage_dixon random_bed_voidage_dixon_f32);
printf "%.6g\n", random_bed_voidage_dixon(0.1);
printf "%.6g\n", random_bed_voidage_dixon_f32(0.1);
```

### `almedeij_drag_coefficient`

Gives the drag coefficient of a sphere with the fit of Almedeij.

- **Call:** `almedeij_drag_coefficient(re)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `almedeij_drag_coefficient_f32(...)`. Both return one Perl number.
- **Input** `re`: the particle Reynolds number (unit: no unit). It must be finite, more than 0, and at most 1e6.
- **Returns:** Drag coefficient Cd.
- **Errors:** `InvalidInput`, `OutOfRange`, `NoValue`.

```perl
use Math::RiceMath::FluidParticles qw(almedeij_drag_coefficient almedeij_drag_coefficient_f32);
printf "%.6g\n", almedeij_drag_coefficient(100);
printf "%.6g\n", almedeij_drag_coefficient_f32(100);
```

### `ceylan_drag_coefficient`

Gives the drag coefficient of a sphere with the fit of Ceylan.

- **Call:** `ceylan_drag_coefficient(re)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `ceylan_drag_coefficient_f32(...)`. Both return one Perl number.
- **Input** `re`: the particle Reynolds number (unit: no unit). It must be finite, at least 0.1, and at most 1e6.
- **Returns:** Drag coefficient Cd.
- **Errors:** `InvalidInput`, `OutOfRange`, `NoValue`.

```perl
use Math::RiceMath::FluidParticles qw(ceylan_drag_coefficient ceylan_drag_coefficient_f32);
printf "%.6g\n", ceylan_drag_coefficient(100);
printf "%.6g\n", ceylan_drag_coefficient_f32(100);
```

### `engelund_hansen_drag_coefficient`

Gives the drag coefficient of a sphere with the form of Engelund and Hansen.

- **Call:** `engelund_hansen_drag_coefficient(re)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `engelund_hansen_drag_coefficient_f32(...)`. Both return one Perl number.
- **Input** `re`: the particle Reynolds number (unit: no unit). It must be finite and more than 0.
- **Returns:** Drag coefficient Cd.
- **Errors:** `InvalidInput`, `OutOfRange`, `NoValue`.

```perl
use Math::RiceMath::FluidParticles qw(engelund_hansen_drag_coefficient engelund_hansen_drag_coefficient_f32);
printf "%.6g\n", engelund_hansen_drag_coefficient(100);
printf "%.6g\n", engelund_hansen_drag_coefficient_f32(100);
```

### `graf_drag_coefficient`

Gives the drag coefficient of a sphere with the form of Graf.

- **Call:** `graf_drag_coefficient(re)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `graf_drag_coefficient_f32(...)`. Both return one Perl number.
- **Input** `re`: the particle Reynolds number (unit: no unit). It must be finite and more than 0.
- **Returns:** Drag coefficient Cd.
- **Errors:** `InvalidInput`, `OutOfRange`, `NoValue`.

```perl
use Math::RiceMath::FluidParticles qw(graf_drag_coefficient graf_drag_coefficient_f32);
printf "%.6g\n", graf_drag_coefficient(100);
printf "%.6g\n", graf_drag_coefficient_f32(100);
```

### `mikhailov_freire_drag_coefficient`

Gives the drag coefficient of a sphere with the fit of Mikhailov and Freire.

- **Call:** `mikhailov_freire_drag_coefficient(re)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `mikhailov_freire_drag_coefficient_f32(...)`. Both return one Perl number.
- **Input** `re`: the particle Reynolds number (unit: no unit). It must be finite and more than 0.
- **Returns:** Drag coefficient Cd.
- **Errors:** `InvalidInput`, `OutOfRange`, `NoValue`.

```perl
use Math::RiceMath::FluidParticles qw(mikhailov_freire_drag_coefficient mikhailov_freire_drag_coefficient_f32);
printf "%.6g\n", mikhailov_freire_drag_coefficient(100);
printf "%.6g\n", mikhailov_freire_drag_coefficient_f32(100);
```

### `wen_yu_voidage_inertial`

Gives the voidage of a bed at minimum fluidization in the inertial limit (Wen and Yu).

- **Call:** `wen_yu_voidage_inertial(sphericity)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `wen_yu_voidage_inertial_f32(...)`. Both return one Perl number.
- **Input** `sphericity`: the sphericity of the particle (unit: no unit). It must be more than 0.0714 and at most 1.
- **Returns:** Voidage (no unit).
- **Errors:** `InvalidInput`, `OutOfRange`, `NoValue`.

```perl
use Math::RiceMath::FluidParticles qw(wen_yu_voidage_inertial wen_yu_voidage_inertial_f32);
printf "%.6g\n", wen_yu_voidage_inertial(0.8);
printf "%.6g\n", wen_yu_voidage_inertial_f32(0.8);
```

### `wen_yu_voidage_viscous`

Gives the voidage of a bed at minimum fluidization in the viscous limit (Wen and Yu).

- **Call:** `wen_yu_voidage_viscous(sphericity)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `wen_yu_voidage_viscous_f32(...)`. Both return one Perl number.
- **Input** `sphericity`: the sphericity of the particle (unit: no unit). It must be more than 0 and at most 1.
- **Returns:** Voidage (no unit).
- **Errors:** `InvalidInput`, `OutOfRange`, `NoValue`.

```perl
use Math::RiceMath::FluidParticles qw(wen_yu_voidage_viscous wen_yu_voidage_viscous_f32);
printf "%.6g\n", wen_yu_voidage_viscous(0.8);
printf "%.6g\n", wen_yu_voidage_viscous_f32(0.8);
```

### `fluidized_bed_pressure_drop`

Gives the pressure drop of a fluidized bed from the weight of the particles.

- **Call:** `fluidized_bed_pressure_drop(height, voidage, rho_particle, rho_fluid, g)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `fluidized_bed_pressure_drop_f32(...)`. Both return one Perl number.
- **Input** `height`: height of the bed (unit: m). It must be finite and more than 0.
- **Input** `voidage`: voidage of the bed (unit: no unit). It must be finite and more than 0 and less than 1.
- **Input** `rho_particle`: density of the particle (unit: kg/m3). It must be finite and more than rho_fluid.
- **Input** `rho_fluid`: density of the fluid (unit: kg/m3). It must be finite and more than 0.
- **Input** `g`: gravity (unit: m/s2). It must be finite and more than 0.
- **Returns:** Pressure drop (Pa).
- **Errors:** `InvalidInput`, `OutOfRange`, `NoValue`.

```perl
use Math::RiceMath::FluidParticles qw(fluidized_bed_pressure_drop fluidized_bed_pressure_drop_f32);
printf "%.6g\n", fluidized_bed_pressure_drop(1, 0.5, 2500, 1000, 9.81);
printf "%.6g\n", fluidized_bed_pressure_drop_f32(1, 0.5, 2500, 1000, 9.81);
```

### `bed_height_at_voidage`

Gives the height of an expanded bed at a new voidage.

- **Call:** `bed_height_at_voidage(height0, voidage0, voidage)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `bed_height_at_voidage_f32(...)`. Both return one Perl number.
- **Input** `height0`: height of the bed at the start (unit: m). It must be finite and more than 0.
- **Input** `voidage0`: voidage of the bed at the start (unit: no unit). It must be finite and more than 0 and less than 1.
- **Input** `voidage`: voidage of the bed (unit: no unit). It must be finite and more than 0 and less than 1.
- **Returns:** Bed height (m).
- **Errors:** `InvalidInput`, `OutOfRange`, `NoValue`.

```perl
use Math::RiceMath::FluidParticles qw(bed_height_at_voidage bed_height_at_voidage_f32);
printf "%.6g\n", bed_height_at_voidage(1, 0.4, 0.5);
printf "%.6g\n", bed_height_at_voidage_f32(1, 0.4, 0.5);
```

### `richardson_minimum_fluidization_reynolds`

Gives the Reynolds number at minimum fluidization with the fit of Richardson.

- **Call:** `richardson_minimum_fluidization_reynolds(ar)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `richardson_minimum_fluidization_reynolds_f32(...)`. Both return one Perl number.
- **Input** `ar`: the Archimedes number (unit: no unit). It must be finite and 0 or more.
- **Returns:** Minimum-fluidization Re.
- **Errors:** `InvalidInput`, `OutOfRange`, `NoValue`.

```perl
use Math::RiceMath::FluidParticles qw(richardson_minimum_fluidization_reynolds richardson_minimum_fluidization_reynolds_f32);
printf "%.6g\n", richardson_minimum_fluidization_reynolds(100000);
printf "%.6g\n", richardson_minimum_fluidization_reynolds_f32(100000);
```

### `saxena_vogel_minimum_fluidization_reynolds`

Gives the Reynolds number at minimum fluidization with the fit of Saxena and Vogel.

- **Call:** `saxena_vogel_minimum_fluidization_reynolds(ar)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `saxena_vogel_minimum_fluidization_reynolds_f32(...)`. Both return one Perl number.
- **Input** `ar`: the Archimedes number (unit: no unit). It must be finite and 0 or more.
- **Returns:** Minimum-fluidization Re.
- **Errors:** `InvalidInput`, `OutOfRange`, `NoValue`.

```perl
use Math::RiceMath::FluidParticles qw(saxena_vogel_minimum_fluidization_reynolds saxena_vogel_minimum_fluidization_reynolds_f32);
printf "%.6g\n", saxena_vogel_minimum_fluidization_reynolds(100000);
printf "%.6g\n", saxena_vogel_minimum_fluidization_reynolds_f32(100000);
```

### `babu_minimum_fluidization_reynolds`

Gives the Reynolds number at minimum fluidization with the fit of Babu.

- **Call:** `babu_minimum_fluidization_reynolds(ar)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `babu_minimum_fluidization_reynolds_f32(...)`. Both return one Perl number.
- **Input** `ar`: the Archimedes number (unit: no unit). It must be finite and 0 or more.
- **Returns:** Minimum-fluidization Re.
- **Errors:** `InvalidInput`, `OutOfRange`, `NoValue`.

```perl
use Math::RiceMath::FluidParticles qw(babu_minimum_fluidization_reynolds babu_minimum_fluidization_reynolds_f32);
printf "%.6g\n", babu_minimum_fluidization_reynolds(100000);
printf "%.6g\n", babu_minimum_fluidization_reynolds_f32(100000);
```

### `thonglimp_minimum_fluidization_reynolds`

Gives the Reynolds number at minimum fluidization with the fit of Thonglimp.

- **Call:** `thonglimp_minimum_fluidization_reynolds(ar)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `thonglimp_minimum_fluidization_reynolds_f32(...)`. Both return one Perl number.
- **Input** `ar`: the Archimedes number (unit: no unit). It must be finite and 0 or more.
- **Returns:** Minimum-fluidization Re.
- **Errors:** `InvalidInput`, `OutOfRange`, `NoValue`.

```perl
use Math::RiceMath::FluidParticles qw(thonglimp_minimum_fluidization_reynolds thonglimp_minimum_fluidization_reynolds_f32);
printf "%.6g\n", thonglimp_minimum_fluidization_reynolds(100000);
printf "%.6g\n", thonglimp_minimum_fluidization_reynolds_f32(100000);
```

### `basset_history_force`

Gives the Basset history force on a sphere from a list of past relative velocities. The f32 form is `basset_history_force_f32`.

- **Call:** `basset_history_force(\@relative_velocity, dt, diameter, rho_fluid, mu)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `basset_history_force_f32(...)`. Both return one Perl number.
- **Input** `relative_velocity`: array reference of relative velocities (unit: m/s). It must have 1 value or more.
- **Returns:** The history force (unit: N).
- **Errors:** `InvalidInput`, `NoValue`.

```perl
use Math::RiceMath::FluidParticles qw(basset_history_force basset_history_force_f32);
printf "%.6g\n", basset_history_force( [ 0.0, 0.01, 0.02 ], 0.01, 0.0001, 1000, 0.001 );
```

### `particle_trajectory_step`

Moves a sphere one time step in a plane. The state is `[x, y, vx, vy]`. The f32 form is `particle_trajectory_step_f32`.

- **Call:** `particle_trajectory_step(\@state, diameter, rho_particle, rho_fluid, mu, g, \@fluid_velocity, dt, drag)`. The single precision call is `particle_trajectory_step_f32(...)`. Both return an array reference with 4 numbers.
- **Input** `drag`: a code reference. It takes the Reynolds number and returns the drag coefficient. An exception in it does not cross the C call; it is thrown again when the call returns.
- **Errors:** `InvalidInput`, `NoValue`.

```perl
use Math::RiceMath::FluidParticles qw(particle_trajectory_step particle_trajectory_step_f32);
my $next = particle_trajectory_step( [ 0, 0, 0, 0 ], 0.0001, 2650, 1000, 0.001, 9.80665,
    [ 0, 0 ], 0.001, sub { 24 / $_[0] } );
```

## Choose the drag law

### `drag_coefficient`

**In plain words:** Gives the drag coefficient with the law that you choose. Use it when the law is a setting of your program.

- **Call:** `drag_coefficient(law, re)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `drag_coefficient_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `law` | name, code or array ref | no unit | the drag law (`DragLaw`) | Some laws carry a sphericity or other shape values. |
  | `re` | number | no unit | the particle Reynolds number | It must be more than 0 and in the range of the law. |

- **Result:** a Perl number. The drag coefficient `Cd` (no unit). The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: An input is not valid for the law. Correct the input value.
  - `OutOfRange`: An input is outside the range of the law. Use an input inside the range of the method, or use another function.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(drag_coefficient drag_coefficient_f32);
  printf "%.6g\n", drag_coefficient('schiller_naumann', 100);
  printf "%.6g\n", drag_coefficient_f32('schiller_naumann', 100);
  ```

  ```text
  1.09173
  1.09173
  ```
- **Method:** It calls the function of the law that you choose.

### `settling_velocity`

**In plain words:** Tells you how fast a particle falls at a steady speed, with the drag law that you choose.

- **Call:** `settling_velocity(law, diameter, rho_particle, rho_fluid, mu, g)` in the package `Math::RiceMath::FluidParticles`. The single precision call is `settling_velocity_f32(...)`. Both return one Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `law` | name, code or array ref | no unit | the drag law (`DragLaw`) | Some laws carry a sphericity or other shape values. The type lists the laws that this function accepts. |
  | `diameter` | number | m | particle diameter | It must be more than 0. |
  | `rho_particle` | number | kg/m^3 | particle density | It must be more than 0. |
  | `rho_fluid` | number | kg/m^3 | fluid density | It must be more than 0. |
  | `mu` | number | Pa s | fluid viscosity | It must be more than 0. |
  | `g` | number | m/s^2 | gravity | It must be more than 0. |

- **Result:** a Perl number. The steady speed, in m/s. The `_f32` form gives the f32 result.
- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.
  - `InvalidInput`: An input is not valid. Correct the input value.
  - `OutOfRange`: The answer is outside the range of the law. Use an input inside the range of the method, or use another function.
- **Example:**

  ```perl
  use Math::RiceMath::FluidParticles qw(settling_velocity settling_velocity_f32);
  printf "%.6g\n", settling_velocity('schiller_naumann', 0.0001, 2650, 1000, 0.001, 9.80665);
  printf "%.6g\n", settling_velocity_f32('schiller_naumann', 0.0001, 2650, 1000, 0.001, 9.80665);
  ```

  ```text
  0.00796711
  0.00796711
  ```
- **Method:** It runs the terminal velocity solver with the drag function of the law.

## Errors

A failure in the C library throws an object. Its class is below `Math::RiceMath::FluidParticles::Error`. Catch it with `eval`. Save `$@` at once, because the next statement can change it. Then test it with `ref` and `isa`.

```perl
my $value = eval { stokes_drag_coefficient(10) };
my $error = $@;
if ( ref $error && $error->isa('Math::RiceMath::FluidParticles::Error::OutOfRange') ) {
    print 'out of range: ', $error->field, "\n";
}
```

The classes are:

- `InvalidInput`: an input is not finite or not allowed (for example, 0 for a diameter).
- `OutOfRange`: an input is outside the range where the method is valid.
- `NoValue`: the result cannot be shown in the number type, for example when it is too large.
- `NoConvergence`: the solver did not find an answer.
- `NullPointer`, `Panic` and `UnknownError`: internal failures. You should not see them.
- `LibraryNotFound`: the C library is not found. Build it, or set `RICEMATH_FLUID_PARTICLES_LIB`.

The object has these fields. Call each one as a method.

| Field | Meaning |
|---|---|
| `status` | The status number of the C call. `LibraryNotFound` has none. |
| `kind` | The kind of error, 1 to 7. |
| `kind_name` | The kind as text, for example `out_of_range`. |
| `field` | The name of the input that caused the error. |
| `reason` | A sentence that says what is wrong. |
| `position` | The zero-based position of the input in the C call, or -1. |
| `expected`, `found`, `index`, `expected_value`, `found_value` | More detail. These are `undef` unless the library sets them. |

An error object turns into its message when you print it. Each call has its own error detail. The module stores no shared last error. A wrong argument count or an unknown law name throws an ordinary Perl exception (a string), not an error object. Do not assume that every caught exception is an error object.

## Number types

Every function has two forms.

- The unsuffixed name computes in C `double` (f64). Its result is a Perl number.
- The `_f32` name rounds each input to C `float`, computes in f32 and returns the f32 result as a Perl number. The result has about 7 correct digits.

Perl numbers are doubles. An f32 result is exact as a double, but it is only as close to the true value as f32 allows.


## Uncertainty calls

See also the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/guide/numbers-with-an-uncertainty.md).

The plain calls above do not change. This section is for inputs that you measured.

Any argument of a function may be a hash reference `{ value => ..., std_dev => ... }` instead of a number. You can mix records and plain numbers. A plain number is an exact input. The `std_dev` is one standard deviation in the unit of the value. The call then returns a hash reference with `value`, `std_dev` and `gradient` (the partial derivative for each argument, in argument order). The `value` has the same bits as the plain call.

Plain and uncertain calls side by side:

```perl
use Math::RiceMath::FluidParticles qw(stokes_drag_coefficient);

my $plain     = stokes_drag_coefficient(0.5);                                  # a number
my $measured  = stokes_drag_coefficient( { value => 0.5, std_dev => 0.0005 } ); # a hash reference
printf "%.6g +- %.3g\n", $measured->{value}, $measured->{std_dev};
```

Plain calls do not change: a call with only numbers has the same signature, errors, return type and result bits as before.

Record inputs are independent. The module does not take a correlation between two records, and it refuses a RiceMath `Uncertain` object, because its correlations would be lost. If your inputs are correlated, take `gradient` and combine it with your own covariance: the variance is the sum over `i` and `j` of `gradient[i] * gradient[j] * covariance[i][j]`.

A `std_dev` that is negative, infinite or NaN is an error that names `std_dev`. A value outside the range is the same error as in the plain call. When an input interval of two standard deviations reaches a limit or a corner of the range, the call still returns the full result and `carp` warns `near_limit` with the name of the input. An output that cannot have an uncertainty is `undef`, and `unavailable` maps its name to a reason; if no output remains, the call dies.


## Accuracy

The Perl module contains no formulas. It calls the C library, which is built from the Rust core. So the Perl numbers have the same bits as the Rust numbers.

The core was compared with reference values from an independent high-precision calculation. The report `docs/validation-report.json` lists 4322 test rows in all. For each function and number type, it gives the largest error in units of `eps * scale`, where `eps` is the rounding step of the number type. The largest error over all functions is 39.3 units for f64 and 31.1 units for f32. The Perl tests also replay the reference values through the module and compare the results with the core.

[The full report](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/validation-report.json)

## Release notes

Newest first. This list holds only what a Perl user can see. The [full CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-particles/blob/main/CHANGELOG.md) has more.

### 0.1.1 (2026-12-13)

- The Perl module `Math::RiceMath::FluidParticles` 0.1.2 is on CPAN. Install it with `cpanm Math::RiceMath::FluidParticles`. You can also build it from the `perl/` folder of a checkout.
- It has 49 functions. Each has an f64 form and an f32 form.
- It calls the C library, which is built from the Rust core.

### 0.1.0 (2026-12-08)

- First release of the Rust crate on crates.io. The Perl module did not exist yet.

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-fluid-particles/issues).

The batch functions and `batch_kernel` are in the Rust library only.
Not in this language: stokes_drag_coefficient_batch, oseen_drag_coefficient_batch, rouse_drag_coefficient_batch, batch_kernel

## Technical notes

These notes are for people who work on the module.

- The module uses FFI::Platypus to call the shared C library in `capi/`. It has no replacement formulas. FFI::Platypus 2.00 or later is the only run-time dependency.
- The test `perl/t/20-docs.t` checks this page. It compares the first Perl block with `perl/examples/example.pl`, runs every Perl block that a text block follows and compares the output, and checks that the page names every export.
- Run `nice -n 10 tools/gate.sh` from the repository root. The gate builds the C library, checks every Perl source with `perl -c`, checks the POD with `podchecker -warnings -warnings`, runs perlcritic at severity 3 with `perl/.perlcriticrc`, and compares perltidy output using `perl/.perltidyrc`. A necessary lint exception uses the form `## no critic (Policy::Name) -- reason` on the smallest scope.
- The prove step runs every test under `perl/t/` with `-I perl/lib`. The gate supplies `RICEMATH_FLUID_PARTICLES_LIB` and `RICEMATH_FLUID_PARTICLES_RESULTS` for the replay test. The binding tests skip with a reason if FFI::Platypus or Test2::V0 is missing. To run the document and archive checks only, after you build the library:

```sh
prove -I perl/lib perl/t/20-docs.t perl/t/21-dist.t
```

- `21-dist.t` copies `perl/` to a temporary folder outside the checkout and runs `perl Makefile.PL`, `make distcheck` and `make dist`. It checks the archive for the example and both tests. It skips with a reason when `make` is missing. All build products stay in the temporary folder.
- See the [C API](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/c-api.md) and the files in `spec/` for the exact limits of each function.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
