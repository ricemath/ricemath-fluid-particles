# ricemath-fluid-particles, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-particles/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-particles/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-particles/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-particles/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-particles/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-particles/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-particles/blob/main/cobol/README.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-particles/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-particles/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-particles/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-particles/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-particles/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-particles/blob/main/vb/README.md)

This library calculates how small particles move through a fluid. A fluid is a gas or a liquid. For example, you can ask how fast a grain of sand sinks in a river. You can also ask how much pressure you lose when water flows through a tube that is full of gravel. Engineers, scientists and students use it to size filters, settling tanks and fluidized beds. You give it sizes, densities and fluid properties in SI units (metres, kilograms, seconds). It gives you a number back, or an error that says what is wrong with your input. It never guesses outside the range where a published method is valid.

The C library has 62 functions. Each function exists for `double` and for `float`. The library has no formulas of its own: each result has the same bits as the result of the Rust crate in the same precision. Calls keep no state. The header also works in C++.

## Install

Build the library from a checkout of this repository.

- **You need:** Rust 1.85 or newer (`cargo`), a C compiler (`cc`) and `git`. The gate of this repository builds and tests the library on Linux. The no_std static library also builds for the `thumbv7em-none-eabihf` target.
- **Build** the static and the shared library from the root of a checkout:

```sh
git clone https://github.com/ricemath/ricemath-fluid-particles.git
cd ricemath-fluid-particles
cargo build --release -p ricemath-fluid-particles-capi
```

- **Link** a program on Linux with the static library, or with the shared library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_fluid_particles_capi.a -ldl -lpthread -lm -o prog
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_fluid_particles_capi -lm -o prog-shared
LD_LIBRARY_PATH=target/release ./prog-shared
```

The shared library names itself by its short name (`libricemath_fluid_particles_capi.so` on Linux, `@rpath/libricemath_fluid_particles_capi.dylib` on macOS), so a program finds it through an rpath or a folder of the standard search path, not through the build folder.

- **Import** the header in your C file (or your C++ file):

```c
#include "ricemath_fluidparticles.h"
```

## Quick start

This program gets a result: the Reynolds number of a sand grain that falls in water.

<!-- program -->
```c
#include "ricemath_fluidparticles.h"
#include <stdio.h>

int main(void) {
    double re = 0.0;
    int32_t status = rm_fluidparticles_particle_reynolds_number(0.008, 1e-4, 1000.0, 1e-3, &re, NULL);
    if (status != 0) {
        return 1;
    }
    (void)printf("Re = %.15g\n", re);
    return 0;
}
```
```text
Re = 0.8
```

This program shows an error. The Stokes formula is valid only for a small Reynolds number, so `re = 2` gives an error. The status holds the kind of the error and the position of the bad argument.

<!-- program -->
```c
#include "ricemath_fluidparticles.h"
#include <stdio.h>

int main(void) {
    double cd = 0.0;
    rm_fluidparticles_error_detail detail;
    int32_t status = rm_fluidparticles_stokes_drag_coefficient(2.0, &cd, &detail);
    if (status != 0) {
        (void)printf("kind=%s position=%d field=%s\n", rm_fluidparticles_error_kind_name(status),
            (int)((status >> 8) - 1), detail.field);
        (void)printf("reason=%s\n", detail.reason);
        return 0;
    }
    (void)printf("Cd = %.15g\n", cd);
    return 0;
}
```
```text
kind=out_of_range position=0 field=re
reason=above the upper end of the stated range of the correlation
```

## Number types

Each function has the plain form, which takes `double`. Most functions also have three more forms. Add the ending to the name.

- `_f32` takes and gives `float`. A result that is too big for `float` is an error.
- `_ratio` takes the struct `rm_ratio { int64_t num; int64_t den; }` for each real parameter. A denominator of 0 is an error. A function with an exact result gives an `rm_ratio`. A result that does not fit in an `rm_ratio` is an error. The other functions give a `double`.
- `_i64` takes `int64_t` for each real parameter and gives what `_ratio` gives. It is necessary because C changes an `int64_t` to `double` with no message, also above 2^53. The `_i64` form gives an error for an integer that `double` cannot hold, for example 2^53 + 1. An `int32_t` goes into `_i64` with no loss.

The list in `docs/number-forms.tsv` says which function has which form. The functions `drag_coefficient`, `settling_velocity`, `terminal_reynolds_number`, `terminal_velocity`, `basset_history_force` and `particle_trajectory_step` have no `_ratio` and no `_i64` form: their laws, callbacks and lists cannot go through these forms without an allocation by the library.

<!-- program -->
```c
#include "ricemath_fluidparticles.h"
#include <stdio.h>

int main(void) {
    float single = 0.0f;
    rm_ratio exact = {0, 1};
    rm_ratio whole = {0, 1};
    rm_ratio half = {1, 2};
    (void)rm_fluidparticles_stokes_drag_coefficient_f32(0.5f, &single, NULL);
    (void)rm_fluidparticles_stokes_drag_coefficient_ratio(half, &exact, NULL);
    (void)rm_fluidparticles_stokes_drag_coefficient_i64(1, &whole, NULL);
    (void)printf("f32 %g\nratio %lld/%lld\ni64 %lld/%lld\n", (double)single,
                 (long long)exact.num, (long long)exact.den, (long long)whole.num,
                 (long long)whole.den);
    return 0;
}
```
```text
f32 48
ratio 48/1
i64 24/1
```

## Functions

Each call returns an `int32_t` status and writes the result through `out`. Use one consistent unit system per call. In the tables, `-` means that there is no limit to state, and a unit of `1` means no unit (the number is dimensionless).

| Function | What it does |
|---|---|
| [`particle_reynolds_number`](#particle_reynolds_number) | Tells you if the flow around a moving particle is smooth or turbulent. |
| [`packed_bed_reynolds_number`](#packed_bed_reynolds_number) | Tells you if the flow between the grains of a packed bed is smooth or turbulent. |
| [`archimedes_number`](#archimedes_number) | Tells you how strongly gravity drives a particle through a fluid, compared with the drag of the fluid. |
| [`stokes_drag_coefficient`](#stokes_drag_coefficient) | Gives the drag on a sphere when the flow is very slow and smooth. |
| [`oseen_drag_coefficient`](#oseen_drag_coefficient) | Gives the drag on a sphere for slow flow, a little more exact than the Stokes value. |
| [`schiller_naumann_drag_coefficient`](#schiller_naumann_drag_coefficient) | Gives the drag on a sphere for flow from slow up to fast but not yet chaotic. |
| [`clift_gauvin_drag_coefficient`](#clift_gauvin_drag_coefficient) | Gives the drag on a sphere over a very wide range of flow speed. |
| [`haider_levenspiel_drag_coefficient`](#haider_levenspiel_drag_coefficient) | Gives the drag on a sphere with the sphere form of the Haider and Levenspiel fit. |
| [`morrison_drag_coefficient`](#morrison_drag_coefficient) | Gives the drag on a sphere for the widest range of the sphere fits of this library. |
| [`almedeij_drag_coefficient`](#almedeij_drag_coefficient) | Gives the drag coefficient of a sphere for a Reynolds number, with the Almedeij curve fit. |
| [`ceylan_drag_coefficient`](#ceylan_drag_coefficient) | Gives the drag coefficient of a sphere for a Reynolds number, with the Ceylan curve fit. |
| [`cheng_drag_coefficient`](#cheng_drag_coefficient) | Gives the drag on a sphere with a short formula by Cheng. |
| [`khan_richardson_drag_coefficient`](#khan_richardson_drag_coefficient) | Gives the drag on a sphere with a short formula by Khan and Richardson. |
| [`swamee_ojha_drag_coefficient`](#swamee_ojha_drag_coefficient) | Gives the drag on a sphere with a short formula by Swamee and Ojha. |
| [`rouse_drag_coefficient`](#rouse_drag_coefficient) | Gives the drag on a sphere with the simple formula that Rouse proposed. |
| [`engelund_hansen_drag_coefficient`](#engelund_hansen_drag_coefficient) | Gives the drag coefficient of a sphere for a Reynolds number, with the Engelund-Hansen formula. |
| [`graf_drag_coefficient`](#graf_drag_coefficient) | Gives the drag coefficient of a sphere for a Reynolds number, with the Graf formula. |
| [`mikhailov_freire_drag_coefficient`](#mikhailov_freire_drag_coefficient) | Gives the drag coefficient of a sphere for a Reynolds number, with the Mikhailov-Freire formula. |
| [`haider_levenspiel_shape_drag_coefficient`](#haider_levenspiel_shape_drag_coefficient) | Gives the drag on a grain that is not round, when you know its sphericity. |
| [`ganser_drag_coefficient`](#ganser_drag_coefficient) | Gives the drag on a grain of about equal size in all directions (such as a cube or a rounded stone), when you know its sphericity. |
| [`terminal_reynolds_number`](#terminal_reynolds_number) | Finds the Reynolds number of a particle that falls at its steady speed. |
| [`terminal_velocity`](#terminal_velocity) | Tells you how fast a particle falls at a steady speed in a fluid, with the drag law that you give. |
| [`stokes_terminal_velocity`](#stokes_terminal_velocity) | Tells you how fast a small particle falls in a thick fluid. |
| [`stokes_relaxation_time`](#stokes_relaxation_time) | Tells you how long a particle needs to adjust to a new fluid speed. |
| [`stokes_transient_velocity`](#stokes_transient_velocity) | Tells you how fast a particle moves some time after it starts to fall or to slow down. |
| [`stokes_transient_distance`](#stokes_transient_distance) | Tells you how far a particle has moved some time after it starts to fall or to slow down. |
| [`richardson_zaki_exponent`](#richardson_zaki_exponent) | Gives the exponent that tells how strongly a crowd of particles slows the settling. |
| [`garside_al_dibouni_exponent`](#garside_al_dibouni_exponent) | Gives the exponent for the slowdown of a crowd of particles, with the method of Garside and Al-Dibouni. |
| [`rowe_exponent`](#rowe_exponent) | Gives the exponent for the slowdown of a crowd of particles, with the method of Rowe. |
| [`hindered_settling_velocity`](#hindered_settling_velocity) | Tells you how fast a particle settles in a crowd, when you know how fast it settles alone. |
| [`expanded_bed_voidage`](#expanded_bed_voidage) | Tells you how open a bed of particles becomes when fluid flows up through it at a given speed. |
| [`ergun_pressure_gradient`](#ergun_pressure_gradient) | Tells you how much pressure you lose for each metre of a packed bed. |
| [`kta_pressure_gradient`](#kta_pressure_gradient) | Tells you the pressure loss for each metre of a packed bed, with the KTA rule. |
| [`kozeny_carman_pressure_gradient`](#kozeny_carman_pressure_gradient) | Tells you the pressure loss for each metre of a packed bed when the flow is slow. |
| [`ergun_superficial_velocity`](#ergun_superficial_velocity) | Tells you how fast the fluid can flow through a packed bed for a pressure loss that you allow. |
| [`ergun_minimum_fluidization_reynolds`](#ergun_minimum_fluidization_reynolds) | Tells you at which flow the bed starts to float, when you know the grain shape and the bed voidage. |
| [`wen_yu_minimum_fluidization_reynolds`](#wen_yu_minimum_fluidization_reynolds) | Tells you at which flow the bed starts to float, with the fit of Wen and Yu. |
| [`chitester_minimum_fluidization_reynolds`](#chitester_minimum_fluidization_reynolds) | Tells you at which flow the bed starts to float, with the fit of Chitester and others. |
| [`grace_minimum_fluidization_reynolds`](#grace_minimum_fluidization_reynolds) | Tells you at which flow the bed starts to float, with the fit of Grace. |
| [`wen_yu_voidage_inertial`](#wen_yu_voidage_inertial) | Gives the voidage of a bed at minimum fluidization from the sphericity, with the Wen-Yu formula for fast flow. |
| [`wen_yu_voidage_viscous`](#wen_yu_voidage_viscous) | Gives the voidage of a bed at minimum fluidization from the sphericity, with the Wen-Yu formula for slow flow. |
| [`fluidized_bed_pressure_drop`](#fluidized_bed_pressure_drop) | Tells you the pressure that a fluidized bed loses. |
| [`bed_height_at_voidage`](#bed_height_at_voidage) | Tells you how high a bed is after it expands to a new voidage. |
| [`richardson_minimum_fluidization_reynolds`](#richardson_minimum_fluidization_reynolds) | Gives the Reynolds number at which a bed starts to fluidize, with the Richardson formula. |
| [`saxena_vogel_minimum_fluidization_reynolds`](#saxena_vogel_minimum_fluidization_reynolds) | Gives the Reynolds number at which a bed starts to fluidize, with the Saxena-Vogel formula. |
| [`babu_minimum_fluidization_reynolds`](#babu_minimum_fluidization_reynolds) | Gives the Reynolds number at which a bed starts to fluidize, with the Babu formula. |
| [`thonglimp_minimum_fluidization_reynolds`](#thonglimp_minimum_fluidization_reynolds) | Gives the Reynolds number at which a bed starts to fluidize, with the Thonglimp formula. |
| [`drag_coefficient`](#drag_coefficient) | Gives the drag coefficient with the law that you choose. |
| [`settling_velocity`](#settling_velocity) | Tells you how fast a particle falls at a steady speed, with the drag law that you choose. |
| [`francis_wall_factor`](#francis_wall_factor) | Tells you how much a tube wall slows a falling particle, with the Francis formula. |
| [`haberman_sayre_wall_factor`](#haberman_sayre_wall_factor) | Tells you how much a tube wall slows a falling particle, with the Haberman-Sayre formula. |
| [`munroe_wall_factor`](#munroe_wall_factor) | Tells you how much a tube wall slows a falling particle, with the Munroe formula. |
| [`di_felice_wall_factor`](#di_felice_wall_factor) | Tells you how much a tube wall slows a falling particle, with the Di Felice formula. |
| [`dimensionless_diameter`](#dimensionless_diameter) | Gives the dimensionless diameter of a particle. |
| [`dimensionless_velocity`](#dimensionless_velocity) | Gives the dimensionless velocity of a particle. |
| [`stokes_number`](#stokes_number) | Gives the Stokes number. |
| [`ferguson_church_dimensionless_velocity`](#ferguson_church_dimensionless_velocity) | Gives the dimensionless settling velocity of a particle from its dimensionless diameter, with the Ferguson-Church formula. |
| [`hadamard_rybczynski_factor`](#hadamard_rybczynski_factor) | Gives the factor by which a drop or a bubble has less drag than a solid sphere. |
| [`hadamard_rybczynski_drag_coefficient`](#hadamard_rybczynski_drag_coefficient) | Gives the drag coefficient of a drop or a bubble in slow flow. |
| [`hadamard_rybczynski_terminal_velocity`](#hadamard_rybczynski_terminal_velocity) | Tells you how fast a drop or a bubble rises or falls at a steady speed in slow flow. |
| [`holzer_sommerfeld_drag_coefficient`](#holzer_sommerfeld_drag_coefficient) | Gives the drag coefficient of a particle that is not round, with the Holzer-Sommerfeld formula. |
| [`tran_cong_drag_coefficient`](#tran_cong_drag_coefficient) | Gives the drag coefficient of a particle that is not round, with the Tran-Cong formula. |
| [`power_law_particle_reynolds_number`](#power_law_particle_reynolds_number) | Gives the Reynolds number of a sphere in a power law fluid. |
| [`power_law_drag_coefficient_amu`](#power_law_drag_coefficient_amu) | Gives the drag coefficient of a sphere in a power law fluid, with the AMU fit. |
| [`power_law_drag_coefficient_kmy`](#power_law_drag_coefficient_kmy) | Gives the drag coefficient of a sphere in a power law fluid, with the KMY fit. |
| [`power_law_terminal_velocity_amu`](#power_law_terminal_velocity_amu) | Gives the steady fall speed of a sphere in a power law fluid, with the AMU fit. |
| [`power_law_terminal_velocity_kmy`](#power_law_terminal_velocity_kmy) | Gives the steady fall speed of a sphere in a power law fluid, with the KMY fit. |
| [`gravity_yield_number`](#gravity_yield_number) | Gives the ratio of the yield stress to the weight of a sphere in the fluid. |
| [`eotvos_number`](#eotvos_number) | Gives the Eotvos number of a bubble or a drop. |
| [`morton_number`](#morton_number) | Gives the Morton number of a bubble or a drop in a fluid. |
| [`mendelson_bubble_velocity`](#mendelson_bubble_velocity) | Gives the rise speed of a large bubble, with the Mendelson formula. |
| [`davies_taylor_bubble_velocity`](#davies_taylor_bubble_velocity) | Gives the rise speed of a spherical cap bubble, with the Davies and Taylor formula. |
| [`bubble_drag_coefficient_tomiyama_clean`](#bubble_drag_coefficient_tomiyama_clean) | Gives the drag coefficient of a bubble in a clean liquid, with the Tomiyama fit. |
| [`bubble_drag_coefficient_tomiyama_contaminated`](#bubble_drag_coefficient_tomiyama_contaminated) | Gives the drag coefficient of a bubble in a contaminated liquid, with the Tomiyama fit. |
| [`distorted_drag_coefficient_ishii_zuber`](#distorted_drag_coefficient_ishii_zuber) | Gives the drag coefficient of a distorted bubble or drop, with the Ishii and Zuber formula. |
| [`grace_terminal_velocity`](#grace_terminal_velocity) | Gives the steady rise speed of a bubble or a drop, with the Grace fit. |
| [`random_bed_voidage_jeschar`](#random_bed_voidage_jeschar) | Gives the void fraction of a random bed of spheres in a tube, with the Jeschar fit. |
| [`random_bed_voidage_dixon`](#random_bed_voidage_dixon) | Gives the void fraction of a random bed of spheres in a tube, with the Dixon fit. |
| [`basset_history_force`](#basset_history_force) | Gives the Basset history force on a sphere from a list of relative velocities. |
| [`particle_trajectory_step`](#particle_trajectory_step) | Moves a sphere one step along its path in a steady flow, with the drag law that you give. |

### Drag laws and callbacks

The functions `drag_coefficient` and `settling_velocity` take a law code in `law`. Use the header constants `RM_FLUIDPARTICLES_LAW_` with these suffixes:

| Code | Suffix | Law |
|---|---|---|
| 0 | STOKES | Stokes |
| 1 | OSEEN | Oseen |
| 2 | SCHILLER_NAUMANN | Schiller-Naumann |
| 3 | CLIFT_GAUVIN | Clift-Gauvin |
| 4 | HAIDER_LEVENSPIEL | Haider-Levenspiel (sphere) |
| 5 | MORRISON | Morrison |
| 6 | CHENG | Cheng |
| 7 | KHAN_RICHARDSON | Khan-Richardson |
| 8 | SWAMEE_OJHA | Swamee-Ojha |
| 9 | ROUSE | Rouse |
| 10 | HAIDER_LEVENSPIEL_SHAPE | Haider-Levenspiel (shape) |
| 11 | GANSER | Ganser |

Codes 10 and 11 need a finite `0 < sphericity <= 1`. Codes 0 to 9 ignore `sphericity` (even NaN). Other law codes give kind 1 at position 0.

`terminal_reynolds_number` and `terminal_velocity` take a drag callback. The type is `rm_fluidparticles_drag_fn`, which is `double (*)(double re, void *ctx)`. The type `rm_fluidparticles_drag_fn_f32` uses `float` for both floating point types. The callback gives `Cd`. The library passes `ctx` unchanged and calls the callback on the calling thread. Choose `re_max` inside the valid range of your callback. A callback value that is not finite gives kind 3 and the reason `the drag callback gave a value that is not finite`. A NULL callback gives kind 5. The callback must not unwind across the C boundary (no C++ exception, no Rust panic). The examples of the two callback functions use this callback, which wraps the Schiller-Naumann function:

<!-- prelude -->
```c
static double drag_cd(double re, void *ctx) {
    double cd = 0.0;
    (void)ctx;
    return rm_fluidparticles_schiller_naumann_drag_coefficient(re, &cd, NULL) == 0 ? cd : (double)NAN;
}

static float drag_cd_f32(float re, void *ctx) {
    float cd = 0.0f;
    (void)ctx;
    return rm_fluidparticles_schiller_naumann_drag_coefficient_f32(re, &cd, NULL) == 0 ? cd : (float)NAN;
}
```

### `particle_reynolds_number`

- **In plain words:** Tells you if the flow around a moving particle is smooth or turbulent. You need it before you pick a drag law.

- **Call:** `int32_t rm_fluidparticles_particle_reynolds_number(double velocity, double diameter, double rho_fluid, double mu, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_particle_reynolds_number_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `velocity` | `double` (`float` in `_f32`) | m/s | speed of the particle against the fluid | It must be finite. |
| `diameter` | `double` (`float` in `_f32`) | m | particle diameter | It must be more than 0. |
| `rho_fluid` | `double` (`float` in `_f32`) | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | `double` (`float` in `_f32`) | Pa s | fluid viscosity | It must be more than 0. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The Reynolds number `Re` (no unit). The return value is the status (0 means success).

- **Errors:**
  - An input is not finite, or a positive input is 0 or less (`invalid_input`). Correct the input that `detail.field` names.
  - The result is too large for the number type (`no_value`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_particle_reynolds_number(0.01, 0.0001, 1000.0, 0.001, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_particle_reynolds_number_f32(0.01f, 0.0001f, 1000.0f, 0.001f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=1
f32: status=0 result=0.9999999
```

- **Method:** It multiplies density, speed and diameter, and divides by the viscosity.

### `packed_bed_reynolds_number`

- **In plain words:** Tells you if the flow between the grains of a packed bed is smooth or turbulent. Use it for a bed of particles, not for one particle.

- **Call:** `int32_t rm_fluidparticles_packed_bed_reynolds_number(double velocity, double diameter, double rho_fluid, double mu, double voidage, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_packed_bed_reynolds_number_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `velocity` | `double` (`float` in `_f32`) | m/s | speed of the fluid if the bed were empty | It must be finite. |
| `diameter` | `double` (`float` in `_f32`) | m | grain diameter | It must be more than 0. |
| `rho_fluid` | `double` (`float` in `_f32`) | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | `double` (`float` in `_f32`) | Pa s | fluid viscosity | It must be more than 0. |
| `voidage` | `double` (`float` in `_f32`) | 1 | the part of the bed volume that is empty | It must be more than 0 and less than 1. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The bed Reynolds number `Re'` (no unit). The return value is the status (0 means success).

- **Errors:**
  - An input is not finite, or a positive input is 0 or less (`invalid_input`). Correct the input that `detail.field` names.
  - `voidage` is 0 or less, or 1 or more (`invalid_input`). Correct the input that `detail.field` names.
  - The result is too large for the number type (`no_value`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_packed_bed_reynolds_number(0.01, 0.0001, 1000.0, 0.001, 0.4, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_packed_bed_reynolds_number_f32(0.01f, 0.0001f, 1000.0f, 0.001f, 0.4f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=1.66666666666667
f32: status=0 result=1.666667
```

- **Method:** It takes the particle Reynolds number and divides it by one minus the voidage.

### `archimedes_number`

- **In plain words:** Tells you how strongly gravity drives a particle through a fluid, compared with the drag of the fluid. You need it to find the terminal speed.

- **Call:** `int32_t rm_fluidparticles_archimedes_number(double diameter, double rho_particle, double rho_fluid, double mu, double g, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_archimedes_number_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `double` (`float` in `_f32`) | m | particle diameter | It must be more than 0. |
| `rho_particle` | `double` (`float` in `_f32`) | kg/m^3 | particle density | It must be more than 0. |
| `rho_fluid` | `double` (`float` in `_f32`) | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | `double` (`float` in `_f32`) | Pa s | fluid viscosity | It must be more than 0. |
| `g` | `double` (`float` in `_f32`) | m/s^2 | gravity | It must be more than 0. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The Archimedes number `Ar` (no unit). The return value is the status (0 means success).

- **Errors:**
  - An input is not finite, or is 0 or less (`invalid_input`). Correct the input that `detail.field` names.
  - The result is too large for the number type (`no_value`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_archimedes_number(0.0001, 2650.0, 1000.0, 0.001, 9.81, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_archimedes_number_f32(0.0001f, 2650.0f, 1000.0f, 0.001f, 9.81f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=16.1865
f32: status=0 result=16.1865
```

- **Method:** It combines the density difference, gravity, diameter and viscosity in one number.

### `stokes_drag_coefficient`

- **In plain words:** Gives the drag on a sphere when the flow is very slow and smooth. Use it for tiny particles in a thick fluid.

- **Call:** `int32_t rm_fluidparticles_stokes_drag_coefficient(double re, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_stokes_drag_coefficient_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` in `_f32`) | 1 | the particle Reynolds number | It must be finite, more than 0, and at most 1. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The drag coefficient `Cd` (no unit). The return value is the status (0 means success).

- **Errors:**
  - `re` is not finite, or is 0 or less (`invalid_input`). Correct the input that `detail.field` names.
  - `re` is above 1 (`out_of_range`). The crate does not go outside the range of the method. Correct the input that `detail.field` names.
  - The result is too large for the number type (`no_value`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_stokes_drag_coefficient(0.1, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_stokes_drag_coefficient_f32(0.1f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=240
f32: status=0 result=240
```

- **Method:** It divides 24 by the Reynolds number.

### `oseen_drag_coefficient`

- **In plain words:** Gives the drag on a sphere for slow flow, a little more exact than the Stokes value.

- **Call:** `int32_t rm_fluidparticles_oseen_drag_coefficient(double re, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_oseen_drag_coefficient_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` in `_f32`) | 1 | the particle Reynolds number | It must be finite, more than 0, and at most 5. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The drag coefficient `Cd` (no unit). The return value is the status (0 means success).

- **Errors:**
  - `re` is not finite, or is 0 or less (`invalid_input`). Correct the input that `detail.field` names.
  - `re` is above 5 (`out_of_range`). The crate does not go outside the range of the method. Correct the input that `detail.field` names.
  - The result is too large for the number type (`no_value`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_oseen_drag_coefficient(0.1, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_oseen_drag_coefficient_f32(0.1f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=244.5
f32: status=0 result=244.5
```

- **Method:** It is the Stokes value with one correction term.

### `schiller_naumann_drag_coefficient`

- **In plain words:** Gives the drag on a sphere for flow from slow up to fast but not yet chaotic. It is a good default for many sand and droplet jobs.

- **Call:** `int32_t rm_fluidparticles_schiller_naumann_drag_coefficient(double re, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_schiller_naumann_drag_coefficient_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` in `_f32`) | 1 | the particle Reynolds number | It must be finite, more than 0, and at most 1000. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The drag coefficient `Cd` (no unit). The return value is the status (0 means success).

- **Errors:**
  - `re` is not finite, or is 0 or less (`invalid_input`). Correct the input that `detail.field` names.
  - `re` is above 1000 (`out_of_range`). The crate does not go outside the range of the method. Correct the input that `detail.field` names.
  - The result is too large for the number type (`no_value`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_schiller_naumann_drag_coefficient(0.1, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_schiller_naumann_drag_coefficient_f32(0.1f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=247.401206145543
f32: status=0 result=247.4012
```

- **Method:** It is the Stokes value with a correction for faster flow.

### `clift_gauvin_drag_coefficient`

- **In plain words:** Gives the drag on a sphere over a very wide range of flow speed. Use it when the flow can be fast.

- **Call:** `int32_t rm_fluidparticles_clift_gauvin_drag_coefficient(double re, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_clift_gauvin_drag_coefficient_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` in `_f32`) | 1 | the particle Reynolds number | It must be finite, more than 0, and at most 3e5. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The drag coefficient `Cd` (no unit). The return value is the status (0 means success).

- **Errors:**
  - `re` is not finite, or is 0 or less (`invalid_input`). Correct the input that `detail.field` names.
  - `re` is above 3e5 (`out_of_range`). The crate does not go outside the range of the method. Correct the input that `detail.field` names.
  - The result is too large for the number type (`no_value`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_clift_gauvin_drag_coefficient(0.1, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_clift_gauvin_drag_coefficient_f32(0.1f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=247.674593191448
f32: status=0 result=247.6746
```

- **Method:** It uses a published curve fit of measured data.

### `haider_levenspiel_drag_coefficient`

- **In plain words:** Gives the drag on a sphere with the sphere form of the Haider and Levenspiel fit.

- **Call:** `int32_t rm_fluidparticles_haider_levenspiel_drag_coefficient(double re, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_haider_levenspiel_drag_coefficient_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` in `_f32`) | 1 | the particle Reynolds number | It must be finite, more than 0, and at most 2.6e5. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The drag coefficient `Cd` (no unit). The return value is the status (0 means success).

- **Errors:**
  - `re` is not finite, or is 0 or less (`invalid_input`). Correct the input that `detail.field` names.
  - `re` is above 2.6e5 (`out_of_range`). The crate does not go outside the range of the method. Correct the input that `detail.field` names.
  - The result is too large for the number type (`no_value`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_haider_levenspiel_drag_coefficient(0.1, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_haider_levenspiel_drag_coefficient_f32(0.1f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=249.795559830209
f32: status=0 result=249.7955
```

- **Method:** It uses a published curve fit of measured data.

### `morrison_drag_coefficient`

- **In plain words:** Gives the drag on a sphere for the widest range of the sphere fits of this library.

- **Call:** `int32_t rm_fluidparticles_morrison_drag_coefficient(double re, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_morrison_drag_coefficient_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` in `_f32`) | 1 | the particle Reynolds number | It must be finite, more than 0, and at most 1e6. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The drag coefficient `Cd` (no unit). The return value is the status (0 means success).

- **Errors:**
  - `re` is not finite, or is 0 or less (`invalid_input`). Correct the input that `detail.field` names.
  - `re` is above 1e6 (`out_of_range`). The crate does not go outside the range of the method. Correct the input that `detail.field` names.
  - The result is too large for the number type (`no_value`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_morrison_drag_coefficient(0.1, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_morrison_drag_coefficient_f32(0.1f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=240.22115982378
f32: status=0 result=240.2212
```

- **Method:** It uses a published curve fit of measured data.

### `almedeij_drag_coefficient`

- **In plain words:** Gives the drag coefficient of a sphere for a Reynolds number, with the Almedeij curve fit.

- **Call:** `int32_t rm_fluidparticles_almedeij_drag_coefficient(double re, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_almedeij_drag_coefficient_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` in `_f32`) | 1 | particle Reynolds number | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_almedeij_drag_coefficient(0.1, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_almedeij_drag_coefficient_f32(0.1f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=240.00316421515
f32: status=0 result=240.0032
```

- **Method:** It evaluates the Almedeij correlation of the drag coefficient against the Reynolds number.

### `ceylan_drag_coefficient`

- **In plain words:** Gives the drag coefficient of a sphere for a Reynolds number, with the Ceylan curve fit.

- **Call:** `int32_t rm_fluidparticles_ceylan_drag_coefficient(double re, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_ceylan_drag_coefficient_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` in `_f32`) | 1 | particle Reynolds number | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_ceylan_drag_coefficient(0.1, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_ceylan_drag_coefficient_f32(0.1f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=204.741861086516
f32: status=0 result=204.7419
```

- **Method:** It evaluates the Ceylan correlation of the drag coefficient against the Reynolds number.

### `cheng_drag_coefficient`

- **In plain words:** Gives the drag on a sphere with a short formula by Cheng. Use it when you want a simple explicit formula.

- **Call:** `int32_t rm_fluidparticles_cheng_drag_coefficient(double re, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_cheng_drag_coefficient_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` in `_f32`) | 1 | the particle Reynolds number | It must be finite, more than 0, and at most 2e5. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The drag coefficient `Cd` (no unit). The return value is the status (0 means success).

- **Errors:**
  - `re` is not finite, or is 0 or less (`invalid_input`). Correct the input that `detail.field` names.
  - `re` is above 2e5 (`out_of_range`). The crate does not go outside the range of the method. Correct the input that `detail.field` names.
  - The result is too large for the number type (`no_value`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_cheng_drag_coefficient(0.1, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_cheng_drag_coefficient_f32(0.1f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=242.773028626593
f32: status=0 result=242.773
```

- **Method:** It adds two simple terms that follow the Reynolds number.

### `khan_richardson_drag_coefficient`

- **In plain words:** Gives the drag on a sphere with a short formula by Khan and Richardson.

- **Call:** `int32_t rm_fluidparticles_khan_richardson_drag_coefficient(double re, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_khan_richardson_drag_coefficient_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` in `_f32`) | 1 | the particle Reynolds number | It must be finite, more than 0, and at most 1e5. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The drag coefficient `Cd` (no unit). The return value is the status (0 means success).

- **Errors:**
  - `re` is not finite, or is 0 or less (`invalid_input`). Correct the input that `detail.field` names.
  - `re` is above 1e5 (`out_of_range`). The crate does not go outside the range of the method. Correct the input that `detail.field` names.
  - The result is too large for the number type (`no_value`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_khan_richardson_drag_coefficient(0.1, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_khan_richardson_drag_coefficient_f32(0.1f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=238.167757170521
f32: status=0 result=238.1678
```

- **Method:** It uses a published explicit curve fit.

### `swamee_ojha_drag_coefficient`

- **In plain words:** Gives the drag on a sphere with a short formula by Swamee and Ojha.

- **Call:** `int32_t rm_fluidparticles_swamee_ojha_drag_coefficient(double re, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_swamee_ojha_drag_coefficient_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` in `_f32`) | 1 | the particle Reynolds number | It must be finite, more than 0, and at most 1.5e5. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The drag coefficient `Cd` (no unit). The return value is the status (0 means success).

- **Errors:**
  - `re` is not finite, or is 0 or less (`invalid_input`). Correct the input that `detail.field` names.
  - `re` is above 1.5e5 (`out_of_range`). The crate does not go outside the range of the method. Correct the input that `detail.field` names.
  - The result is too large for the number type (`no_value`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_swamee_ojha_drag_coefficient(0.1, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_swamee_ojha_drag_coefficient_f32(0.1f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=244.051385457478
f32: status=0 result=244.0514
```

- **Method:** It uses a published explicit curve fit.

### `rouse_drag_coefficient`

- **In plain words:** Gives the drag on a sphere with the simple formula that Rouse proposed.

- **Call:** `int32_t rm_fluidparticles_rouse_drag_coefficient(double re, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_rouse_drag_coefficient_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` in `_f32`) | 1 | the particle Reynolds number | It must be finite, more than 0, and at most 2e5. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The drag coefficient `Cd` (no unit). The return value is the status (0 means success).

- **Errors:**
  - `re` is not finite, or is 0 or less (`invalid_input`). Correct the input that `detail.field` names.
  - `re` is above 2e5 (`out_of_range`). The crate does not go outside the range of the method. Correct the input that `detail.field` names.
  - The result is too large for the number type (`no_value`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_rouse_drag_coefficient(0.1, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_rouse_drag_coefficient_f32(0.1f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=249.826832980505
f32: status=0 result=249.8268
```

- **Method:** It uses a published explicit curve fit.

### `engelund_hansen_drag_coefficient`

- **In plain words:** Gives the drag coefficient of a sphere for a Reynolds number, with the Engelund-Hansen formula.

- **Call:** `int32_t rm_fluidparticles_engelund_hansen_drag_coefficient(double re, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_engelund_hansen_drag_coefficient_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` in `_f32`) | 1 | particle Reynolds number | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_engelund_hansen_drag_coefficient(0.1, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_engelund_hansen_drag_coefficient_f32(0.1f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=241.5
f32: status=0 result=241.5
```

- **Method:** It evaluates the Engelund-Hansen correlation of the drag coefficient against the Reynolds number.

### `graf_drag_coefficient`

- **In plain words:** Gives the drag coefficient of a sphere for a Reynolds number, with the Graf formula.

- **Call:** `int32_t rm_fluidparticles_graf_drag_coefficient(double re, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_graf_drag_coefficient_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` in `_f32`) | 1 | particle Reynolds number | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_graf_drag_coefficient(0.1, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_graf_drag_coefficient_f32(0.1f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=245.79615256453
f32: status=0 result=245.7962
```

- **Method:** It evaluates the Graf correlation of the drag coefficient against the Reynolds number.

### `mikhailov_freire_drag_coefficient`

- **In plain words:** Gives the drag coefficient of a sphere for a Reynolds number, with the Mikhailov-Freire formula.

- **Call:** `int32_t rm_fluidparticles_mikhailov_freire_drag_coefficient(double re, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_mikhailov_freire_drag_coefficient_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` in `_f32`) | 1 | particle Reynolds number | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_mikhailov_freire_drag_coefficient(0.1, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_mikhailov_freire_drag_coefficient_f32(0.1f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=245.847687349408
f32: status=0 result=245.8477
```

- **Method:** It evaluates the Mikhailov-Freire correlation of the drag coefficient against the Reynolds number.

### `haider_levenspiel_shape_drag_coefficient`

- **In plain words:** Gives the drag on a grain that is not round, when you know its sphericity.

- **Call:** `int32_t rm_fluidparticles_haider_levenspiel_shape_drag_coefficient(double re, double sphericity, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_haider_levenspiel_shape_drag_coefficient_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` in `_f32`) | 1 | the particle Reynolds number | It must be finite, more than 0, and at most 2.6e5. |
| `sphericity` | `double` (`float` in `_f32`) | 1 | how close the particle is to a sphere | 1 is a sphere. It must be at least 0.026 and at most 1. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The drag coefficient `Cd` (no unit). The return value is the status (0 means success).

- **Errors:**
  - `re` or `sphericity` is not finite, or is 0 or less, or `sphericity` is above 1 (`invalid_input`). Correct the input that `detail.field` names.
  - `re` is above 2.6e5 (`out_of_range`). Correct the input that `detail.field` names.
  - `sphericity` is below 0.026 (`out_of_range`). Correct the input that `detail.field` names.
  - The result is too large for the number type (`no_value`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_haider_levenspiel_shape_drag_coefficient(0.1, 0.8, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_haider_levenspiel_shape_drag_coefficient_f32(0.1f, 0.8f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=259.355919184764
f32: status=0 result=259.3559
```

- **Method:** It uses a published curve fit that has the sphericity as a parameter.

### `ganser_drag_coefficient`

- **In plain words:** Gives the drag on a grain of about equal size in all directions (such as a cube or a rounded stone), when you know its sphericity.

- **Call:** `int32_t rm_fluidparticles_ganser_drag_coefficient(double re, double sphericity, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_ganser_drag_coefficient_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` in `_f32`) | 1 | the particle Reynolds number | It must be finite, more than 0, and at most 1e5. |
| `sphericity` | `double` (`float` in `_f32`) | 1 | how close the particle is to a sphere | 1 is a sphere. It must be at least 0.1 and at most 1. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The drag coefficient `Cd` (no unit). The return value is the status (0 means success).

- **Errors:**
  - `re` or `sphericity` is not finite, or is 0 or less, or `sphericity` is above 1 (`invalid_input`). Correct the input that `detail.field` names.
  - `re` is above 1e5 (`out_of_range`). Correct the input that `detail.field` names.
  - `sphericity` is below 0.1 (`out_of_range`). Correct the input that `detail.field` names.
  - The result is too large for the number type (`no_value`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_ganser_drag_coefficient(0.1, 0.8, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_ganser_drag_coefficient_f32(0.1f, 0.8f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=271.335956276051
f32: status=0 result=271.336
```

- **Method:** It uses a published curve fit for isometric particles.

### `terminal_reynolds_number`

- **In plain words:** Finds the Reynolds number of a particle that falls at its steady speed. Use it when you pick the drag law yourself.

- **Call:** `int32_t rm_fluidparticles_terminal_reynolds_number(rm_fluidparticles_drag_fn drag, void *ctx, double ar, double re_max, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_terminal_reynolds_number_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `drag` | `rm_fluidparticles_drag_fn` | - | your drag callback: it takes `re` and `ctx` and gives `Cd` | not NULL (NULL gives `null_pointer`) |
| `ctx` | `void *` | - | pointer that the library passes to `drag` unchanged | may be NULL |
| `ar` | `double` (`float` in `_f32`) | 1 | the Archimedes number | It must be finite and 0 or more. |
| `re_max` | `double` (`float` in `_f32`) | 1 | the largest Reynolds number that your drag law accepts | It must be finite and more than 0. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The Reynolds number at the steady speed (no unit). The return value is the status (0 means success).

- **Errors:**
  - `ar` or `re_max` is not valid (`invalid_input`). Correct the input that `detail.field` names.
  - The answer is above `re_max` (`out_of_range`). Correct the input that `detail.field` names.
  - Your drag function gives an error. The function passes that error on. Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_terminal_reynolds_number(drag_cd, NULL, 100.0, 1000.0, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_terminal_reynolds_number_f32(drag_cd_f32, NULL, 100.0f, 1000.0f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=4.00025750320213
f32: status=0 result=4.000257
```

- **Method:** It solves the balance of gravity and drag by bracketing and bisection.

### `terminal_velocity`

- **In plain words:** Tells you how fast a particle falls at a steady speed in a fluid, with the drag law that you give. Use it for sand in water, dust in air and similar jobs.

- **Call:** `int32_t rm_fluidparticles_terminal_velocity(rm_fluidparticles_drag_fn drag, void *ctx, double diameter, double rho_particle, double rho_fluid, double mu, double g, double re_max, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_terminal_velocity_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `drag` | `rm_fluidparticles_drag_fn` | - | your drag callback: it takes `re` and `ctx` and gives `Cd` | not NULL (NULL gives `null_pointer`) |
| `ctx` | `void *` | - | pointer that the library passes to `drag` unchanged | may be NULL |
| `diameter` | `double` (`float` in `_f32`) | m | particle diameter | It must be more than 0. |
| `rho_particle` | `double` (`float` in `_f32`) | kg/m^3 | particle density | It must be more than 0. |
| `rho_fluid` | `double` (`float` in `_f32`) | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | `double` (`float` in `_f32`) | Pa s | fluid viscosity | It must be more than 0. |
| `g` | `double` (`float` in `_f32`) | m/s^2 | gravity | It must be more than 0. |
| `re_max` | `double` (`float` in `_f32`) | 1 | the largest Reynolds number that your drag law accepts | It must be more than 0. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: m/s. The steady speed, in m/s. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite, or is 0 or less (`invalid_input`). Correct the input that `detail.field` names.
  - The answer is above `re_max` (`out_of_range`). Correct the input that `detail.field` names.
  - Your drag function gives an error. The function passes that error on. Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_terminal_velocity(drag_cd, NULL, 0.0001, 2650.0, 1000.0, 0.001, 9.81, 1000.0, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_terminal_velocity_f32(drag_cd_f32, NULL, 0.0001f, 2650.0f, 1000.0f, 0.001f, 9.81f, 1000.0f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.00796963582293183
f32: status=0 result=0.007969636
```

- **Method:** It finds the Reynolds number from the force balance, then turns it into a speed.

### `stokes_terminal_velocity`

- **In plain words:** Tells you how fast a small particle falls in a thick fluid. It is the quick closed formula for slow flow.

- **Call:** `int32_t rm_fluidparticles_stokes_terminal_velocity(double diameter, double rho_particle, double rho_fluid, double mu, double g, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_stokes_terminal_velocity_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `double` (`float` in `_f32`) | m | particle diameter | It must be more than 0. |
| `rho_particle` | `double` (`float` in `_f32`) | kg/m^3 | particle density | It must be more than 0. |
| `rho_fluid` | `double` (`float` in `_f32`) | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | `double` (`float` in `_f32`) | Pa s | fluid viscosity | It must be more than 0. |
| `g` | `double` (`float` in `_f32`) | m/s^2 | gravity | It must be more than 0. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: m/s. The steady speed, in m/s. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite, or is 0 or less (`invalid_input`). Correct the input that `detail.field` names.
  - The particle Reynolds number of the answer is above 1 (`out_of_range`, field `diameter`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_stokes_terminal_velocity(0.0001, 2650.0, 1000.0, 0.001, 9.81, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_stokes_terminal_velocity_f32(0.0001f, 2650.0f, 1000.0f, 0.001f, 9.81f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.0089925
f32: status=0 result=0.0089925
```

- **Method:** It uses the Stokes formula: gravity times diameter squared times the density difference, divided by 18 times the viscosity.

### `stokes_relaxation_time`

- **In plain words:** Tells you how long a particle needs to adjust to a new fluid speed. A short time means that it follows the fluid fast.

- **Call:** `int32_t rm_fluidparticles_stokes_relaxation_time(double diameter, double rho_particle, double mu, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_stokes_relaxation_time_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `double` (`float` in `_f32`) | m | particle diameter | It must be more than 0. |
| `rho_particle` | `double` (`float` in `_f32`) | kg/m^3 | particle density | It must be more than 0. |
| `mu` | `double` (`float` in `_f32`) | Pa s | fluid viscosity | It must be more than 0. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: s. The relaxation time `tau`, in s. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite, or is 0 or less (`invalid_input`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_stokes_relaxation_time(0.0001, 2650.0, 0.001, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_stokes_relaxation_time_f32(0.0001f, 2650.0f, 0.001f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.00147222222222222
f32: status=0 result=0.001472222
```

- **Method:** It uses the Stokes formula: density times diameter squared, divided by 18 times the viscosity.

### `stokes_transient_velocity`

- **In plain words:** Tells you how fast a particle moves some time after it starts to fall or to slow down.

- **Call:** `int32_t rm_fluidparticles_stokes_transient_velocity(double time, double tau, double v0, double v_terminal, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_stokes_transient_velocity_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `time` | `double` (`float` in `_f32`) | s | time since the start | It must be 0 or more. |
| `tau` | `double` (`float` in `_f32`) | s | the relaxation time | It must be more than 0. |
| `v0` | `double` (`float` in `_f32`) | m/s | the speed at the start | It must be finite. |
| `v_terminal` | `double` (`float` in `_f32`) | m/s | the steady speed | It must be finite. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: m/s. The speed at `time`, in m/s. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite, `time` is negative, or `tau` is 0 or less (`invalid_input`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_stokes_transient_velocity(0.002, 0.001, 0.0, 0.008, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_stokes_transient_velocity_f32(0.002f, 0.001f, 0.0f, 0.008f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.0069173177341071
f32: status=0 result=0.006917318
```

- **Method:** The speed moves from `v0` to `v_terminal` with an exponential decay.

### `stokes_transient_distance`

- **In plain words:** Tells you how far a particle has moved some time after it starts to fall or to slow down.

- **Call:** `int32_t rm_fluidparticles_stokes_transient_distance(double time, double tau, double v0, double v_terminal, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_stokes_transient_distance_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `time` | `double` (`float` in `_f32`) | s | time since the start | It must be 0 or more. |
| `tau` | `double` (`float` in `_f32`) | s | the relaxation time | It must be more than 0. |
| `v0` | `double` (`float` in `_f32`) | m/s | the speed at the start | It must be finite. |
| `v_terminal` | `double` (`float` in `_f32`) | m/s | the steady speed | It must be finite. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: m. The distance moved, in m. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite, `time` is negative, or `tau` is 0 or less (`invalid_input`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_stokes_transient_distance(0.002, 0.001, 0.0, 0.008, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_stokes_transient_distance_f32(0.002f, 0.001f, 0.0f, 0.008f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=9.0826822658929e-06
f32: status=0 result=9.082682e-06
```

- **Method:** It adds up the speed over time in closed form.

### `richardson_zaki_exponent`

- **In plain words:** Gives the exponent that tells how strongly a crowd of particles slows the settling. It also counts the effect of the tube wall.

- **Call:** `int32_t rm_fluidparticles_richardson_zaki_exponent(double re, double wall_ratio, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_richardson_zaki_exponent_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` in `_f32`) | 1 | the particle Reynolds number | It must be finite and 0 or more. |
| `wall_ratio` | `double` (`float` in `_f32`) | 1 | particle diameter divided by tube diameter | It must be 0 or more and less than 1. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The exponent `n` (no unit). The return value is the status (0 means success).

- **Errors:**
  - `re` or `wall_ratio` is not finite or is out of its limits (`invalid_input`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_richardson_zaki_exponent(0.1, 0.01, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_richardson_zaki_exponent_f32(0.1f, 0.01f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=4.845
f32: status=0 result=4.845
```

- **Method:** It uses the published Richardson and Zaki fit.

### `garside_al_dibouni_exponent`

- **In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Garside and Al-Dibouni.

- **Call:** `int32_t rm_fluidparticles_garside_al_dibouni_exponent(double re, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_garside_al_dibouni_exponent_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` in `_f32`) | 1 | the particle Reynolds number | It must be finite and 0 or more. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The exponent `n` (no unit). The return value is the status (0 means success).

- **Errors:**
  - `re` is not finite or is negative (`invalid_input`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_garside_al_dibouni_exponent(0.1, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_garside_al_dibouni_exponent_f32(0.1f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=5.07016143538934
f32: status=0 result=5.070161
```

- **Method:** It uses the published Garside and Al-Dibouni fit.

### `rowe_exponent`

- **In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Rowe.

- **Call:** `int32_t rm_fluidparticles_rowe_exponent(double re, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_rowe_exponent_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` in `_f32`) | 1 | the particle Reynolds number | It must be finite and 0 or more. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The exponent `n` (no unit). The return value is the status (0 means success).

- **Errors:**
  - `re` is not finite or is negative (`invalid_input`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_rowe_exponent(0.1, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_rowe_exponent_f32(0.1f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=4.62885984801711
f32: status=0 result=4.62886
```

- **Method:** It uses the published Rowe fit.

### `hindered_settling_velocity`

- **In plain words:** Tells you how fast a particle settles in a crowd, when you know how fast it settles alone.

- **Call:** `int32_t rm_fluidparticles_hindered_settling_velocity(double v_terminal, double voidage, double n, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_hindered_settling_velocity_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v_terminal` | `double` (`float` in `_f32`) | m/s | the speed of one particle alone | It must be finite. |
| `voidage` | `double` (`float` in `_f32`) | 1 | the part of the volume that is fluid | It must be more than 0 and at most 1. |
| `n` | `double` (`float` in `_f32`) | 1 | the exponent from one of the exponent functions | It must be 0 or more. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: m/s. The hindered speed, in m/s. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or is out of its limits (`invalid_input`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_hindered_settling_velocity(0.008, 0.4, 4.65, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_hindered_settling_velocity_f32(0.008f, 0.4f, 4.65f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.000112893502373297
f32: status=0 result=0.0001128935
```

- **Method:** It multiplies the single-particle speed by the voidage to the power `n`.

### `expanded_bed_voidage`

- **In plain words:** Tells you how open a bed of particles becomes when fluid flows up through it at a given speed.

- **Call:** `int32_t rm_fluidparticles_expanded_bed_voidage(double velocity, double v_terminal, double n, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_expanded_bed_voidage_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `velocity` | `double` (`float` in `_f32`) | m/s | the upward fluid speed | It must be finite and 0 or more. |
| `v_terminal` | `double` (`float` in `_f32`) | m/s | the speed of one particle alone | It must be more than 0. |
| `n` | `double` (`float` in `_f32`) | 1 | the exponent | It must be more than 0. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The voidage (no unit). The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or is out of its limits (`invalid_input`). Correct the input that `detail.field` names.
  - `velocity` is above `v_terminal` (`no_value`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_expanded_bed_voidage(0.004, 0.008, 4.65, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_expanded_bed_voidage_f32(0.004f, 0.008f, 4.65f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.861514053950488
f32: status=0 result=0.8615141
```

- **Method:** It reverses the hindered settling formula: the voidage is the speed ratio to the power 1 over `n`.

### `ergun_pressure_gradient`

- **In plain words:** Tells you how much pressure you lose for each metre of a packed bed. Use it to size a pump or a column.

- **Call:** `int32_t rm_fluidparticles_ergun_pressure_gradient(double diameter, double voidage, double velocity, double rho_fluid, double mu, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_ergun_pressure_gradient_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `double` (`float` in `_f32`) | m | grain diameter | It must be more than 0. |
| `voidage` | `double` (`float` in `_f32`) | 1 | the part of the bed volume that is empty | It must be more than 0 and less than 1. |
| `velocity` | `double` (`float` in `_f32`) | m/s | speed of the fluid if the bed were empty | It must be 0 or more. |
| `rho_fluid` | `double` (`float` in `_f32`) | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | `double` (`float` in `_f32`) | Pa s | fluid viscosity | It must be more than 0. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: Pa/m. The pressure drop for each metre of bed, in Pa/m. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or is out of its limits (`invalid_input`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_ergun_pressure_gradient(0.0001, 0.4, 0.01, 1000.0, 0.001, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_ergun_pressure_gradient_f32(0.0001f, 0.4f, 0.01f, 1000.0f, 0.001f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=860156.25
f32: status=0 result=860156.3
```

- **Method:** It adds a viscous term and an inertial term (the Ergun equation).

### `kta_pressure_gradient`

- **In plain words:** Tells you the pressure loss for each metre of a packed bed, with the KTA rule. Use it for beds with a voidage in a narrow band.

- **Call:** `int32_t rm_fluidparticles_kta_pressure_gradient(double diameter, double voidage, double velocity, double rho_fluid, double mu, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_kta_pressure_gradient_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `double` (`float` in `_f32`) | m | grain diameter | It must be more than 0. |
| `voidage` | `double` (`float` in `_f32`) | 1 | the part of the bed volume that is empty | It must be more than 0 and less than 1. |
| `velocity` | `double` (`float` in `_f32`) | m/s | speed of the fluid if the bed were empty | It must be 0 or more. |
| `rho_fluid` | `double` (`float` in `_f32`) | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | `double` (`float` in `_f32`) | Pa s | fluid viscosity | It must be more than 0. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: Pa/m. The pressure drop for each metre of bed, in Pa/m. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or is out of its limits (`invalid_input`). Correct the input that `detail.field` names.
  - `voidage` is below 0.36 or above 0.42 (`out_of_range`). Correct the input that `detail.field` names.
  - The bed Reynolds number is outside 1 to 1e5 (`out_of_range`, field `velocity`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_kta_pressure_gradient(0.0001, 0.4, 0.01, 1000.0, 0.001, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_kta_pressure_gradient_f32(0.0001f, 0.4f, 0.01f, 1000.0f, 0.001f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=926724.381089222
f32: status=0 result=926724.5
```

- **Method:** It uses the KTA correlation.

### `kozeny_carman_pressure_gradient`

- **In plain words:** Tells you the pressure loss for each metre of a packed bed when the flow is slow.

- **Call:** `int32_t rm_fluidparticles_kozeny_carman_pressure_gradient(double diameter, double voidage, double velocity, double rho_fluid, double mu, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_kozeny_carman_pressure_gradient_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `double` (`float` in `_f32`) | m | grain diameter | It must be more than 0. |
| `voidage` | `double` (`float` in `_f32`) | 1 | the part of the bed volume that is empty | It must be more than 0 and less than 1. |
| `velocity` | `double` (`float` in `_f32`) | m/s | speed of the fluid if the bed were empty | It must be 0 or more. |
| `rho_fluid` | `double` (`float` in `_f32`) | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | `double` (`float` in `_f32`) | Pa s | fluid viscosity | It must be more than 0. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: Pa/m. The pressure drop for each metre of bed, in Pa/m. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or is out of its limits (`invalid_input`). Correct the input that `detail.field` names.
  - The bed Reynolds number is above 10 (`out_of_range`, field `velocity`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_kozeny_carman_pressure_gradient(0.0001, 0.4, 0.01, 1000.0, 0.001, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_kozeny_carman_pressure_gradient_f32(0.0001f, 0.4f, 0.01f, 1000.0f, 0.001f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=1012500
f32: status=0 result=1012500
```

- **Method:** It uses the Kozeny-Carman equation, which holds for slow flow.

### `ergun_superficial_velocity`

- **In plain words:** Tells you how fast the fluid can flow through a packed bed for a pressure loss that you allow.

- **Call:** `int32_t rm_fluidparticles_ergun_superficial_velocity(double diameter, double voidage, double gradient, double rho_fluid, double mu, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_ergun_superficial_velocity_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `double` (`float` in `_f32`) | m | grain diameter | It must be more than 0. |
| `voidage` | `double` (`float` in `_f32`) | 1 | the part of the bed volume that is empty | It must be more than 0 and less than 1. |
| `gradient` | `double` (`float` in `_f32`) | Pa/m | the allowed pressure drop for each metre | It must be 0 or more. |
| `rho_fluid` | `double` (`float` in `_f32`) | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | `double` (`float` in `_f32`) | Pa s | fluid viscosity | It must be more than 0. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: m/s. The speed of the fluid if the bed were empty, in m/s. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or is out of its limits (`invalid_input`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_ergun_superficial_velocity(0.0001, 0.4, 1000.0, 1000.0, 0.001, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_ergun_superficial_velocity_f32(0.0001f, 0.4f, 1000.0f, 1000.0f, 0.001f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=1.18515787353436e-05
f32: status=0 result=1.185158e-05
```

- **Method:** It solves the Ergun equation for the speed.

### `ergun_minimum_fluidization_reynolds`

- **In plain words:** Tells you at which flow the bed starts to float, when you know the grain shape and the bed voidage.

- **Call:** `int32_t rm_fluidparticles_ergun_minimum_fluidization_reynolds(double ar, double voidage, double sphericity, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_ergun_minimum_fluidization_reynolds_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ar` | `double` (`float` in `_f32`) | 1 | the Archimedes number | It must be finite and 0 or more. |
| `voidage` | `double` (`float` in `_f32`) | 1 | the empty part of the bed at that point | It must be more than 0 and less than 1. |
| `sphericity` | `double` (`float` in `_f32`) | 1 | how close the grain is to a sphere | It must be more than 0 and at most 1. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The Reynolds number at minimum fluidization (no unit). The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or is out of its limits (`invalid_input`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_ergun_minimum_fluidization_reynolds(100.0, 0.4, 0.8, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_ergun_minimum_fluidization_reynolds_f32(100.0f, 0.4f, 0.8f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.0454789370311236
f32: status=0 result=0.04547894
```

- **Method:** It solves the Ergun balance between the weight of the bed and the pressure drop.

### `wen_yu_minimum_fluidization_reynolds`

- **In plain words:** Tells you at which flow the bed starts to float, with the fit of Wen and Yu. You only need the Archimedes number.

- **Call:** `int32_t rm_fluidparticles_wen_yu_minimum_fluidization_reynolds(double ar, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_wen_yu_minimum_fluidization_reynolds_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ar` | `double` (`float` in `_f32`) | 1 | the Archimedes number | It must be finite and 0 or more. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The Reynolds number at minimum fluidization (no unit). The return value is the status (0 means success).

- **Errors:**
  - `ar` is not finite or is negative (`invalid_input`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_wen_yu_minimum_fluidization_reynolds(100.0, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_wen_yu_minimum_fluidization_reynolds_f32(100.0f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.0604798544096526
f32: status=0 result=0.06047985
```

- **Method:** It uses a published curve fit.

### `chitester_minimum_fluidization_reynolds`

- **In plain words:** Tells you at which flow the bed starts to float, with the fit of Chitester and others. You only need the Archimedes number.

- **Call:** `int32_t rm_fluidparticles_chitester_minimum_fluidization_reynolds(double ar, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_chitester_minimum_fluidization_reynolds_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ar` | `double` (`float` in `_f32`) | 1 | the Archimedes number | It must be finite and 0 or more. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The Reynolds number at minimum fluidization (no unit). The return value is the status (0 means success).

- **Errors:**
  - `ar` is not finite or is negative (`invalid_input`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_chitester_minimum_fluidization_reynolds(100.0, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_chitester_minimum_fluidization_reynolds_f32(100.0f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.0859340650950564
f32: status=0 result=0.08593407
```

- **Method:** It uses a published curve fit.

### `grace_minimum_fluidization_reynolds`

- **In plain words:** Tells you at which flow the bed starts to float, with the fit of Grace. You only need the Archimedes number.

- **Call:** `int32_t rm_fluidparticles_grace_minimum_fluidization_reynolds(double ar, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_grace_minimum_fluidization_reynolds_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ar` | `double` (`float` in `_f32`) | 1 | the Archimedes number | It must be finite and 0 or more. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The Reynolds number at minimum fluidization (no unit). The return value is the status (0 means success).

- **Errors:**
  - `ar` is not finite or is negative (`invalid_input`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_grace_minimum_fluidization_reynolds(100.0, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_grace_minimum_fluidization_reynolds_f32(100.0f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.0748968833981112
f32: status=0 result=0.07489689
```

- **Method:** It uses a published curve fit.

### `wen_yu_voidage_inertial`

- **In plain words:** Gives the voidage of a bed at minimum fluidization from the sphericity, with the Wen-Yu formula for fast flow.

- **Call:** `int32_t rm_fluidparticles_wen_yu_voidage_inertial(double sphericity, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_wen_yu_voidage_inertial_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sphericity` | `double` (`float` in `_f32`) | 1 | sphericity of the particle | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_wen_yu_voidage_inertial(0.8, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_wen_yu_voidage_inertial_f32(0.8f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.446892166031702
f32: status=0 result=0.4468922
```

- **Method:** It evaluates the inertial form of the Wen-Yu correlation of the voidage against the sphericity.

### `wen_yu_voidage_viscous`

- **In plain words:** Gives the voidage of a bed at minimum fluidization from the sphericity, with the Wen-Yu formula for slow flow.

- **Call:** `int32_t rm_fluidparticles_wen_yu_voidage_viscous(double sphericity, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_wen_yu_voidage_viscous_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sphericity` | `double` (`float` in `_f32`) | 1 | sphericity of the particle | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_wen_yu_voidage_viscous(0.8, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_wen_yu_voidage_viscous_f32(0.8f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.431949386583019
f32: status=0 result=0.4319494
```

- **Method:** It evaluates the viscous form of the Wen-Yu correlation of the voidage against the sphericity.

### `fluidized_bed_pressure_drop`

- **In plain words:** Tells you the pressure that a fluidized bed loses. A bed that floats on the flow has a pressure drop equal to its weight for each unit of area.

- **Call:** `int32_t rm_fluidparticles_fluidized_bed_pressure_drop(double height, double voidage, double rho_particle, double rho_fluid, double g, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_fluidized_bed_pressure_drop_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `height` | `double` (`float` in `_f32`) | m | bed height | finite; the library checks the domain |
| `voidage` | `double` (`float` in `_f32`) | 1 | voidage | finite; the library checks the domain |
| `rho_particle` | `double` (`float` in `_f32`) | kg/m^3 | particle density | finite; the library checks the domain |
| `rho_fluid` | `double` (`float` in `_f32`) | kg/m^3 | fluid density | finite; the library checks the domain |
| `g` | `double` (`float` in `_f32`) | m/s^2 | gravity | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: Pa. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_fluidized_bed_pressure_drop(1.0, 0.4, 2650.0, 1000.0, 9.81, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_fluidized_bed_pressure_drop_f32(1.0f, 0.4f, 2650.0f, 1000.0f, 9.81f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=9711.9
f32: status=0 result=9711.901
```

- **Method:** It uses the weight of the particles, less buoyancy, for each unit of bed area.

### `bed_height_at_voidage`

- **In plain words:** Tells you how high a bed is after it expands to a new voidage.

- **Call:** `int32_t rm_fluidparticles_bed_height_at_voidage(double height0, double voidage0, double voidage, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_bed_height_at_voidage_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `height0` | `double` (`float` in `_f32`) | m | bed height before the expansion | finite; the library checks the domain |
| `voidage0` | `double` (`float` in `_f32`) | 1 | voidage before the expansion | finite; the library checks the domain |
| `voidage` | `double` (`float` in `_f32`) | 1 | voidage | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: m. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_bed_height_at_voidage(1.0, 0.4, 0.4, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_bed_height_at_voidage_f32(1.0f, 0.4f, 0.4f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=1
f32: status=0 result=1
```

- **Method:** It keeps the volume of the solid particles fixed and finds the height from the old and the new voidage.

### `richardson_minimum_fluidization_reynolds`

- **In plain words:** Gives the Reynolds number at which a bed starts to fluidize, with the Richardson formula.

- **Call:** `int32_t rm_fluidparticles_richardson_minimum_fluidization_reynolds(double ar, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_richardson_minimum_fluidization_reynolds_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ar` | `double` (`float` in `_f32`) | 1 | Archimedes number | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_richardson_minimum_fluidization_reynolds(100.0, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_richardson_minimum_fluidization_reynolds_f32(100.0f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.0709138371148958
f32: status=0 result=0.07091384
```

- **Method:** It evaluates the Richardson correlation of the minimum fluidization Reynolds number against the Archimedes number.

### `saxena_vogel_minimum_fluidization_reynolds`

- **In plain words:** Gives the Reynolds number at which a bed starts to fluidize, with the Saxena-Vogel formula.

- **Call:** `int32_t rm_fluidparticles_saxena_vogel_minimum_fluidization_reynolds(double ar, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_saxena_vogel_minimum_fluidization_reynolds_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ar` | `double` (`float` in `_f32`) | 1 | Archimedes number | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_saxena_vogel_minimum_fluidization_reynolds(100.0, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_saxena_vogel_minimum_fluidization_reynolds_f32(100.0f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.112683985746761
f32: status=0 result=0.112684
```

- **Method:** It evaluates the Saxena-Vogel correlation of the minimum fluidization Reynolds number against the Archimedes number.

### `babu_minimum_fluidization_reynolds`

- **In plain words:** Gives the Reynolds number at which a bed starts to fluidize, with the Babu formula.

- **Call:** `int32_t rm_fluidparticles_babu_minimum_fluidization_reynolds(double ar, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_babu_minimum_fluidization_reynolds_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ar` | `double` (`float` in `_f32`) | 1 | Archimedes number | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_babu_minimum_fluidization_reynolds(100.0, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_babu_minimum_fluidization_reynolds_f32(100.0f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.128583490809726
f32: status=0 result=0.1285835
```

- **Method:** It evaluates the Babu correlation of the minimum fluidization Reynolds number against the Archimedes number.

### `thonglimp_minimum_fluidization_reynolds`

- **In plain words:** Gives the Reynolds number at which a bed starts to fluidize, with the Thonglimp formula.

- **Call:** `int32_t rm_fluidparticles_thonglimp_minimum_fluidization_reynolds(double ar, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_thonglimp_minimum_fluidization_reynolds_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ar` | `double` (`float` in `_f32`) | 1 | Archimedes number | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_thonglimp_minimum_fluidization_reynolds(100.0, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_thonglimp_minimum_fluidization_reynolds_f32(100.0f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.0671754345094694
f32: status=0 result=0.06717543
```

- **Method:** It evaluates the Thonglimp correlation of the minimum fluidization Reynolds number against the Archimedes number.

### `drag_coefficient`

- **In plain words:** Gives the drag coefficient with the law that you choose. Use it when the law is a setting of your program.

- **Call:** `int32_t rm_fluidparticles_drag_coefficient(int32_t law, double sphericity, double re, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_drag_coefficient_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `law` | `int32_t` | - | drag law code | one of the `RM_FLUIDPARTICLES_LAW_` constants; other codes give `invalid_input` |
| `sphericity` | `double` (`float` in `_f32`) | 1 | particle sphericity | laws 0 to 9 ignore it; laws 10 and 11 need `0 < sphericity <= 1` |
| `re` | `double` (`float` in `_f32`) | 1 | the particle Reynolds number | It must be more than 0 and in the range of the law. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The drag coefficient `Cd` (no unit). The return value is the status (0 means success).

- **Errors:**
  - An input is not valid for the law (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the law (`out_of_range`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_drag_coefficient(RM_FLUIDPARTICLES_LAW_SCHILLER_NAUMANN, 0.8, 0.1, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_drag_coefficient_f32(RM_FLUIDPARTICLES_LAW_SCHILLER_NAUMANN, 0.8f, 0.1f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=247.401206145543
f32: status=0 result=247.4012
```

- **Method:** It calls the function of the law that you choose.

### `settling_velocity`

- **In plain words:** Tells you how fast a particle falls at a steady speed, with the drag law that you choose.

- **Call:** `int32_t rm_fluidparticles_settling_velocity(int32_t law, double sphericity, double diameter, double rho_particle, double rho_fluid, double mu, double g, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_settling_velocity_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `law` | `int32_t` | - | drag law code | one of the `RM_FLUIDPARTICLES_LAW_` constants; other codes give `invalid_input` |
| `sphericity` | `double` (`float` in `_f32`) | 1 | particle sphericity | laws 0 to 9 ignore it; laws 10 and 11 need `0 < sphericity <= 1` |
| `diameter` | `double` (`float` in `_f32`) | m | particle diameter | It must be more than 0. |
| `rho_particle` | `double` (`float` in `_f32`) | kg/m^3 | particle density | It must be more than 0. |
| `rho_fluid` | `double` (`float` in `_f32`) | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | `double` (`float` in `_f32`) | Pa s | fluid viscosity | It must be more than 0. |
| `g` | `double` (`float` in `_f32`) | m/s^2 | gravity | It must be more than 0. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: m/s. The steady speed, in m/s. The return value is the status (0 means success).

- **Errors:**
  - An input is not valid (`invalid_input`). Correct the input that `detail.field` names.
  - The answer is outside the range of the law (`out_of_range`). Correct the input that `detail.field` names.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_settling_velocity(RM_FLUIDPARTICLES_LAW_SCHILLER_NAUMANN, 0.8, 0.0001, 2650.0, 1000.0, 0.001, 9.81, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_settling_velocity_f32(RM_FLUIDPARTICLES_LAW_SCHILLER_NAUMANN, 0.8f, 0.0001f, 2650.0f, 1000.0f, 0.001f, 9.81f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.00796963582293183
f32: status=0 result=0.007969636
```

- **Method:** It runs the terminal velocity solver with the drag function of the law.

### `francis_wall_factor`

- **In plain words:** Tells you how much a tube wall slows a falling particle, with the Francis formula. A value of 1 means no effect.

- **Call:** `int32_t rm_fluidparticles_francis_wall_factor(double wall_ratio, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_francis_wall_factor_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `wall_ratio` | `double` (`float` in `_f32`) | 1 | particle diameter divided by tube diameter | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_francis_wall_factor(0.01, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_francis_wall_factor_f32(0.01f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.979066144888526
f32: status=0 result=0.9790664
```

- **Method:** It evaluates the Francis correlation of the wall factor against the wall ratio.

### `haberman_sayre_wall_factor`

- **In plain words:** Tells you how much a tube wall slows a falling particle, with the Haberman-Sayre formula. A value of 1 means no effect.

- **Call:** `int32_t rm_fluidparticles_haberman_sayre_wall_factor(double wall_ratio, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_haberman_sayre_wall_factor_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `wall_ratio` | `double` (`float` in `_f32`) | 1 | particle diameter divided by tube diameter | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_haberman_sayre_wall_factor(0.01, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_haberman_sayre_wall_factor_f32(0.01f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.978952086404306
f32: status=0 result=0.9789521
```

- **Method:** It evaluates the Haberman-Sayre correlation of the wall factor against the wall ratio.

### `munroe_wall_factor`

- **In plain words:** Tells you how much a tube wall slows a falling particle, with the Munroe formula. A value of 1 means no effect.

- **Call:** `int32_t rm_fluidparticles_munroe_wall_factor(double wall_ratio, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_munroe_wall_factor_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `wall_ratio` | `double` (`float` in `_f32`) | 1 | particle diameter divided by tube diameter | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_munroe_wall_factor(0.01, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_munroe_wall_factor_f32(0.01f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.999
f32: status=0 result=0.999
```

- **Method:** It evaluates the Munroe correlation of the wall factor against the wall ratio.

### `di_felice_wall_factor`

- **In plain words:** Tells you how much a tube wall slows a falling particle, with the Di Felice formula. It also depends on the Reynolds number.

- **Call:** `int32_t rm_fluidparticles_di_felice_wall_factor(double re, double wall_ratio, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_di_felice_wall_factor_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` in `_f32`) | 1 | particle Reynolds number | finite; the library checks the domain |
| `wall_ratio` | `double` (`float` in `_f32`) | 1 | particle diameter divided by tube diameter | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_di_felice_wall_factor(0.1, 0.01, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_di_felice_wall_factor_f32(0.1f, 0.01f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.978147808638121
f32: status=0 result=0.9781479
```

- **Method:** It evaluates the Di Felice correlation of the wall factor against the Reynolds number and the wall ratio.

### `dimensionless_diameter`

- **In plain words:** Gives the dimensionless diameter of a particle. It joins size, densities, viscosity and gravity in one number.

- **Call:** `int32_t rm_fluidparticles_dimensionless_diameter(double diameter, double rho_particle, double rho_fluid, double mu, double g, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_dimensionless_diameter_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `double` (`float` in `_f32`) | m | particle diameter | finite; the library checks the domain |
| `rho_particle` | `double` (`float` in `_f32`) | kg/m^3 | particle density | finite; the library checks the domain |
| `rho_fluid` | `double` (`float` in `_f32`) | kg/m^3 | fluid density | finite; the library checks the domain |
| `mu` | `double` (`float` in `_f32`) | Pa s | fluid viscosity | finite; the library checks the domain |
| `g` | `double` (`float` in `_f32`) | m/s^2 | gravity | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_dimensionless_diameter(0.0001, 2650.0, 1000.0, 0.001, 9.81, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_dimensionless_diameter_f32(0.0001f, 2650.0f, 1000.0f, 0.001f, 9.81f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=2.52959494002135
f32: status=0 result=2.529595
```

- **Method:** It is the cube root of the Archimedes number.

### `dimensionless_velocity`

- **In plain words:** Gives the dimensionless velocity of a particle. It joins speed, densities, viscosity and gravity in one number.

- **Call:** `int32_t rm_fluidparticles_dimensionless_velocity(double velocity, double rho_particle, double rho_fluid, double mu, double g, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_dimensionless_velocity_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `velocity` | `double` (`float` in `_f32`) | m/s | velocity | finite; the library checks the domain |
| `rho_particle` | `double` (`float` in `_f32`) | kg/m^3 | particle density | finite; the library checks the domain |
| `rho_fluid` | `double` (`float` in `_f32`) | kg/m^3 | fluid density | finite; the library checks the domain |
| `mu` | `double` (`float` in `_f32`) | Pa s | fluid viscosity | finite; the library checks the domain |
| `g` | `double` (`float` in `_f32`) | m/s^2 | gravity | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_dimensionless_velocity(0.01, 2650.0, 1000.0, 0.001, 9.81, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_dimensionless_velocity_f32(0.01f, 2650.0f, 1000.0f, 0.001f, 9.81f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.39532020885192
f32: status=0 result=0.3953202
```

- **Method:** It scales the velocity with the density, the viscosity and gravity, with a cube root.

### `stokes_number`

- **In plain words:** Gives the Stokes number. It tells you if a particle follows the flow (small number) or goes straight (big number).

- **Call:** `int32_t rm_fluidparticles_stokes_number(double velocity, double diameter, double rho_particle, double mu, double length, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_stokes_number_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `velocity` | `double` (`float` in `_f32`) | m/s | velocity | finite; the library checks the domain |
| `diameter` | `double` (`float` in `_f32`) | m | particle diameter | finite; the library checks the domain |
| `rho_particle` | `double` (`float` in `_f32`) | kg/m^3 | particle density | finite; the library checks the domain |
| `mu` | `double` (`float` in `_f32`) | Pa s | fluid viscosity | finite; the library checks the domain |
| `length` | `double` (`float` in `_f32`) | m | characteristic length of the flow | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_stokes_number(0.01, 0.0001, 2650.0, 0.001, 0.01, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_stokes_number_f32(0.01f, 0.0001f, 2650.0f, 0.001f, 0.01f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.00147222222222222
f32: status=0 result=0.001472222
```

- **Method:** It compares the relaxation time of the particle with the time that the flow needs to cross the length.

### `ferguson_church_dimensionless_velocity`

- **In plain words:** Gives the dimensionless settling velocity of a particle from its dimensionless diameter, with the Ferguson-Church formula.

- **Call:** `int32_t rm_fluidparticles_ferguson_church_dimensionless_velocity(double d_star, double c1, double c2, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_ferguson_church_dimensionless_velocity_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d_star` | `double` (`float` in `_f32`) | 1 | dimensionless diameter | finite; the library checks the domain |
| `c1` | `double` (`float` in `_f32`) | 1 | first constant of the formula | finite; the library checks the domain |
| `c2` | `double` (`float` in `_f32`) | 1 | second constant of the formula | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_ferguson_church_dimensionless_velocity(5.0, 18.0, 0.4, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_ferguson_church_dimensionless_velocity_f32(5.0f, 18.0f, 0.4f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=1.03632422714154
f32: status=0 result=1.036324
```

- **Method:** It evaluates the Ferguson-Church formula with the constants c1 and c2.

### `hadamard_rybczynski_factor`

- **In plain words:** Gives the factor by which a drop or a bubble has less drag than a solid sphere.

- **Call:** `int32_t rm_fluidparticles_hadamard_rybczynski_factor(double viscosity_ratio, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_hadamard_rybczynski_factor_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `viscosity_ratio` | `double` (`float` in `_f32`) | 1 | viscosity of the drop divided by the viscosity of the fluid | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_hadamard_rybczynski_factor(0.5, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_hadamard_rybczynski_factor_f32(0.5f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.777777777777778
f32: status=0 result=0.7777779
```

- **Method:** It evaluates the Hadamard-Rybczynski formula, which depends only on the viscosity ratio.

### `hadamard_rybczynski_drag_coefficient`

- **In plain words:** Gives the drag coefficient of a drop or a bubble in slow flow.

- **Call:** `int32_t rm_fluidparticles_hadamard_rybczynski_drag_coefficient(double re, double viscosity_ratio, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_hadamard_rybczynski_drag_coefficient_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` in `_f32`) | 1 | particle Reynolds number | finite; the library checks the domain |
| `viscosity_ratio` | `double` (`float` in `_f32`) | 1 | viscosity of the drop divided by the viscosity of the fluid | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_hadamard_rybczynski_drag_coefficient(0.1, 0.5, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_hadamard_rybczynski_drag_coefficient_f32(0.1f, 0.5f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=186.666666666667
f32: status=0 result=186.6667
```

- **Method:** It multiplies the Stokes drag coefficient by the Hadamard-Rybczynski factor.

### `hadamard_rybczynski_terminal_velocity`

- **In plain words:** Tells you how fast a drop or a bubble rises or falls at a steady speed in slow flow.

- **Call:** `int32_t rm_fluidparticles_hadamard_rybczynski_terminal_velocity(double diameter, double rho_particle, double rho_fluid, double mu, double mu_particle, double g, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_hadamard_rybczynski_terminal_velocity_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `double` (`float` in `_f32`) | m | particle diameter | finite; the library checks the domain |
| `rho_particle` | `double` (`float` in `_f32`) | kg/m^3 | particle density | finite; the library checks the domain |
| `rho_fluid` | `double` (`float` in `_f32`) | kg/m^3 | fluid density | finite; the library checks the domain |
| `mu` | `double` (`float` in `_f32`) | Pa s | fluid viscosity | finite; the library checks the domain |
| `mu_particle` | `double` (`float` in `_f32`) | Pa s | viscosity of the drop or bubble | finite; the library checks the domain |
| `g` | `double` (`float` in `_f32`) | m/s^2 | gravity | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: m/s. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_hadamard_rybczynski_terminal_velocity(2e-05, 2650.0, 1000.0, 0.001, 1e-05, 9.81, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_hadamard_rybczynski_terminal_velocity_f32(2e-05f, 2650.0f, 1000.0f, 0.001f, 1e-05f, 9.81f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.000536892118226601
f32: status=0 result=0.0005368921
```

- **Method:** It uses the Hadamard-Rybczynski formula for the force balance on a spherical drop.

### `holzer_sommerfeld_drag_coefficient`

- **In plain words:** Gives the drag coefficient of a particle that is not round, with the Holzer-Sommerfeld formula. It uses two sphericity values.

- **Call:** `int32_t rm_fluidparticles_holzer_sommerfeld_drag_coefficient(double re, double sphericity, double crosswise_sphericity, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_holzer_sommerfeld_drag_coefficient_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` in `_f32`) | 1 | particle Reynolds number | finite; the library checks the domain |
| `sphericity` | `double` (`float` in `_f32`) | 1 | sphericity of the particle | finite; the library checks the domain |
| `crosswise_sphericity` | `double` (`float` in `_f32`) | 1 | sphericity of the cross-section of the particle | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_holzer_sommerfeld_drag_coefficient(0.1, 0.8, 0.7, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_holzer_sommerfeld_drag_coefficient_f32(0.1f, 0.8f, 0.7f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=286.787786488081
f32: status=0 result=286.7878
```

- **Method:** It evaluates the Holzer-Sommerfeld correlation of the drag coefficient against the Reynolds number and two sphericities.

### `tran_cong_drag_coefficient`

- **In plain words:** Gives the drag coefficient of a particle that is not round, with the Tran-Cong formula. It uses the diameter ratio and the circularity.

- **Call:** `int32_t rm_fluidparticles_tran_cong_drag_coefficient(double re, double diameter_ratio, double circularity, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_tran_cong_drag_coefficient_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` in `_f32`) | 1 | particle Reynolds number | finite; the library checks the domain |
| `diameter_ratio` | `double` (`float` in `_f32`) | 1 | diameter ratio of the particle shape | finite; the library checks the domain |
| `circularity` | `double` (`float` in `_f32`) | 1 | circularity of the particle | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_tran_cong_drag_coefficient(0.1, 1.0, 1.0, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_tran_cong_drag_coefficient_f32(0.1f, 1.0f, 1.0f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=247.401206829234
f32: status=0 result=247.4012
```

- **Method:** It evaluates the Tran-Cong correlation of the drag coefficient against the Reynolds number, the diameter ratio and the circularity.

### `power_law_particle_reynolds_number`

- **In plain words:** Gives the Reynolds number of a sphere in a power law fluid.

- **Call:** `int32_t rm_fluidparticles_power_law_particle_reynolds_number(double velocity, double diameter, double rho_fluid, double consistency, double flow_index, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_power_law_particle_reynolds_number_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `velocity` | `double` (`float` in `_f32`) | m/s | relative speed | finite; the library checks the domain |
| `diameter` | `double` (`float` in `_f32`) | m | sphere or bubble diameter | finite; the library checks the domain |
| `rho_fluid` | `double` (`float` in `_f32`) | kg/m^3 | fluid density | finite; the library checks the domain |
| `consistency` | `double` (`float` in `_f32`) | Pa s^n | consistency of the fluid | finite; the library checks the domain |
| `flow_index` | `double` (`float` in `_f32`) | 1 | flow index of the fluid | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_power_law_particle_reynolds_number(0.01, 0.002, 1000.0, 0.5, 0.8, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_power_law_particle_reynolds_number_f32(0.01f, 0.002f, 1000.0f, 0.5f, 0.8f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.0551891864584486
f32: status=0 result=0.05518917
```

- **Method:** It uses the particle Reynolds number of a fluid with a power law viscosity.

### `power_law_drag_coefficient_amu`

- **In plain words:** Gives the drag coefficient of a sphere in a power law fluid, with the AMU fit.

- **Call:** `int32_t rm_fluidparticles_power_law_drag_coefficient_amu(double re, double flow_index, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_power_law_drag_coefficient_amu_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` in `_f32`) | 1 | Reynolds number | finite; the library checks the domain |
| `flow_index` | `double` (`float` in `_f32`) | 1 | flow index of the fluid | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_power_law_drag_coefficient_amu(0.5, 0.8, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_power_law_drag_coefficient_amu_f32(0.5f, 0.8f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=55.8359495968028
f32: status=0 result=55.83596
```

- **Method:** It evaluates the AMU fit of the drag coefficient against the Reynolds number and the flow index.

### `power_law_drag_coefficient_kmy`

- **In plain words:** Gives the drag coefficient of a sphere in a power law fluid, with the KMY fit.

- **Call:** `int32_t rm_fluidparticles_power_law_drag_coefficient_kmy(double re, double flow_index, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_power_law_drag_coefficient_kmy_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` in `_f32`) | 1 | Reynolds number | finite; the library checks the domain |
| `flow_index` | `double` (`float` in `_f32`) | 1 | flow index of the fluid | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_power_law_drag_coefficient_kmy(0.5, 0.8, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_power_law_drag_coefficient_kmy_f32(0.5f, 0.8f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=65.9156109706524
f32: status=0 result=65.91562
```

- **Method:** It evaluates the KMY fit of the drag coefficient against the Reynolds number and the flow index.

### `power_law_terminal_velocity_amu`

- **In plain words:** Gives the steady fall speed of a sphere in a power law fluid, with the AMU fit.

- **Call:** `int32_t rm_fluidparticles_power_law_terminal_velocity_amu(double diameter, double rho_particle, double rho_fluid, double consistency, double flow_index, double g, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_power_law_terminal_velocity_amu_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `double` (`float` in `_f32`) | m | sphere or bubble diameter | finite; the library checks the domain |
| `rho_particle` | `double` (`float` in `_f32`) | kg/m^3 | particle density | finite; the library checks the domain |
| `rho_fluid` | `double` (`float` in `_f32`) | kg/m^3 | fluid density | finite; the library checks the domain |
| `consistency` | `double` (`float` in `_f32`) | Pa s^n | consistency of the fluid | finite; the library checks the domain |
| `flow_index` | `double` (`float` in `_f32`) | 1 | flow index of the fluid | finite; the library checks the domain |
| `g` | `double` (`float` in `_f32`) | m/s^2 | gravity | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: m/s. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_power_law_terminal_velocity_amu(0.002, 2500.0, 1000.0, 0.5, 0.8, 9.81, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_power_law_terminal_velocity_amu_f32(0.002f, 2500.0f, 1000.0f, 0.5f, 0.8f, 9.81f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.00727987378908763
f32: status=0 result=0.007279877
```

- **Method:** It solves the force balance with the AMU fit of the drag coefficient.

### `power_law_terminal_velocity_kmy`

- **In plain words:** Gives the steady fall speed of a sphere in a power law fluid, with the KMY fit.

- **Call:** `int32_t rm_fluidparticles_power_law_terminal_velocity_kmy(double diameter, double rho_particle, double rho_fluid, double consistency, double flow_index, double g, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_power_law_terminal_velocity_kmy_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `double` (`float` in `_f32`) | m | sphere or bubble diameter | finite; the library checks the domain |
| `rho_particle` | `double` (`float` in `_f32`) | kg/m^3 | particle density | finite; the library checks the domain |
| `rho_fluid` | `double` (`float` in `_f32`) | kg/m^3 | fluid density | finite; the library checks the domain |
| `consistency` | `double` (`float` in `_f32`) | Pa s^n | consistency of the fluid | finite; the library checks the domain |
| `flow_index` | `double` (`float` in `_f32`) | 1 | flow index of the fluid | finite; the library checks the domain |
| `g` | `double` (`float` in `_f32`) | m/s^2 | gravity | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: m/s. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_power_law_terminal_velocity_kmy(0.002, 2500.0, 1000.0, 0.5, 0.8, 9.81, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_power_law_terminal_velocity_kmy_f32(0.002f, 2500.0f, 1000.0f, 0.5f, 0.8f, 9.81f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.00591603699101975
f32: status=0 result=0.00591604
```

- **Method:** It solves the force balance with the KMY fit of the drag coefficient.

### `gravity_yield_number`

- **In plain words:** Gives the ratio of the yield stress to the weight of a sphere in the fluid.

- **Call:** `int32_t rm_fluidparticles_gravity_yield_number(double yield_stress, double diameter, double rho_particle, double rho_fluid, double g, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_gravity_yield_number_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `yield_stress` | `double` (`float` in `_f32`) | Pa | yield stress | finite; the library checks the domain |
| `diameter` | `double` (`float` in `_f32`) | m | sphere or bubble diameter | finite; the library checks the domain |
| `rho_particle` | `double` (`float` in `_f32`) | kg/m^3 | particle density | finite; the library checks the domain |
| `rho_fluid` | `double` (`float` in `_f32`) | kg/m^3 | fluid density | finite; the library checks the domain |
| `g` | `double` (`float` in `_f32`) | m/s^2 | gravity | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_gravity_yield_number(5.0, 0.002, 2500.0, 1000.0, 9.81, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_gravity_yield_number_f32(5.0f, 0.002f, 2500.0f, 1000.0f, 9.81f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.169894665307509
f32: status=0 result=0.1698947
```

- **Method:** It divides the yield stress by the buoyant weight per area of the sphere.

### `eotvos_number`

- **In plain words:** Gives the Eotvos number of a bubble or a drop.

- **Call:** `int32_t rm_fluidparticles_eotvos_number(double diameter, double rho_particle, double rho_fluid, double surface_tension, double g, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_eotvos_number_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `double` (`float` in `_f32`) | m | sphere or bubble diameter | finite; the library checks the domain |
| `rho_particle` | `double` (`float` in `_f32`) | kg/m^3 | particle density | finite; the library checks the domain |
| `rho_fluid` | `double` (`float` in `_f32`) | kg/m^3 | fluid density | finite; the library checks the domain |
| `surface_tension` | `double` (`float` in `_f32`) | N/m | surface tension | finite; the library checks the domain |
| `g` | `double` (`float` in `_f32`) | m/s^2 | gravity | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_eotvos_number(0.004, 1.2, 1000.0, 0.072, 9.81, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_eotvos_number_f32(0.004f, 1.2f, 1000.0f, 0.072f, 9.81f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=2.177384
f32: status=0 result=2.177384
```

- **Method:** It compares the buoyancy force with the surface tension force.

### `morton_number`

- **In plain words:** Gives the Morton number of a bubble or a drop in a fluid.

- **Call:** `int32_t rm_fluidparticles_morton_number(double rho_particle, double rho_fluid, double mu, double surface_tension, double g, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_morton_number_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho_particle` | `double` (`float` in `_f32`) | kg/m^3 | particle density | finite; the library checks the domain |
| `rho_fluid` | `double` (`float` in `_f32`) | kg/m^3 | fluid density | finite; the library checks the domain |
| `mu` | `double` (`float` in `_f32`) | Pa s | dynamic viscosity | finite; the library checks the domain |
| `surface_tension` | `double` (`float` in `_f32`) | N/m | surface tension | finite; the library checks the domain |
| `g` | `double` (`float` in `_f32`) | m/s^2 | gravity | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_morton_number(1.2, 1000.0, 0.001, 0.072, 9.81, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_morton_number_f32(1.2f, 1000.0f, 0.001f, 0.072f, 9.81f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=2.62512538580247e-11
f32: status=0 result=2.625126e-11
```

- **Method:** It combines the fluid properties into one number that does not depend on the size.

### `mendelson_bubble_velocity`

- **In plain words:** Gives the rise speed of a large bubble, with the Mendelson formula.

- **Call:** `int32_t rm_fluidparticles_mendelson_bubble_velocity(double diameter, double rho_fluid, double surface_tension, double g, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_mendelson_bubble_velocity_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `double` (`float` in `_f32`) | m | sphere or bubble diameter | finite; the library checks the domain |
| `rho_fluid` | `double` (`float` in `_f32`) | kg/m^3 | fluid density | finite; the library checks the domain |
| `surface_tension` | `double` (`float` in `_f32`) | N/m | surface tension | finite; the library checks the domain |
| `g` | `double` (`float` in `_f32`) | m/s^2 | gravity | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: m/s. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_mendelson_bubble_velocity(0.02, 1000.0, 0.072, 9.81, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_mendelson_bubble_velocity_f32(0.02f, 1000.0f, 0.072f, 9.81f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.324499614791759
f32: status=0 result=0.3244996
```

- **Method:** It adds the wave speed of surface tension and of gravity.

### `davies_taylor_bubble_velocity`

- **In plain words:** Gives the rise speed of a spherical cap bubble, with the Davies and Taylor formula.

- **Call:** `int32_t rm_fluidparticles_davies_taylor_bubble_velocity(double curvature_radius, double g, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_davies_taylor_bubble_velocity_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature_radius` | `double` (`float` in `_f32`) | m | radius of curvature of the cap | finite; the library checks the domain |
| `g` | `double` (`float` in `_f32`) | m/s^2 | gravity | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: m/s. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_davies_taylor_bubble_velocity(0.02, 9.81, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_davies_taylor_bubble_velocity_f32(0.02f, 9.81f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.295296461204668
f32: status=0 result=0.2952965
```

- **Method:** It uses a factor times the root of the gravity and the radius of curvature.

### `bubble_drag_coefficient_tomiyama_clean`

- **In plain words:** Gives the drag coefficient of a bubble in a clean liquid, with the Tomiyama fit.

- **Call:** `int32_t rm_fluidparticles_bubble_drag_coefficient_tomiyama_clean(double re, double eotvos, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_bubble_drag_coefficient_tomiyama_clean_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` in `_f32`) | 1 | Reynolds number | finite; the library checks the domain |
| `eotvos` | `double` (`float` in `_f32`) | 1 | Eotvos number | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_bubble_drag_coefficient_tomiyama_clean(100.0, 1.0, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_bubble_drag_coefficient_tomiyama_clean_f32(100.0f, 1.0f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.533333333333333
f32: status=0 result=0.5333334
```

- **Method:** It takes the larger of the viscous and the shape terms of the fit.

### `bubble_drag_coefficient_tomiyama_contaminated`

- **In plain words:** Gives the drag coefficient of a bubble in a contaminated liquid, with the Tomiyama fit.

- **Call:** `int32_t rm_fluidparticles_bubble_drag_coefficient_tomiyama_contaminated(double re, double eotvos, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_bubble_drag_coefficient_tomiyama_contaminated_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` in `_f32`) | 1 | Reynolds number | finite; the library checks the domain |
| `eotvos` | `double` (`float` in `_f32`) | 1 | Eotvos number | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_bubble_drag_coefficient_tomiyama_contaminated(100.0, 1.0, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_bubble_drag_coefficient_tomiyama_contaminated_f32(100.0f, 1.0f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=1.09173109109487
f32: status=0 result=1.091731
```

- **Method:** It takes the larger of the viscous and the shape terms of the fit.

### `distorted_drag_coefficient_ishii_zuber`

- **In plain words:** Gives the drag coefficient of a distorted bubble or drop, with the Ishii and Zuber formula.

- **Call:** `int32_t rm_fluidparticles_distorted_drag_coefficient_ishii_zuber(double eotvos, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_distorted_drag_coefficient_ishii_zuber_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `eotvos` | `double` (`float` in `_f32`) | 1 | Eotvos number | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_distorted_drag_coefficient_ishii_zuber(2.0, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_distorted_drag_coefficient_ishii_zuber_f32(2.0f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.942809041582063
f32: status=0 result=0.942809
```

- **Method:** It evaluates a formula that depends on the Eotvos number only.

### `grace_terminal_velocity`

- **In plain words:** Gives the steady rise speed of a bubble or a drop, with the Grace fit.

- **Call:** `int32_t rm_fluidparticles_grace_terminal_velocity(double diameter, double rho_particle, double rho_fluid, double mu, double surface_tension, double g, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_grace_terminal_velocity_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `double` (`float` in `_f32`) | m | sphere or bubble diameter | finite; the library checks the domain |
| `rho_particle` | `double` (`float` in `_f32`) | kg/m^3 | particle density | finite; the library checks the domain |
| `rho_fluid` | `double` (`float` in `_f32`) | kg/m^3 | fluid density | finite; the library checks the domain |
| `mu` | `double` (`float` in `_f32`) | Pa s | dynamic viscosity | finite; the library checks the domain |
| `surface_tension` | `double` (`float` in `_f32`) | N/m | surface tension | finite; the library checks the domain |
| `g` | `double` (`float` in `_f32`) | m/s^2 | gravity | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: m/s. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_grace_terminal_velocity(0.004, 1.2, 1000.0, 0.001, 0.072, 9.81, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_grace_terminal_velocity_f32(0.004f, 1.2f, 1000.0f, 0.001f, 0.072f, 9.81f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.246058407711861
f32: status=0 result=0.2460584
```

- **Method:** It uses the Eotvos number and the Morton number to find the speed.

### `random_bed_voidage_jeschar`

- **In plain words:** Gives the void fraction of a random bed of spheres in a tube, with the Jeschar fit.

- **Call:** `int32_t rm_fluidparticles_random_bed_voidage_jeschar(double diameter_ratio, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_random_bed_voidage_jeschar_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter_ratio` | `double` (`float` in `_f32`) | 1 | sphere diameter divided by tube diameter | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_random_bed_voidage_jeschar(0.2, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_random_bed_voidage_jeschar_f32(0.2f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.443
f32: status=0 result=0.443
```

- **Method:** It evaluates the fit against the ratio of the sphere diameter to the tube diameter.

### `random_bed_voidage_dixon`

- **In plain words:** Gives the void fraction of a random bed of spheres in a tube, with the Dixon fit.

- **Call:** `int32_t rm_fluidparticles_random_bed_voidage_dixon(double diameter_ratio, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_random_bed_voidage_dixon_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter_ratio` | `double` (`float` in `_f32`) | 1 | sphere diameter divided by tube diameter | finite; the library checks the domain |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: no unit. The result of the function. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite or outside its domain (`invalid_input`). Correct the input that `detail.field` names.
  - An input is outside the range of the correlation (`out_of_range`). Use an input inside the range.
  - `out` is NULL (`null_pointer`, field `out`). Pass the address of a variable.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
int32_t status = rm_fluidparticles_random_bed_voidage_dixon(0.2, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_random_bed_voidage_dixon_f32(0.2f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=0.42648
f32: status=0 result=0.42648
```

- **Method:** It evaluates the fit against the ratio of the sphere diameter to the tube diameter.

### `basset_history_force`

- **In plain words:** Gives the Basset history force on a sphere. The force depends on how the speed of the sphere against the fluid changed in the past. You give the speeds at equal time steps.

- **Call:** `int32_t rm_fluidparticles_basset_history_force(const double *relative_velocity, size_t n, double dt, double diameter, double rho_fluid, double mu, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_basset_history_force_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `relative_velocity` | `const double *` (`const float *` in `_f32`) | m/s | speed of the sphere against the fluid, oldest first | not NULL; `n` readable values; all finite |
| `n` | `size_t` | 1 | number of values in `relative_velocity` | 2 or more |
| `dt` | `double` (`float` in `_f32`) | s | time between two values | It must be more than 0. |
| `diameter` | `double` (`float` in `_f32`) | m | sphere diameter | It must be more than 0. |
| `rho_fluid` | `double` (`float` in `_f32`) | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | `double` (`float` in `_f32`) | Pa s | fluid viscosity | It must be more than 0. |
| `out` | `double *` (`float *` in `_f32`) | - | where the result goes | not NULL, aligned, writable |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** `double` through `out` (`float` in `_f32`), unit: N. The force at the last time. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite, is 0 or less, or `n` is less than 2 (`invalid_input`). Correct the input that `detail.field` names.
  - `relative_velocity` or `out` is NULL (`null_pointer`). Pass a valid address.

- **Example:**

<!-- example -->
```c
double out = 0.0;
float out32 = 0.0f;
const double speed[4] = {0.0, 0.1, 0.2, 0.3};
const float speed32[4] = {0.0f, 0.1f, 0.2f, 0.3f};
int32_t status = rm_fluidparticles_basset_history_force(speed, 4, 0.01, 0.001, 1000.0, 0.001, &out, NULL);
(void)printf("f64: status=%d result=%.15g\n", (int)status, out);
status = rm_fluidparticles_basset_history_force_f32(speed32, 4, 0.01f, 0.001f, 1000.0f, 0.001f, &out32, NULL);
(void)printf("f32: status=%d result=%.7g\n", (int)status, (double)out32);
```
```text
f64: status=0 result=-9.2099403715184e-06
f32: status=0 result=-9.209941e-06
```

- **Method:** It sums the change of the speed over each time step with weights that fall with age, as in the Basset integral.

### `particle_trajectory_step`

- **In plain words:** Moves a sphere one time step in a steady fluid with gravity. It uses the drag law that you give. Call it again and again to follow the path.

- **Call:** `int32_t rm_fluidparticles_particle_trajectory_step(rm_fluidparticles_drag_fn drag, void *ctx, const double *state, double diameter, double rho_particle, double rho_fluid, double mu, double g, const double *fluid_velocity, double dt, double *out, rm_fluidparticles_error_detail *detail);` The single precision form is `rm_fluidparticles_particle_trajectory_step_f32`: each floating point value is a `float`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `drag` | `rm_fluidparticles_drag_fn` | - | your drag callback: it takes `re` and `ctx` and gives `Cd` | not NULL (NULL gives `null_pointer`); it must not unwind |
| `ctx` | `void *` | - | pointer that the library passes to `drag` unchanged | may be NULL |
| `state` | `const double *` (`const float *` in `_f32`) | m, m, m/s, m/s | 4 values: x, y, vx, vy | not NULL; all finite |
| `diameter` | `double` (`float` in `_f32`) | m | sphere diameter | It must be more than 0. |
| `rho_particle` | `double` (`float` in `_f32`) | kg/m^3 | sphere density | It must be more than 0. |
| `rho_fluid` | `double` (`float` in `_f32`) | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | `double` (`float` in `_f32`) | Pa s | fluid viscosity | It must be more than 0. |
| `g` | `double` (`float` in `_f32`) | m/s^2 | gravity in the positive y direction | It must be finite. |
| `fluid_velocity` | `const double *` (`const float *` in `_f32`) | m/s | 2 values: fluid speed in x and y | not NULL; all finite |
| `dt` | `double` (`float` in `_f32`) | s | time step | It must be more than 0. |
| `out` | `double *` (`float *` in `_f32`) | - | where the 4 new state values go | not NULL; room for 4 values |
| `detail` | `rm_fluidparticles_error_detail *` | - | error details | may be NULL |

- **Result:** 4 values through `out` (`float` in `_f32`): the new x, y, vx and vy. The return value is the status (0 means success).

- **Errors:**
  - An input is not finite, or is 0 or less where it must be more than 0 (`invalid_input`). Correct the input that `detail.field` names.
  - Your drag function gives a value that is not finite (`no_value`), or gives an error. An error in the callback does not go across the call: return a value that is not finite to show it.
  - `drag`, `state`, `fluid_velocity` or `out` is NULL (`null_pointer`). Pass a valid address.

- **Example:**

<!-- example -->
```c
double out[4] = {0.0, 0.0, 0.0, 0.0};
float out32[4] = {0.0f, 0.0f, 0.0f, 0.0f};
const double state[4] = {0.0, 0.0, 0.0, 0.0};
const float state32[4] = {0.0f, 0.0f, 0.0f, 0.0f};
const double flow[2] = {0.0, 0.0};
const float flow32[2] = {0.0f, 0.0f};
int32_t status = rm_fluidparticles_particle_trajectory_step(drag_cd, NULL, state, 0.0001, 2650.0, 1000.0, 0.001, 9.81, flow, 0.0001, out, NULL);
(void)printf("f64: status=%d vy=%.15g\n", (int)status, out[3]);
status = rm_fluidparticles_particle_trajectory_step_f32(drag_cd_f32, NULL, state32, 0.0001f, 2650.0f, 1000.0f, 0.001f, 9.81f, flow32, 0.0001f, out32, NULL);
(void)printf("f32: status=%d vy=%.7g\n", (int)status, (double)out32[3]);
```
```text
f64: status=0 vy=0.000499247588528645
f32: status=0 vy=0.0004992476
```

- **Method:** It uses the fourth-order Runge-Kutta method on the force balance with drag, gravity with buoyancy, and added mass.

## Prebuilt archives

Prebuilt archives are on the releases page: https://github.com/ricemath/ricemath-fluid-particles/releases

- **Name:** `ricemath-fluid-particles-capi-<version>-<target>.tar.gz`. On Windows the name ends in `.zip`. An archive for a fixed processor level has the level at the end: `ricemath-fluid-particles-capi-<version>-<target>-<level>`.
- **Archives:** the normal archive of each target comes first in the table. It runs on every processor of its target, and it is the one to use.

| Archive | Target | Level | Use |
|---|---|---|---|
| `...-x86_64-unknown-linux-gnu` | Linux x86-64 | baseline | Normal and recommended. |
| `...-aarch64-unknown-linux-gnu` | Linux ARM64 | baseline | Normal and recommended. |
| `...-x86_64-apple-darwin` | macOS Intel | baseline | Normal and recommended. |
| `...-aarch64-apple-darwin` | macOS Apple silicon | baseline | Normal and recommended. |
| `...-x86_64-pc-windows-msvc` | Windows x86-64 | baseline | Normal and recommended. |
| `...-aarch64-pc-windows-msvc` | Windows on ARM64 | baseline | Normal and recommended. |
| `...-x86_64-unknown-linux-gnu-x86-64-v3` | Linux x86-64 | x86-64-v3 | Only for a processor with AVX2. |
| `...-x86_64-unknown-linux-gnu-x86-64-v4` | Linux x86-64 | x86-64-v4 | Only for a processor with AVX-512. |
| `...-x86_64-pc-windows-msvc-x86-64-v3` | Windows x86-64 | x86-64-v3 | Only for a processor with AVX2. |
| `...-x86_64-pc-windows-msvc-x86-64-v4` | Windows x86-64 | x86-64-v4 | Only for a processor with AVX-512. |

- **Result bits:** the level archives are built with fused multiply-add switched off. Each level archive gives the same result bits as the normal archive; the release workflow replays the reference results to check this. If the build machine has no AVX-512, the v4 archive is built and not run: the release text says `<target> x86-64-v4: built and not run`.
- **See the level of a processor** on Linux with `/lib64/ld-linux-x86-64.so.2 --help`. The list at the end names the levels that the processor supports, for example `x86-64-v3 (supported, searched)`.
- **A program stops** on a processor below the level of its archive (illegal instruction). Use the normal archive when you do not know the processor.
- **Content:** the header `include/ricemath_fluidparticles.h`, the shared and static libraries in `lib/`, and the files `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
- **Verify** the download with the file `SHA256SUMS.txt` of the same release:

```sh
sha256sum -c SHA256SUMS.txt
```

## Errors

Zero means success. An error status is `kind + 256 * (position + 1)` when the C argument position is known. Positions start at zero and include `out`. With no position, the status is just `kind`. For an error, `(status >> 8) - 1` gives the position, or -1. `rm_fluidparticles_error_kind(status)` returns `status & 255`. `rm_fluidparticles_error_kind_name(status)` returns the name of the kind from this table. Other kinds have the name `unknown`.

| Kind | Name | Meaning | What to do |
|---|---|---|---|
| 0 | ok | Success | Use the result. |
| 1 | invalid_input | Input outside its domain | Correct the input that `detail.field` names. |
| 2 | out_of_range | Outside the correlation range | Use an input inside the range of the method. |
| 3 | no_value | No finite result | Use smaller inputs, or check the drag callback. |
| 4 | no_convergence | Solver did not converge | Check the inputs and the `re_max` value. |
| 5 | null_pointer | Null output or callback | Pass a valid pointer. |
| 6 | panic | Caught internal Rust panic | Report it as an issue. |
| 7 | unknown_error | Core error variant unknown to this version | Update the library. |

`rm_fluidparticles_version()` returns the version of the core crate. The returned strings are static and end with NUL: never free or modify them.

Pass a pointer to `rm_fluidparticles_error_detail` as `detail` to learn more about an error. It has this layout (208 bytes on every target):

| Member | C type | Byte offset |
|---|---|---|
| code | int32_t | 0 |
| set | uint32_t | 4 |
| expected | uint64_t | 8 |
| found | uint64_t | 16 |
| index | uint64_t | 24 |
| expected_value | double | 32 |
| found_value | double | 40 |
| field | char[32] | 48 |
| reason | char[128] | 80 |

`code` equals the returned status. The numeric members are valid only when their `set` bits are set: `RM_FLUIDPARTICLES_DETAIL_EXPECTED` (1), `RM_FLUIDPARTICLES_DETAIL_FOUND` (2), `RM_FLUIDPARTICLES_DETAIL_INDEX` (4), `RM_FLUIDPARTICLES_DETAIL_EXPECTED_VALUE` (8) and `RM_FLUIDPARTICLES_DETAIL_FOUND_VALUE` (16). No error in this version carries a number, so `set` and all numeric members are zero.

`field` gives the name of the core input; the position in the status gives the C argument. For example, an `out_of_range` error on the Archimedes number that `terminal_velocity` computes inside has no C position, but its field is `ar`. `reason` keeps the reason of the core error. Both arrays hold NUL-terminated UTF-8 text with zero-filled tails. The text is cut at a UTF-8 boundary if it is too long. An error without a named input has an empty field.

Rules for pointers and memory:

- `detail` may be NULL. This is never a null-pointer error. Otherwise it must be aligned, writable and not shared with another argument. Use one separate struct for each call in progress, including nested callback calls. The function writes the whole struct once, and does not read its old contents. After a success, the whole struct is zero.
- `out` must not be NULL. It must be aligned, writable and not shared with another argument. On success, the library writes it once. On an error, it leaves `out` unchanged. A NULL `out` gives kind 5 with field `out`.
- The library cannot check a pointer that is not NULL but not valid, or two arguments that overlap. These are errors of the caller.
- The library owns no memory that you must free. You own `out`, `detail` and `ctx`.
- With the default `std` feature, the library catches an internal Rust panic and returns kind 6. The no_std static library has a panic handler that loops instead. The callback must not unwind in either build.
- There is no stored error state. Independent calls may run at the same time with separate `out` and `detail` storage. Make access to a shared callback context safe yourself.

## Number types

- `rm_fluidparticles_<function>` takes `double` and writes a `double`.
- `rm_fluidparticles_<function>_f32` takes `float` and writes a `float`. The law and context arguments keep their types.
- Each result has the same bits as the Rust result in the same precision. The library computes in single precision for `_f32`.
- Inputs follow the order of the Rust function, then `out`, then `detail`. The three helpers `rm_fluidparticles_error_kind`, `rm_fluidparticles_error_kind_name` and `rm_fluidparticles_version` have no `_f32` form and no `detail` argument.
- The status codes and the law codes are stable.

## Accuracy

The file [`docs/validation-report.json`](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/validation-report.json) has 86 rows: each function of the Rust crate, for `f64` and for `f32`. The rows cover 4684 test cases, with valid inputs and with inputs that must give an error. The results were compared with mpmath at 70 digits, and with the Python package `fluids` (with numpy and scipy in float64). The C library gives the same bits as the Rust crate. For each function, the report gives the largest error in units of `eps * scale`. The largest value of all rows is 39.34 (`khan_richardson_drag_coefficient`, `f64`). The coefficients of some correlations are the commonly quoted forms.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-particles/blob/main/CHANGELOG.md).

- **0.1.1 (2026-12-13):** The C library has a static and a shared library, with the header `capi/include/ricemath_fluidparticles.h`. Each function exists in `f64` and in `f32`. The static library works without the Rust standard library. You build it from a checkout of this repository. It is not in a package registry.
- **0.1.0 (2026-12-08):** First release of the Rust crate. The C library calls the same code.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-fluid-particles/issues).

The batch functions and `batch_kernel` are in the Rust library only.
Not in this language: stokes_drag_coefficient_batch, oseen_drag_coefficient_batch, rouse_drag_coefficient_batch, batch_kernel

## Numbers with an uncertainty

See also the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/guide/numbers-with-an-uncertainty.md).

The optional header `ricemath_fluid_particles_uncertain.h` includes `ricemath_fluidparticles.h` and adds measured calls. A program that uses only the plain calls needs neither the optional header nor any new type. Both headers are in the `include/` folder of the release archive, and the library needs no new dependency.

Each real input of a plain function becomes an `rm_measured` (a `value` and a `std_dev`, in the plain argument order). The `std_dev` is one standard deviation, in the same unit as the value (for example metres, or the plain unit of that input). A `std_dev` of 0 marks an exact input. The output is an `rm_measured_out`: `value`, `std_dev` and `note`. The `_f32` and `_f32_u` names use single precision. The value bits equal those of the plain call.

Plain and measured calls side by side:

```c
double cd = 0.0;
rm_measured re = { 0.5, 0.0005 };
rm_measured_out out;
rm_fluidparticles_stokes_drag_coefficient(0.5, &cd, NULL);      /* plain */
rm_fluidparticles_stokes_drag_coefficient_u(re, &out, NULL);    /* measured */
```

A bad `std_dev` (negative, infinite or NaN) is status 8 and names the field `std_dev`. A nominal value outside the range is the same error as in the plain call. When the single output cannot be given an uncertainty, the status is 10. After a failure the output memory is unchanged.

### Read note even when the status is 0

A status of 0 can still carry a note. A note of 0 means nothing to report. Otherwise `note = kind + 256 * (input position + 1)`. Kind 1 is `near_limit`: an input within two standard deviations reaches a limit or a corner of the range, and the value is still valid. Kind 2 is `unavailable`: for that output the value and `std_dev` are NaN, while the other outputs stay valid. `rm_fluidparticles_note_text(note)` gives the text.

[`capi/examples/uncertain_example.c`](https://github.com/ricemath/ricemath-fluid-particles/blob/main/capi/examples/uncertain_example.c) reads note for an ordinary input and for an input near the limit of the Stokes correlation:

<!-- expected output of capi/examples/uncertain_example.c -->
```text
ordinary: plain=48 value=48 std_dev=0.048 note=0 (none)
near limit: plain=24.2424 value=24.2424 std_dev=0.244873 note=257 (near_limit: an input interval reaches a limit or a corner)
propagate: value=48 std_dev=0.048 gradient=-96
```

### Correlated propagation

The lower-level `_propagate` form takes the inputs as arrays: `values`, `std_devs`, a `correlation` matrix (row-major, n by n, or NULL for independent inputs) and an optional `gradient` array of n entries. A bad matrix is status 9.

```c
const double values[1] = { 0.5 };
const double std_devs[1] = { 0.0005 };
double gradient[1];
rm_fluidparticles_stokes_drag_coefficient_propagate(values, std_devs, NULL, &out, gradient, NULL);
```

## Rust uncertainty forms

`drag_coefficient_u`, `settling_velocity_u` and `basset_history_force_u`:
not exported, the C form comes with its own task. These Rust forms accept
measured shape fields or a measured history with caller-owned work storage.
The language bindings expose the C forms listed on their own pages.

## Technical notes

These notes are for people who build and maintain the C library.

`capi/` is a thin C layer over the Rust crate. The header `capi/include/ricemath_fluidparticles.h` is generated from the C layer: do not edit it by hand. Regenerate it with this command. The gate checks that it matches the generator output.

```sh
python3 -I tools/gen_capi.py
```

The gate builds the no_std static library with this command, if the target is installed:

```sh
cargo rustc --offline --locked -j 2 --release -p ricemath-fluid-particles-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
```

That archive is `target/thumbv7em-none-eabihf/release/libricemath_fluid_particles_capi.a`. It has a panic handler that loops. Use it with a compatible embedded linker setup.

The status codes and law codes are stable for the .NET, Java, Perl and Ada bindings. The test `capi/tests/page_examples.rs` builds the library, compiles each example of this page, runs it and compares its output with the block after it.

[`capi/examples/example.c`](https://github.com/ricemath/ricemath-fluid-particles/blob/main/capi/examples/example.c) is a C99 program for a sand grain in water: diameter 1e-4 m, particle density 2650 kg/m^3, water density 1000 kg/m^3, viscosity 1e-3 Pa s and gravity 9.81 m/s^2. It shows a law selection, a callback, both precisions and caller-owned error details. The gate compiles it with the static and shared libraries and compares both outputs with this block.

<!-- expected output of capi/examples/example.c -->
```text
Stokes Cd: 48
Archimedes number: 16.1865
Settling velocity: 0.00796963582293183 m/s
Stokes terminal velocity: 0.0089925 m/s
Callback terminal velocity: 0.00796963582293183 m/s
Ergun pressure gradient: 10078.125 Pa/m
Settling velocity f32: 0.00796964 m/s
Stokes at Re=2: status=258 kind=2 name=out_of_range position=0 field=re reason=above the upper end of the stated range of the correlation
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
