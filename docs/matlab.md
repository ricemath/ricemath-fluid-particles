# ricemath.fluidparticles, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-particles/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-particles/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-particles/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-particles/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#vb)

This library calculates how small particles move through a fluid. A fluid is a gas or a liquid. For example, you can ask how fast a grain of sand sinks in a river. You can also ask how much pressure you lose when water flows through a tube that is full of gravel. Engineers, scientists and students use it to size filters, settling tanks and fluidized beds. You give it sizes, densities and fluid properties in SI units (metres, kilograms, seconds). It gives you a number back, or an error that says what is wrong with your input. It never guesses outside the range where a published method is valid.

This page is for MATLAB and Octave. The functions are in the package `ricemath.fluidparticles`. Units are SI: metres, kilograms and seconds. In a table, `none` means that the value has no unit.

## Install

The package is not in a package registry. You build it from a checkout of this repository. These steps are for Linux. MATLAB on other platforms needs its own linker flags.

- **Supported versions:** Octave 8.0.0 or newer, or MATLAB (the build uses the `-R2018a` API).
- **You need:** a C compiler, Rust with Cargo, Python 3, and `mkoctfile` (Octave) or `mex` (MATLAB).
- **Tests:** the gate tests Octave. MATLAB needs a MATLAB licence that the gate does not have, so the MATLAB build and `checkcode` are steps for the owner.

Build the MEX file with Octave, from the repository root:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-fluid-particles-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_fluid_particles_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_fluidparticles_mex.mex
```

Then install the package in Octave and load it:

```octave
root = pwd();
addpath(fullfile(root, 'matlab/src'), fullfile(root, 'matlab/generated'), ...
        fullfile(root, 'target/matlab'));
addpath(fullfile(root, 'matlab/pkg'));
archive = build_pkg(tempname(), fullfile(root, 'target/matlab/ricemath_fluidparticles_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-fluidparticles');
```

In MATLAB, build the MEX file with `mex` (see Build with MATLAB in the Technical notes). Then use `addpath`. MATLAB does not use the package archive.

The import line is the call prefix. Write `ricemath.fluidparticles.` before each function name. In a new Octave session, run `pkg load ricemath-fluidparticles` first.

## Quick start

This program prints five results and one error. It is the file [matlab/examples/example.m](https://github.com/ricemath/ricemath-fluid-particles/blob/main/matlab/examples/example.m).

```matlab
% Example of the MATLAB and Octave binding; units are SI.
% Copyright (c) 2026 Kevin J. Rice
fprintf('Particle Reynolds number: %.12g\n', ...
        ricemath.fluidparticles.particle_reynolds_number(0.01, 1e-4, 1000, 1e-3));
fprintf('Stokes Cd (single): %.12g\n', ...
        ricemath.fluidparticles.stokes_drag_coefficient(single(0.5)));
fprintf('Settling velocity: %.12g m/s\n', ...
        ricemath.fluidparticles.settling_velocity(2, 1, 1e-4, 2650, 1000, 1e-3, 9.81));
fprintf('Ergun pressure gradient: %.12g Pa/m\n', ...
        ricemath.fluidparticles.ergun_pressure_gradient(0.001, 0.4, 0.01, 1000, 0.001));
fprintf('Wen-Yu minimum fluidization Re: %.12g\n', ...
        ricemath.fluidparticles.wen_yu_minimum_fluidization_reynolds(100));
[result, err] = ricemath.fluidparticles.stokes_drag_coefficient(0);
fprintf('Error (empty result %d): %s; status %.12g\n', isempty(result), err.message, err.status);
```

<!-- expected output of matlab/examples/example.m -->
```text
Particle Reynolds number: 1
Stokes Cd (single): 48
Settling velocity: 0.00796963582293 m/s
Ergun pressure gradient: 10078.125 Pa/m
Wen-Yu minimum fluidization Re: 0.0604798544097
Error (empty result 1): invalid input re: must be greater than 0; status 257
```

This program catches an error. A call with one output throws an error. The field `identifier` names the kind of error.

```matlab
try
    ricemath.fluidparticles.stokes_drag_coefficient(0);
catch err
    disp(err.identifier);
end
```

```text
ricemath:fluidparticles:invalid_input
```

## Functions

Each function has its own section. This index gives the first sentence of each description.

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
| [`cheng_drag_coefficient`](#cheng_drag_coefficient) | Gives the drag on a sphere with a short formula by Cheng. |
| [`khan_richardson_drag_coefficient`](#khan_richardson_drag_coefficient) | Gives the drag on a sphere with a short formula by Khan and Richardson. |
| [`swamee_ojha_drag_coefficient`](#swamee_ojha_drag_coefficient) | Gives the drag on a sphere with a short formula by Swamee and Ojha. |
| [`rouse_drag_coefficient`](#rouse_drag_coefficient) | Gives the drag on a sphere with the simple formula that Rouse proposed. |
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
| [`drag_coefficient`](#drag_coefficient) | Gives the drag coefficient with the law that you choose. |
| [`settling_velocity`](#settling_velocity) | Tells you how fast a particle falls at a steady speed, with the drag law that you choose. |
| [`almedeij_drag_coefficient`](#almedeij_drag_coefficient) | Gives the drag coefficient of a sphere with the fit of Almedeij. |
| [`babu_minimum_fluidization_reynolds`](#babu_minimum_fluidization_reynolds) | Gives the Reynolds number at which a bed starts to fluidize, with the fit of Babu. |
| [`bed_height_at_voidage`](#bed_height_at_voidage) | Gives the height of a bed after it expands to a new voidage. |
| [`ceylan_drag_coefficient`](#ceylan_drag_coefficient) | Gives the drag coefficient of a sphere with the fit of Ceylan. |
| [`di_felice_wall_factor`](#di_felice_wall_factor) | Gives the factor by which a tube wall slows a falling sphere, with the formula of Di Felice. |
| [`dimensionless_diameter`](#dimensionless_diameter) | Gives the diameter of a particle as a number with no unit. |
| [`dimensionless_velocity`](#dimensionless_velocity) | Gives the speed of a particle as a number with no unit. |
| [`engelund_hansen_drag_coefficient`](#engelund_hansen_drag_coefficient) | Gives the drag coefficient of a sphere with the fit of Engelund and Hansen. |
| [`ferguson_church_dimensionless_velocity`](#ferguson_church_dimensionless_velocity) | Gives the settling speed of a particle as a number with no unit, with the law of Ferguson and Church. |
| [`fluidized_bed_pressure_drop`](#fluidized_bed_pressure_drop) | Gives the pressure that a fluidized bed loses. |
| [`francis_wall_factor`](#francis_wall_factor) | Gives the factor by which a tube wall slows a falling sphere, with the formula of Francis. |
| [`graf_drag_coefficient`](#graf_drag_coefficient) | Gives the drag coefficient of a sphere with the fit of Graf. |
| [`haberman_sayre_wall_factor`](#haberman_sayre_wall_factor) | Gives the factor by which a tube wall slows a falling sphere, with the formula of Haberman and Sayre. |
| [`hadamard_rybczynski_drag_coefficient`](#hadamard_rybczynski_drag_coefficient) | Gives the drag coefficient of a fluid sphere in slow flow, such as a bubble or a drop. |
| [`hadamard_rybczynski_factor`](#hadamard_rybczynski_factor) | Gives the factor by which a fluid sphere, such as a bubble or a drop, drags less than a solid sphere. |
| [`hadamard_rybczynski_terminal_velocity`](#hadamard_rybczynski_terminal_velocity) | Gives the steady speed of a fluid sphere, such as a bubble or a drop, in slow flow. |
| [`holzer_sommerfeld_drag_coefficient`](#holzer_sommerfeld_drag_coefficient) | Gives the drag coefficient of a particle that is not round, with the fit of Holzer and Sommerfeld. |
| [`mikhailov_freire_drag_coefficient`](#mikhailov_freire_drag_coefficient) | Gives the drag coefficient of a sphere with the fit of Mikhailov and Freire. |
| [`munroe_wall_factor`](#munroe_wall_factor) | Gives the factor by which a tube wall slows a falling sphere, with the formula of Munroe. |
| [`richardson_minimum_fluidization_reynolds`](#richardson_minimum_fluidization_reynolds) | Gives the Reynolds number at which a bed starts to fluidize, with the fit of Richardson. |
| [`saxena_vogel_minimum_fluidization_reynolds`](#saxena_vogel_minimum_fluidization_reynolds) | Gives the Reynolds number at which a bed starts to fluidize, with the fit of Saxena and Vogel. |
| [`stokes_number`](#stokes_number) | Tells you how well a particle follows the fluid around an obstacle. |
| [`thonglimp_minimum_fluidization_reynolds`](#thonglimp_minimum_fluidization_reynolds) | Gives the Reynolds number at which a bed starts to fluidize, with the fit of Thonglimp. |
| [`tran_cong_drag_coefficient`](#tran_cong_drag_coefficient) | Gives the drag coefficient of a particle that is not round, with the fit of Tran-Cong. |
| [`wen_yu_voidage_inertial`](#wen_yu_voidage_inertial) | Gives the voidage of a bed at minimum fluidization when inertia rules the flow, with the Wen-Yu fit. |
| [`wen_yu_voidage_viscous`](#wen_yu_voidage_viscous) | Gives the voidage of a bed at minimum fluidization when viscosity rules the flow, with the Wen-Yu fit. |
| [`version`](#version) | Tells you which version of the library you use. |

### Calls, arrays and drag laws

- Write `ricemath.fluidparticles.` before each call. Give the arguments in the order of the **Call** line.
- Inputs are real, full numeric or logical arrays. A scalar broadcasts to the shape of the other inputs. Arrays must share exactly one shape, and the result has this shape. An empty array gives an empty array.
- `terminal_reynolds_number` and `terminal_velocity` take a function handle `drag(re)` that returns a real scalar drag coefficient. Choose `re_max` inside the valid range of your drag law. An exception in your function is thrown again after the C code returns, also with two outputs. A result of the wrong type gives the error `ricemath:fluidparticles:callback_error`.
- `drag_coefficient` and `settling_velocity` take a numeric `law` code and `sphericity`, in C order. The codes are 0 Stokes, 1 Oseen, 2 Schiller-Naumann, 3 Clift-Gauvin, 4 Haider-Levenspiel sphere, 5 Morrison, 6 Cheng, 7 Khan-Richardson, 8 Swamee-Ojha, 9 Rouse, 10 Haider-Levenspiel shape, 11 Ganser. Codes 0 through 9 ignore sphericity. See the C API for shape limits.
- Single precision: pass `single` values to get a `single` result from any function below. See [Number types](#number-types).

### `particle_reynolds_number`

- **In plain words:** Tells you if the flow around a moving particle is smooth or turbulent. You need it before you pick a drag law.

- **Call:** `out = ricemath.fluidparticles.particle_reynolds_number(velocity, diameter, rho_fluid, mu)` or `[out, err] = ricemath.fluidparticles.particle_reynolds_number(velocity, diameter, rho_fluid, mu)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `velocity` | double or single, scalar or array | m/s | Speed of the particle against the fluid | It must be finite |
| `diameter` | double or single, scalar or array | m | Particle diameter | It must be more than 0 |
| `rho_fluid` | double or single, scalar or array | kg/m^3 | Fluid density | It must be more than 0 |
| `mu` | double or single, scalar or array | Pa s | Fluid viscosity | It must be more than 0 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The Reynolds number `Re` (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or a positive input is 0 or less (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.particle_reynolds_number(0.01, 1e-4, 1000, 1e-3));
```

```text
1
```

- **Method:** It multiplies density, speed and diameter, and divides by the viscosity.

### `packed_bed_reynolds_number`

- **In plain words:** Tells you if the flow between the grains of a packed bed is smooth or turbulent. Use it for a bed of particles, not for one particle.

- **Call:** `out = ricemath.fluidparticles.packed_bed_reynolds_number(velocity, diameter, rho_fluid, mu, voidage)` or `[out, err] = ricemath.fluidparticles.packed_bed_reynolds_number(velocity, diameter, rho_fluid, mu, voidage)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `velocity` | double or single, scalar or array | m/s | Speed of the fluid if the bed were empty | It must be finite |
| `diameter` | double or single, scalar or array | m | Grain diameter | It must be more than 0 |
| `rho_fluid` | double or single, scalar or array | kg/m^3 | Fluid density | It must be more than 0 |
| `mu` | double or single, scalar or array | Pa s | Fluid viscosity | It must be more than 0 |
| `voidage` | double or single, scalar or array | none | The part of the bed volume that is empty | It must be more than 0 and less than 1 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The bed Reynolds number `Re'` (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or a positive input is 0 or less (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - `voidage` is 0 or less, or 1 or more (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.packed_bed_reynolds_number(0.01, 1e-3, 1000, 1e-3, 0.45));
```

```text
18.1818181818
```

- **Method:** It takes the particle Reynolds number and divides it by one minus the voidage.

### `archimedes_number`

- **In plain words:** Tells you how strongly gravity drives a particle through a fluid, compared with the drag of the fluid. You need it to find the terminal speed.

- **Call:** `out = ricemath.fluidparticles.archimedes_number(diameter, rho_particle, rho_fluid, mu, g)` or `[out, err] = ricemath.fluidparticles.archimedes_number(diameter, rho_particle, rho_fluid, mu, g)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | double or single, scalar or array | m | Particle diameter | It must be more than 0 |
| `rho_particle` | double or single, scalar or array | kg/m^3 | Particle density | It must be more than 0 |
| `rho_fluid` | double or single, scalar or array | kg/m^3 | Fluid density | It must be more than 0 |
| `mu` | double or single, scalar or array | Pa s | Fluid viscosity | It must be more than 0 |
| `g` | double or single, scalar or array | m/s^2 | Gravity | It must be more than 0 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The Archimedes number `Ar` (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or is 0 or less (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.archimedes_number(1e-4, 2650, 1000, 1e-3, 9.81));
```

```text
16.1865
```

- **Method:** It combines the density difference, gravity, diameter and viscosity in one number.

### `stokes_drag_coefficient`

- **In plain words:** Gives the drag on a sphere when the flow is very slow and smooth. Use it for tiny particles in a thick fluid.

- **Call:** `out = ricemath.fluidparticles.stokes_drag_coefficient(re)` or `[out, err] = ricemath.fluidparticles.stokes_drag_coefficient(re)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | double or single, scalar or array | none | The particle Reynolds number | It must be finite, more than 0, and at most 1 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The drag coefficient `Cd` (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - `re` is not finite, or is 0 or less (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - `re` is above 1 (`OutOfRange`). The crate does not go outside the range of the method. Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.stokes_drag_coefficient(0.5));
```

```text
48
```

- **Method:** It divides 24 by the Reynolds number.

### `oseen_drag_coefficient`

- **In plain words:** Gives the drag on a sphere for slow flow, a little more exact than the Stokes value.

- **Call:** `out = ricemath.fluidparticles.oseen_drag_coefficient(re)` or `[out, err] = ricemath.fluidparticles.oseen_drag_coefficient(re)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | double or single, scalar or array | none | The particle Reynolds number | It must be finite, more than 0, and at most 5 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The drag coefficient `Cd` (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - `re` is not finite, or is 0 or less (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - `re` is above 5 (`OutOfRange`). The crate does not go outside the range of the method. Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.oseen_drag_coefficient(0.5));
```

```text
52.5
```

- **Method:** It is the Stokes value with one correction term.

### `schiller_naumann_drag_coefficient`

- **In plain words:** Gives the drag on a sphere for flow from slow up to fast but not yet chaotic. It is a good default for many sand and droplet jobs.

- **Call:** `out = ricemath.fluidparticles.schiller_naumann_drag_coefficient(re)` or `[out, err] = ricemath.fluidparticles.schiller_naumann_drag_coefficient(re)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | double or single, scalar or array | none | The particle Reynolds number | It must be finite, more than 0, and at most 1000 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The drag coefficient `Cd` (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - `re` is not finite, or is 0 or less (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - `re` is above 1000 (`OutOfRange`). The crate does not go outside the range of the method. Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.schiller_naumann_drag_coefficient(10));
```

```text
4.15106594049
```

- **Method:** It is the Stokes value with a correction for faster flow.

### `clift_gauvin_drag_coefficient`

- **In plain words:** Gives the drag on a sphere over a very wide range of flow speed. Use it when the flow can be fast.

- **Call:** `out = ricemath.fluidparticles.clift_gauvin_drag_coefficient(re)` or `[out, err] = ricemath.fluidparticles.clift_gauvin_drag_coefficient(re)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | double or single, scalar or array | none | The particle Reynolds number | It must be finite, more than 0, and at most 3e5 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The drag coefficient `Cd` (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - `re` is not finite, or is 0 or less (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - `re` is above 3e5 (`OutOfRange`). The crate does not go outside the range of the method. Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.clift_gauvin_drag_coefficient(10));
```

```text
4.13473803041
```

- **Method:** It uses a published curve fit of measured data.

### `haider_levenspiel_drag_coefficient`

- **In plain words:** Gives the drag on a sphere with the sphere form of the Haider and Levenspiel fit.

- **Call:** `out = ricemath.fluidparticles.haider_levenspiel_drag_coefficient(re)` or `[out, err] = ricemath.fluidparticles.haider_levenspiel_drag_coefficient(re)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | double or single, scalar or array | none | The particle Reynolds number | It must be finite, more than 0, and at most 2.6e5 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The drag coefficient `Cd` (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - `re` is not finite, or is 0 or less (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - `re` is above 2.6e5 (`OutOfRange`). The crate does not go outside the range of the method. Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.haider_levenspiel_drag_coefficient(10));
```

```text
4.31853027052
```

- **Method:** It uses a published curve fit of measured data.

### `morrison_drag_coefficient`

- **In plain words:** Gives the drag on a sphere for the widest range of the sphere fits of this library.

- **Call:** `out = ricemath.fluidparticles.morrison_drag_coefficient(re)` or `[out, err] = ricemath.fluidparticles.morrison_drag_coefficient(re)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | double or single, scalar or array | none | The particle Reynolds number | It must be finite, more than 0, and at most 1e6 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The drag coefficient `Cd` (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - `re` is not finite, or is 0 or less (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - `re` is above 1e6 (`OutOfRange`). The crate does not go outside the range of the method. Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.morrison_drag_coefficient(10));
```

```text
3.96758325984
```

- **Method:** It uses a published curve fit of measured data.

### `cheng_drag_coefficient`

- **In plain words:** Gives the drag on a sphere with a short formula by Cheng. Use it when you want a simple explicit formula.

- **Call:** `out = ricemath.fluidparticles.cheng_drag_coefficient(re)` or `[out, err] = ricemath.fluidparticles.cheng_drag_coefficient(re)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | double or single, scalar or array | none | The particle Reynolds number | It must be finite, more than 0, and at most 2e5 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The drag coefficient `Cd` (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - `re` is not finite, or is 0 or less (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - `re` is above 2e5 (`OutOfRange`). The crate does not go outside the range of the method. Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.cheng_drag_coefficient(10));
```

```text
4.25548325106
```

- **Method:** It adds two simple terms that follow the Reynolds number.

### `khan_richardson_drag_coefficient`

- **In plain words:** Gives the drag on a sphere with a short formula by Khan and Richardson.

- **Call:** `out = ricemath.fluidparticles.khan_richardson_drag_coefficient(re)` or `[out, err] = ricemath.fluidparticles.khan_richardson_drag_coefficient(re)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | double or single, scalar or array | none | The particle Reynolds number | It must be finite, more than 0, and at most 1e5 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The drag coefficient `Cd` (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - `re` is not finite, or is 0 or less (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - `re` is above 1e5 (`OutOfRange`). The crate does not go outside the range of the method. Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.khan_richardson_drag_coefficient(10));
```

```text
4.16965830888
```

- **Method:** It uses a published explicit curve fit.

### `swamee_ojha_drag_coefficient`

- **In plain words:** Gives the drag on a sphere with a short formula by Swamee and Ojha.

- **Call:** `out = ricemath.fluidparticles.swamee_ojha_drag_coefficient(re)` or `[out, err] = ricemath.fluidparticles.swamee_ojha_drag_coefficient(re)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | double or single, scalar or array | none | The particle Reynolds number | It must be finite, more than 0, and at most 1.5e5 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The drag coefficient `Cd` (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - `re` is not finite, or is 0 or less (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - `re` is above 1.5e5 (`OutOfRange`). The crate does not go outside the range of the method. Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.swamee_ojha_drag_coefficient(10));
```

```text
4.32096948358
```

- **Method:** It uses a published explicit curve fit.

### `rouse_drag_coefficient`

- **In plain words:** Gives the drag on a sphere with the simple formula that Rouse proposed.

- **Call:** `out = ricemath.fluidparticles.rouse_drag_coefficient(re)` or `[out, err] = ricemath.fluidparticles.rouse_drag_coefficient(re)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | double or single, scalar or array | none | The particle Reynolds number | It must be finite, more than 0, and at most 2e5 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The drag coefficient `Cd` (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - `re` is not finite, or is 0 or less (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - `re` is above 2e5 (`OutOfRange`). The crate does not go outside the range of the method. Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.rouse_drag_coefficient(10));
```

```text
3.68868329805
```

- **Method:** It uses a published explicit curve fit.

### `haider_levenspiel_shape_drag_coefficient`

- **In plain words:** Gives the drag on a grain that is not round, when you know its sphericity.

- **Call:** `out = ricemath.fluidparticles.haider_levenspiel_shape_drag_coefficient(re, sphericity)` or `[out, err] = ricemath.fluidparticles.haider_levenspiel_shape_drag_coefficient(re, sphericity)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | double or single, scalar or array | none | The particle Reynolds number | It must be finite, more than 0, and at most 2.6e5 |
| `sphericity` | double or single, scalar or array | none | How close the particle is to a sphere | 1 is a sphere. It must be at least 0.026 and at most 1 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The drag coefficient `Cd` (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - `re` or `sphericity` is not finite, or is 0 or less, or `sphericity` is above 1 (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - `re` is above 2.6e5 (`OutOfRange`). Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
  - `sphericity` is below 0.026 (`OutOfRange`). Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.haider_levenspiel_shape_drag_coefficient(10, 0.8));
```

```text
4.77352188602
```

- **Method:** It uses a published curve fit that has the sphericity as a parameter.

### `ganser_drag_coefficient`

- **In plain words:** Gives the drag on a grain of about equal size in all directions (such as a cube or a rounded stone), when you know its sphericity.

- **Call:** `out = ricemath.fluidparticles.ganser_drag_coefficient(re, sphericity)` or `[out, err] = ricemath.fluidparticles.ganser_drag_coefficient(re, sphericity)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | double or single, scalar or array | none | The particle Reynolds number | It must be finite, more than 0, and at most 1e5 |
| `sphericity` | double or single, scalar or array | none | How close the particle is to a sphere | 1 is a sphere. It must be at least 0.1 and at most 1 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The drag coefficient `Cd` (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - `re` or `sphericity` is not finite, or is 0 or less, or `sphericity` is above 1 (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - `re` is above 1e5 (`OutOfRange`). Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
  - `sphericity` is below 0.1 (`OutOfRange`). Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.ganser_drag_coefficient(10, 0.8));
```

```text
5.16155447521
```

- **Method:** It uses a published curve fit for isometric particles.

### `terminal_reynolds_number`

- **In plain words:** Finds the Reynolds number of a particle that falls at its steady speed. Use it when you pick the drag law yourself.

- **Call:** `out = ricemath.fluidparticles.terminal_reynolds_number(drag, ar, re_max)` or `[out, err] = ricemath.fluidparticles.terminal_reynolds_number(drag, ar, re_max)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `drag` | function handle | none | Your drag function. It takes `re` and returns `Cd`. | It must return a real scalar. |
| `ar` | double or single, scalar or array | none | The Archimedes number | It must be finite and 0 or more |
| `re_max` | double or single, scalar or array | none | The largest Reynolds number that your drag law accepts | It must be finite and more than 0 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The Reynolds number at the steady speed (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - `ar` or `re_max` is not valid (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - The answer is above `re_max` (`OutOfRange`). Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
  - Your drag function gives an error. The function passes that error on. The function rethrows the error of your function.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.terminal_reynolds_number(@(re) 24 ./ re, 0.5, 1));
```

```text
0.0277777777778
```

- **Method:** It solves the balance of gravity and drag by bracketing and bisection.

### `terminal_velocity`

- **In plain words:** Tells you how fast a particle falls at a steady speed in a fluid, with the drag law that you give. Use it for sand in water, dust in air and similar jobs.

- **Call:** `out = ricemath.fluidparticles.terminal_velocity(drag, diameter, rho_particle, rho_fluid, mu, g, re_max)` or `[out, err] = ricemath.fluidparticles.terminal_velocity(drag, diameter, rho_particle, rho_fluid, mu, g, re_max)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `drag` | function handle | none | Your drag function. It takes `re` and returns `Cd`. | It must return a real scalar. |
| `diameter` | double or single, scalar or array | m | Particle diameter | It must be more than 0 |
| `rho_particle` | double or single, scalar or array | kg/m^3 | Particle density | It must be more than 0 |
| `rho_fluid` | double or single, scalar or array | kg/m^3 | Fluid density | It must be more than 0 |
| `mu` | double or single, scalar or array | Pa s | Fluid viscosity | It must be more than 0 |
| `g` | double or single, scalar or array | m/s^2 | Gravity | It must be more than 0 |
| `re_max` | double or single, scalar or array | none | The largest Reynolds number that your drag law accepts | It must be more than 0 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The steady speed, in m/s.
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or is 0 or less (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - The answer is above `re_max` (`OutOfRange`). Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
  - Your drag function gives an error. The function passes that error on. The function rethrows the error of your function.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.terminal_velocity(@(re) 24 ./ re, 2e-5, 2650, 1000, 1e-3, 9.81, 1));
```

```text
0.0003597
```

- **Method:** It finds the Reynolds number from the force balance, then turns it into a speed.

### `stokes_terminal_velocity`

- **In plain words:** Tells you how fast a small particle falls in a thick fluid. It is the quick closed formula for slow flow.

- **Call:** `out = ricemath.fluidparticles.stokes_terminal_velocity(diameter, rho_particle, rho_fluid, mu, g)` or `[out, err] = ricemath.fluidparticles.stokes_terminal_velocity(diameter, rho_particle, rho_fluid, mu, g)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | double or single, scalar or array | m | Particle diameter | It must be more than 0 |
| `rho_particle` | double or single, scalar or array | kg/m^3 | Particle density | It must be more than 0 |
| `rho_fluid` | double or single, scalar or array | kg/m^3 | Fluid density | It must be more than 0 |
| `mu` | double or single, scalar or array | Pa s | Fluid viscosity | It must be more than 0 |
| `g` | double or single, scalar or array | m/s^2 | Gravity | It must be more than 0 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The steady speed, in m/s.
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or is 0 or less (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - The particle Reynolds number of the answer is above 1 (`OutOfRange`, named `diameter`). Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.stokes_terminal_velocity(2e-5, 2650, 1000, 1e-3, 9.81));
```

```text
0.0003597
```

- **Method:** It uses the Stokes formula: gravity times diameter squared times the density difference, divided by 18 times the viscosity.

### `stokes_relaxation_time`

- **In plain words:** Tells you how long a particle needs to adjust to a new fluid speed. A short time means that it follows the fluid fast.

- **Call:** `out = ricemath.fluidparticles.stokes_relaxation_time(diameter, rho_particle, mu)` or `[out, err] = ricemath.fluidparticles.stokes_relaxation_time(diameter, rho_particle, mu)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | double or single, scalar or array | m | Particle diameter | It must be more than 0 |
| `rho_particle` | double or single, scalar or array | kg/m^3 | Particle density | It must be more than 0 |
| `mu` | double or single, scalar or array | Pa s | Fluid viscosity | It must be more than 0 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The relaxation time `tau`, in s.
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or is 0 or less (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.stokes_relaxation_time(1e-4, 2650, 1e-3));
```

```text
0.00147222222222
```

- **Method:** It uses the Stokes formula: density times diameter squared, divided by 18 times the viscosity.

### `stokes_transient_velocity`

- **In plain words:** Tells you how fast a particle moves some time after it starts to fall or to slow down.

- **Call:** `out = ricemath.fluidparticles.stokes_transient_velocity(time, tau, v0, v_terminal)` or `[out, err] = ricemath.fluidparticles.stokes_transient_velocity(time, tau, v0, v_terminal)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `time` | double or single, scalar or array | s | Time since the start | It must be 0 or more |
| `tau` | double or single, scalar or array | s | The relaxation time | It must be more than 0 |
| `v0` | double or single, scalar or array | m/s | The speed at the start | It must be finite |
| `v_terminal` | double or single, scalar or array | m/s | The steady speed | It must be finite |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The speed at `time`, in m/s.
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, `time` is negative, or `tau` is 0 or less (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.stokes_transient_velocity(0.001, 0.002, 0, 0.1));
```

```text
0.0393469340287
```

- **Method:** The speed moves from `v0` to `v_terminal` with an exponential decay.

### `stokes_transient_distance`

- **In plain words:** Tells you how far a particle has moved some time after it starts to fall or to slow down.

- **Call:** `out = ricemath.fluidparticles.stokes_transient_distance(time, tau, v0, v_terminal)` or `[out, err] = ricemath.fluidparticles.stokes_transient_distance(time, tau, v0, v_terminal)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `time` | double or single, scalar or array | s | Time since the start | It must be 0 or more |
| `tau` | double or single, scalar or array | s | The relaxation time | It must be more than 0 |
| `v0` | double or single, scalar or array | m/s | The speed at the start | It must be finite |
| `v_terminal` | double or single, scalar or array | m/s | The steady speed | It must be finite |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The distance moved, in m.
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, `time` is negative, or `tau` is 0 or less (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.stokes_transient_distance(0.001, 0.002, 0, 0.1));
```

```text
2.13061319425e-05
```

- **Method:** It adds up the speed over time in closed form.

### `richardson_zaki_exponent`

- **In plain words:** Gives the exponent that tells how strongly a crowd of particles slows the settling. It also counts the effect of the tube wall.

- **Call:** `out = ricemath.fluidparticles.richardson_zaki_exponent(re, wall_ratio)` or `[out, err] = ricemath.fluidparticles.richardson_zaki_exponent(re, wall_ratio)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | double or single, scalar or array | none | The particle Reynolds number | It must be finite and 0 or more |
| `wall_ratio` | double or single, scalar or array | none | Particle diameter divided by tube diameter | It must be 0 or more and less than 1 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The exponent `n` (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - `re` or `wall_ratio` is not finite or is out of its limits (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.richardson_zaki_exponent(10, 0.1));
```

```text
4.96455146703
```

- **Method:** It uses the published Richardson and Zaki fit.

### `garside_al_dibouni_exponent`

- **In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Garside and Al-Dibouni.

- **Call:** `out = ricemath.fluidparticles.garside_al_dibouni_exponent(re)` or `[out, err] = ricemath.fluidparticles.garside_al_dibouni_exponent(re)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | double or single, scalar or array | none | The particle Reynolds number | It must be finite and 0 or more |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The exponent `n` (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - `re` is not finite or is negative (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.garside_al_dibouni_exponent(10));
```

```text
4.03754792103
```

- **Method:** It uses the published Garside and Al-Dibouni fit.

### `rowe_exponent`

- **In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Rowe.

- **Call:** `out = ricemath.fluidparticles.rowe_exponent(re)` or `[out, err] = ricemath.fluidparticles.rowe_exponent(re)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | double or single, scalar or array | none | The particle Reynolds number | It must be finite and 0 or more |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The exponent `n` (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - `re` is not finite or is negative (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.rowe_exponent(10));
```

```text
3.53087490513
```

- **Method:** It uses the published Rowe fit.

### `hindered_settling_velocity`

- **In plain words:** Tells you how fast a particle settles in a crowd, when you know how fast it settles alone.

- **Call:** `out = ricemath.fluidparticles.hindered_settling_velocity(v_terminal, voidage, n)` or `[out, err] = ricemath.fluidparticles.hindered_settling_velocity(v_terminal, voidage, n)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v_terminal` | double or single, scalar or array | m/s | The speed of one particle alone | It must be finite |
| `voidage` | double or single, scalar or array | none | The part of the volume that is fluid | It must be more than 0 and at most 1 |
| `n` | double or single, scalar or array | none | The exponent from one of the exponent functions | It must be 0 or more |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The hindered speed, in m/s.
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite or is out of its limits (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.hindered_settling_velocity(0.1, 0.45, 4.65));
```

```text
0.00244027173175
```

- **Method:** It multiplies the single-particle speed by the voidage to the power `n`.

### `expanded_bed_voidage`

- **In plain words:** Tells you how open a bed of particles becomes when fluid flows up through it at a given speed.

- **Call:** `out = ricemath.fluidparticles.expanded_bed_voidage(velocity, v_terminal, n)` or `[out, err] = ricemath.fluidparticles.expanded_bed_voidage(velocity, v_terminal, n)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `velocity` | double or single, scalar or array | m/s | The upward fluid speed | It must be finite and 0 or more |
| `v_terminal` | double or single, scalar or array | m/s | The speed of one particle alone | It must be more than 0 |
| `n` | double or single, scalar or array | none | The exponent | It must be more than 0 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The voidage (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite or is out of its limits (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - `velocity` is above `v_terminal` (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.expanded_bed_voidage(0.01, 0.1, 4.65));
```

```text
0.609461444353
```

- **Method:** It reverses the hindered settling formula: the voidage is the speed ratio to the power 1 over `n`.

### `ergun_pressure_gradient`

- **In plain words:** Tells you how much pressure you lose for each metre of a packed bed. Use it to size a pump or a column.

- **Call:** `out = ricemath.fluidparticles.ergun_pressure_gradient(diameter, voidage, velocity, rho_fluid, mu)` or `[out, err] = ricemath.fluidparticles.ergun_pressure_gradient(diameter, voidage, velocity, rho_fluid, mu)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | double or single, scalar or array | m | Grain diameter | It must be more than 0 |
| `voidage` | double or single, scalar or array | none | The part of the bed volume that is empty | It must be more than 0 and less than 1 |
| `velocity` | double or single, scalar or array | m/s | Speed of the fluid if the bed were empty | It must be 0 or more |
| `rho_fluid` | double or single, scalar or array | kg/m^3 | Fluid density | It must be more than 0 |
| `mu` | double or single, scalar or array | Pa s | Fluid viscosity | It must be more than 0 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The pressure drop for each metre of bed, in Pa/m.
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite or is out of its limits (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.ergun_pressure_gradient(1e-3, 0.45, 0.01, 1000, 1e-3));
```

```text
6035.66529492
```

- **Method:** It adds a viscous term and an inertial term (the Ergun equation).

### `kta_pressure_gradient`

- **In plain words:** Tells you the pressure loss for each metre of a packed bed, with the KTA rule. Use it for beds with a voidage in a narrow band.

- **Call:** `out = ricemath.fluidparticles.kta_pressure_gradient(diameter, voidage, velocity, rho_fluid, mu)` or `[out, err] = ricemath.fluidparticles.kta_pressure_gradient(diameter, voidage, velocity, rho_fluid, mu)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | double or single, scalar or array | m | Grain diameter | It must be more than 0 |
| `voidage` | double or single, scalar or array | none | The part of the bed volume that is empty | It must be more than 0 and less than 1 |
| `velocity` | double or single, scalar or array | m/s | Speed of the fluid if the bed were empty | It must be 0 or more |
| `rho_fluid` | double or single, scalar or array | kg/m^3 | Fluid density | It must be more than 0 |
| `mu` | double or single, scalar or array | Pa s | Fluid viscosity | It must be more than 0 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The pressure drop for each metre of bed, in Pa/m.
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite or is out of its limits (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - `voidage` is below 0.36 or above 0.42 (`OutOfRange`). Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
  - The bed Reynolds number is outside 1 to 1e5 (`OutOfRange`, named `velocity`). Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.kta_pressure_gradient(1e-3, 0.4, 0.01, 1000, 1e-3));
```

```text
11122.7930455
```

- **Method:** It uses the KTA correlation.

### `kozeny_carman_pressure_gradient`

- **In plain words:** Tells you the pressure loss for each metre of a packed bed when the flow is slow.

- **Call:** `out = ricemath.fluidparticles.kozeny_carman_pressure_gradient(diameter, voidage, velocity, rho_fluid, mu)` or `[out, err] = ricemath.fluidparticles.kozeny_carman_pressure_gradient(diameter, voidage, velocity, rho_fluid, mu)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | double or single, scalar or array | m | Grain diameter | It must be more than 0 |
| `voidage` | double or single, scalar or array | none | The part of the bed volume that is empty | It must be more than 0 and less than 1 |
| `velocity` | double or single, scalar or array | m/s | Speed of the fluid if the bed were empty | It must be 0 or more |
| `rho_fluid` | double or single, scalar or array | kg/m^3 | Fluid density | It must be more than 0 |
| `mu` | double or single, scalar or array | Pa s | Fluid viscosity | It must be more than 0 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The pressure drop for each metre of bed, in Pa/m.
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite or is out of its limits (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - The bed Reynolds number is above 10 (`OutOfRange`, named `velocity`). Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.kozeny_carman_pressure_gradient(1e-3, 0.45, 0.001, 1000, 1e-3));
```

```text
597.530864198
```

- **Method:** It uses the Kozeny-Carman equation, which holds for slow flow.

### `ergun_superficial_velocity`

- **In plain words:** Tells you how fast the fluid can flow through a packed bed for a pressure loss that you allow.

- **Call:** `out = ricemath.fluidparticles.ergun_superficial_velocity(diameter, voidage, gradient, rho_fluid, mu)` or `[out, err] = ricemath.fluidparticles.ergun_superficial_velocity(diameter, voidage, gradient, rho_fluid, mu)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | double or single, scalar or array | m | Grain diameter | It must be more than 0 |
| `voidage` | double or single, scalar or array | none | The part of the bed volume that is empty | It must be more than 0 and less than 1 |
| `gradient` | double or single, scalar or array | Pa/m | The allowed pressure drop for each metre | It must be 0 or more |
| `rho_fluid` | double or single, scalar or array | kg/m^3 | Fluid density | It must be more than 0 |
| `mu` | double or single, scalar or array | Pa s | Fluid viscosity | It must be more than 0 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The speed of the fluid if the bed were empty, in m/s.
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite or is out of its limits (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.ergun_superficial_velocity(1e-3, 0.45, 1000, 1000, 1e-3));
```

```text
0.00192930807623
```

- **Method:** It solves the Ergun equation for the speed.

### `ergun_minimum_fluidization_reynolds`

- **In plain words:** Tells you at which flow the bed starts to float, when you know the grain shape and the bed voidage.

- **Call:** `out = ricemath.fluidparticles.ergun_minimum_fluidization_reynolds(ar, voidage, sphericity)` or `[out, err] = ricemath.fluidparticles.ergun_minimum_fluidization_reynolds(ar, voidage, sphericity)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ar` | double or single, scalar or array | none | The Archimedes number | It must be finite and 0 or more |
| `voidage` | double or single, scalar or array | none | The empty part of the bed at that point | It must be more than 0 and less than 1 |
| `sphericity` | double or single, scalar or array | none | How close the grain is to a sphere | It must be more than 0 and at most 1 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The Reynolds number at minimum fluidization (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite or is out of its limits (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.ergun_minimum_fluidization_reynolds(1000, 0.45, 0.8));
```

```text
0.698626537521
```

- **Method:** It solves the Ergun balance between the weight of the bed and the pressure drop.

### `wen_yu_minimum_fluidization_reynolds`

- **In plain words:** Tells you at which flow the bed starts to float, with the fit of Wen and Yu. You only need the Archimedes number.

- **Call:** `out = ricemath.fluidparticles.wen_yu_minimum_fluidization_reynolds(ar)` or `[out, err] = ricemath.fluidparticles.wen_yu_minimum_fluidization_reynolds(ar)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ar` | double or single, scalar or array | none | The Archimedes number | It must be finite and 0 or more |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The Reynolds number at minimum fluidization (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - `ar` is not finite or is negative (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.wen_yu_minimum_fluidization_reynolds(1000));
```

```text
0.6
```

- **Method:** It uses a published curve fit.

### `chitester_minimum_fluidization_reynolds`

- **In plain words:** Tells you at which flow the bed starts to float, with the fit of Chitester and others. You only need the Archimedes number.

- **Call:** `out = ricemath.fluidparticles.chitester_minimum_fluidization_reynolds(ar)` or `[out, err] = ricemath.fluidparticles.chitester_minimum_fluidization_reynolds(ar)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ar` | double or single, scalar or array | none | The Archimedes number | It must be finite and 0 or more |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The Reynolds number at minimum fluidization (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - `ar` is not finite or is negative (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.chitester_minimum_fluidization_reynolds(1000));
```

```text
0.848096385385
```

- **Method:** It uses a published curve fit.

### `grace_minimum_fluidization_reynolds`

- **In plain words:** Tells you at which flow the bed starts to float, with the fit of Grace. You only need the Archimedes number.

- **Call:** `out = ricemath.fluidparticles.grace_minimum_fluidization_reynolds(ar)` or `[out, err] = ricemath.fluidparticles.grace_minimum_fluidization_reynolds(ar)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ar` | double or single, scalar or array | none | The Archimedes number | It must be finite and 0 or more |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The Reynolds number at minimum fluidization (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - `ar` is not finite or is negative (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.grace_minimum_fluidization_reynolds(1000));
```

```text
0.739935576161
```

- **Method:** It uses a published curve fit.

### `drag_coefficient`

- **In plain words:** Gives the drag coefficient with the law that you choose. Use it when the law is a setting of your program.

- **Call:** `out = ricemath.fluidparticles.drag_coefficient(law, sphericity, re)` or `[out, err] = ricemath.fluidparticles.drag_coefficient(law, sphericity, re)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `law` | double, scalar or array | none | The drag law code (see the list of codes above). | An integer from 0 to 11. |
| `sphericity` | double or single, scalar or array | none | Sphericity | finite, more than 0, 1 or less |
| `re` | double or single, scalar or array | none | The particle Reynolds number | It must be more than 0 and in the range of the law |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The drag coefficient `Cd` (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not valid for the law (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - An input is outside the range of the law (`OutOfRange`). Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.drag_coefficient(2, 1, 10));
```

```text
4.15106594049
```

- **Method:** It calls the function of the law that you choose.

### `settling_velocity`

- **In plain words:** Tells you how fast a particle falls at a steady speed, with the drag law that you choose.

- **Call:** `out = ricemath.fluidparticles.settling_velocity(law, sphericity, diameter, rho_particle, rho_fluid, mu, g)` or `[out, err] = ricemath.fluidparticles.settling_velocity(law, sphericity, diameter, rho_particle, rho_fluid, mu, g)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `law` | double, scalar or array | none | The drag law code (see the list of codes above). | An integer from 0 to 11. |
| `sphericity` | double or single, scalar or array | none | Sphericity | finite, more than 0, 1 or less |
| `diameter` | double or single, scalar or array | m | Particle diameter | It must be more than 0 |
| `rho_particle` | double or single, scalar or array | kg/m^3 | Particle density | It must be more than 0 |
| `rho_fluid` | double or single, scalar or array | kg/m^3 | Fluid density | It must be more than 0 |
| `mu` | double or single, scalar or array | Pa s | Fluid viscosity | It must be more than 0 |
| `g` | double or single, scalar or array | m/s^2 | Gravity | It must be more than 0 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The steady speed, in m/s.
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not valid (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - The answer is outside the range of the law (`OutOfRange`). Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.settling_velocity(2, 1, 2e-5, 2650, 1000, 1e-3, 9.81));
```

```text
0.000357896617187
```

- **Method:** It runs the terminal velocity solver with the drag function of the law.

### `almedeij_drag_coefficient`

- **In plain words:** Gives the drag coefficient of a sphere with the fit of Almedeij. Use it to compare drag laws.

- **Call:** `out = ricemath.fluidparticles.almedeij_drag_coefficient(re)` or `[out, err] = ricemath.fluidparticles.almedeij_drag_coefficient(re)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | double or single, scalar or array | none | Particle Reynolds number | finite and more than 0; inside the range of the method |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The drag coefficient `Cd` (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or `re` is 0 or less (`InvalidInput`, named `re`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - `re` is above the range of the method (`OutOfRange`). Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.almedeij_drag_coefficient(10));
```

```text
4.49064576592
```

- **Method:** It evaluates a smooth blend of four fitted terms.

### `babu_minimum_fluidization_reynolds`

- **In plain words:** Gives the Reynolds number at which a bed starts to fluidize, with the fit of Babu.

- **Call:** `out = ricemath.fluidparticles.babu_minimum_fluidization_reynolds(ar)` or `[out, err] = ricemath.fluidparticles.babu_minimum_fluidization_reynolds(ar)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ar` | double or single, scalar or array | none | Archimedes number | finite and 0 or more |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The Reynolds number at minimum fluidization (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - `ar` is not finite or is less than 0 (`InvalidInput`, named `ar`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.babu_minimum_fluidization_reynolds(1000));
```

```text
1.25778187627
```

- **Method:** It solves Re = c2 Ar / (sqrt(c1^2 + c2 Ar) + c1) with the constants of Babu.

### `bed_height_at_voidage`

- **In plain words:** Gives the height of a bed after it expands to a new voidage. The mass of grains stays the same.

- **Call:** `out = ricemath.fluidparticles.bed_height_at_voidage(height0, voidage0, voidage)` or `[out, err] = ricemath.fluidparticles.bed_height_at_voidage(height0, voidage0, voidage)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `height0` | double or single, scalar or array | m | Bed height at the start | finite and more than 0 |
| `voidage0` | double or single, scalar or array | none | Voidage at the start | more than 0, less than 1 |
| `voidage` | double or single, scalar or array | none | Voidage | more than 0, less than 1 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The bed height, in m.
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite or is outside its limits (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.bed_height_at_voidage(0.5, 0.4, 0.45));
```

```text
0.545454545455
```

- **Method:** It computes height0 (1 - voidage0) / (1 - voidage).

### `ceylan_drag_coefficient`

- **In plain words:** Gives the drag coefficient of a sphere with the fit of Ceylan. Use it to compare drag laws.

- **Call:** `out = ricemath.fluidparticles.ceylan_drag_coefficient(re)` or `[out, err] = ricemath.fluidparticles.ceylan_drag_coefficient(re)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | double or single, scalar or array | none | Particle Reynolds number | finite and more than 0; inside the range of the method |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The drag coefficient `Cd` (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or `re` is 0 or less (`InvalidInput`, named `re`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - `re` is below 0.1 or above 1e6 (`OutOfRange`). Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.ceylan_drag_coefficient(10));
```

```text
4.11787606686
```

- **Method:** It evaluates the fit of Ceylan, a sum of power and exponential terms.

### `di_felice_wall_factor`

- **In plain words:** Gives the factor by which a tube wall slows a falling sphere, with the formula of Di Felice. 1 means no effect.

- **Call:** `out = ricemath.fluidparticles.di_felice_wall_factor(re, wall_ratio)` or `[out, err] = ricemath.fluidparticles.di_felice_wall_factor(re, wall_ratio)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | double or single, scalar or array | none | Particle Reynolds number | finite and more than 0; inside the range of the method |
| `wall_ratio` | double or single, scalar or array | none | Particle diameter divided by tube diameter | finite, 0 or more, less than 1 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The wall factor (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - `re` or `wall_ratio` is not finite or is outside its limits (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.di_felice_wall_factor(10, 0.1));
```

```text
0.861575366323
```

- **Method:** It computes ((1 - l) / (1 - 0.33 l))^e, with e a function of Re.

### `dimensionless_diameter`

- **In plain words:** Gives the diameter of a particle as a number with no unit. It compares the particle with the flow that gravity makes.

- **Call:** `out = ricemath.fluidparticles.dimensionless_diameter(diameter, rho_particle, rho_fluid, mu, g)` or `[out, err] = ricemath.fluidparticles.dimensionless_diameter(diameter, rho_particle, rho_fluid, mu, g)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | double or single, scalar or array | m | Particle diameter | finite and more than 0 |
| `rho_particle` | double or single, scalar or array | kg/m^3 | Particle density | finite and more than 0 |
| `rho_fluid` | double or single, scalar or array | kg/m^3 | Fluid density | finite and more than 0 |
| `mu` | double or single, scalar or array | Pa s | Fluid viscosity | finite and more than 0 |
| `g` | double or single, scalar or array | m/s^2 | Gravity | finite and more than 0 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The dimensionless diameter (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or is 0 or less (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.dimensionless_diameter(1e-4, 2650, 1000, 1e-3, 9.81));
```

```text
2.52959494002
```

- **Method:** It computes d (g rho_fluid |density difference| / mu^2)^(1/3).

### `dimensionless_velocity`

- **In plain words:** Gives the speed of a particle as a number with no unit. It compares the speed with the flow that gravity makes.

- **Call:** `out = ricemath.fluidparticles.dimensionless_velocity(velocity, rho_particle, rho_fluid, mu, g)` or `[out, err] = ricemath.fluidparticles.dimensionless_velocity(velocity, rho_particle, rho_fluid, mu, g)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `velocity` | double or single, scalar or array | m/s | Speed | finite |
| `rho_particle` | double or single, scalar or array | kg/m^3 | Particle density | finite and more than 0 |
| `rho_fluid` | double or single, scalar or array | kg/m^3 | Fluid density | finite and more than 0 |
| `mu` | double or single, scalar or array | Pa s | Fluid viscosity | finite and more than 0 |
| `g` | double or single, scalar or array | m/s^2 | Gravity | finite and more than 0 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The dimensionless velocity (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or is 0 or less (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - The two densities are equal, so the result has no value (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.dimensionless_velocity(0.01, 2650, 1000, 1e-3, 9.81));
```

```text
0.395320208852
```

- **Method:** It computes |v| (rho_fluid^2 / (g mu |density difference|))^(1/3).

### `engelund_hansen_drag_coefficient`

- **In plain words:** Gives the drag coefficient of a sphere with the fit of Engelund and Hansen. Use it to compare drag laws.

- **Call:** `out = ricemath.fluidparticles.engelund_hansen_drag_coefficient(re)` or `[out, err] = ricemath.fluidparticles.engelund_hansen_drag_coefficient(re)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | double or single, scalar or array | none | Particle Reynolds number | finite and more than 0; inside the range of the method |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The drag coefficient `Cd` (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or `re` is 0 or less (`InvalidInput`, named `re`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - `re` is above the range of the method (`OutOfRange`). Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.engelund_hansen_drag_coefficient(10));
```

```text
3.9
```

- **Method:** It computes 24/Re + 1.5.

### `ferguson_church_dimensionless_velocity`

- **In plain words:** Gives the settling speed of a particle as a number with no unit, with the law of Ferguson and Church.

- **Call:** `out = ricemath.fluidparticles.ferguson_church_dimensionless_velocity(d_star, c1, c2)` or `[out, err] = ricemath.fluidparticles.ferguson_church_dimensionless_velocity(d_star, c1, c2)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d_star` | double or single, scalar or array | none | Dimensionless diameter | finite and 0 or more |
| `c1` | double or single, scalar or array | none | First coefficient | finite and more than 0 |
| `c2` | double or single, scalar or array | none | Second coefficient | finite and more than 0 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The dimensionless velocity (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or `d_star` is less than 0, or a coefficient is 0 or less (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.ferguson_church_dimensionless_velocity(5, 18, 1));
```

```text
0.903098983114
```

- **Method:** It computes d*^2 / (c1 + sqrt(0.75 c2 d*^3)).

### `fluidized_bed_pressure_drop`

- **In plain words:** Gives the pressure that a fluidized bed loses. The weight of the bed in the fluid sets this pressure.

- **Call:** `out = ricemath.fluidparticles.fluidized_bed_pressure_drop(height, voidage, rho_particle, rho_fluid, g)` or `[out, err] = ricemath.fluidparticles.fluidized_bed_pressure_drop(height, voidage, rho_particle, rho_fluid, g)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `height` | double or single, scalar or array | m | Bed height | finite and more than 0 |
| `voidage` | double or single, scalar or array | none | Voidage | more than 0, less than 1 |
| `rho_particle` | double or single, scalar or array | kg/m^3 | Particle density | finite and more than 0 |
| `rho_fluid` | double or single, scalar or array | kg/m^3 | Fluid density | finite and more than 0 |
| `g` | double or single, scalar or array | m/s^2 | Gravity | finite and more than 0 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The pressure drop, in Pa.
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite or is outside its limits, or `rho_particle` is not above `rho_fluid` (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.fluidized_bed_pressure_drop(0.5, 0.45, 2650, 1000, 9.81));
```

```text
4451.2875
```

- **Method:** It computes height (1 - voidage) (rho_particle - rho_fluid) g.

### `francis_wall_factor`

- **In plain words:** Gives the factor by which a tube wall slows a falling sphere, with the formula of Francis. 1 means no effect.

- **Call:** `out = ricemath.fluidparticles.francis_wall_factor(wall_ratio)` or `[out, err] = ricemath.fluidparticles.francis_wall_factor(wall_ratio)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `wall_ratio` | double or single, scalar or array | none | Particle diameter divided by tube diameter | finite, 0 or more, less than 1 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The wall factor (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - `wall_ratio` is not finite, or is less than 0, or is 1 or more (`InvalidInput`, named `wall_ratio`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.francis_wall_factor(0.1));
```

```text
0.797095028377
```

- **Method:** It computes ((1 - l) / (1 - 0.475 l))^4, with l the wall ratio.

### `graf_drag_coefficient`

- **In plain words:** Gives the drag coefficient of a sphere with the fit of Graf. Use it to compare drag laws.

- **Call:** `out = ricemath.fluidparticles.graf_drag_coefficient(re)` or `[out, err] = ricemath.fluidparticles.graf_drag_coefficient(re)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | double or single, scalar or array | none | Particle Reynolds number | finite and more than 0; inside the range of the method |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The drag coefficient `Cd` (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or `re` is 0 or less (`InvalidInput`, named `re`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - `re` is above the range of the method (`OutOfRange`). Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.graf_drag_coefficient(10));
```

```text
4.40384743547
```

- **Method:** It computes 24/Re + 7.3/(1 + sqrt(Re)) + 0.25.

### `haberman_sayre_wall_factor`

- **In plain words:** Gives the factor by which a tube wall slows a falling sphere, with the formula of Haberman and Sayre. 1 means no effect.

- **Call:** `out = ricemath.fluidparticles.haberman_sayre_wall_factor(wall_ratio)` or `[out, err] = ricemath.fluidparticles.haberman_sayre_wall_factor(wall_ratio)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `wall_ratio` | double or single, scalar or array | none | Particle diameter divided by tube diameter | finite, 0 or more, less than 1 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The wall factor (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - `wall_ratio` is not finite, or is less than 0, or is 1 or more (`InvalidInput`, named `wall_ratio`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.haberman_sayre_wall_factor(0.1));
```

```text
0.791576162689
```

- **Method:** It evaluates a polynomial in l divided by 1 - 0.75857 l^5, with l the wall ratio.

### `hadamard_rybczynski_drag_coefficient`

- **In plain words:** Gives the drag coefficient of a fluid sphere in slow flow, such as a bubble or a drop.

- **Call:** `out = ricemath.fluidparticles.hadamard_rybczynski_drag_coefficient(re, viscosity_ratio)` or `[out, err] = ricemath.fluidparticles.hadamard_rybczynski_drag_coefficient(re, viscosity_ratio)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | double or single, scalar or array | none | Particle Reynolds number | finite and more than 0; inside the range of the method |
| `viscosity_ratio` | double or single, scalar or array | none | Particle viscosity divided by fluid viscosity | finite and 0 or more |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The drag coefficient `Cd` (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or `viscosity_ratio` or `re` is outside its limits (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - `re` is above 1 (`OutOfRange`). Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.hadamard_rybczynski_drag_coefficient(0.5, 0.5));
```

```text
37.3333333333
```

- **Method:** It multiplies the Stokes value 24/Re by the Hadamard-Rybczynski factor.

### `hadamard_rybczynski_factor`

- **In plain words:** Gives the factor by which a fluid sphere, such as a bubble or a drop, drags less than a solid sphere.

- **Call:** `out = ricemath.fluidparticles.hadamard_rybczynski_factor(viscosity_ratio)` or `[out, err] = ricemath.fluidparticles.hadamard_rybczynski_factor(viscosity_ratio)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `viscosity_ratio` | double or single, scalar or array | none | Particle viscosity divided by fluid viscosity | finite and 0 or more |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The factor (no unit). It is 1 for a solid sphere.
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - `viscosity_ratio` is not finite or is less than 0 (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.hadamard_rybczynski_factor(0.5));
```

```text
0.777777777778
```

- **Method:** It computes (2 + 3 k) / (3 (1 + k)), with k the viscosity ratio.

### `hadamard_rybczynski_terminal_velocity`

- **In plain words:** Gives the steady speed of a fluid sphere, such as a bubble or a drop, in slow flow.

- **Call:** `out = ricemath.fluidparticles.hadamard_rybczynski_terminal_velocity(diameter, rho_particle, rho_fluid, mu, mu_particle, g)` or `[out, err] = ricemath.fluidparticles.hadamard_rybczynski_terminal_velocity(diameter, rho_particle, rho_fluid, mu, mu_particle, g)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | double or single, scalar or array | m | Particle diameter | finite and more than 0 |
| `rho_particle` | double or single, scalar or array | kg/m^3 | Particle density | finite and more than 0 |
| `rho_fluid` | double or single, scalar or array | kg/m^3 | Fluid density | finite and more than 0 |
| `mu` | double or single, scalar or array | Pa s | Fluid viscosity | finite and more than 0 |
| `mu_particle` | double or single, scalar or array | Pa s | Viscosity of the fluid inside the particle | finite and 0 or more |
| `g` | double or single, scalar or array | m/s^2 | Gravity | finite and more than 0 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The steady speed, in m/s.
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite or is outside its limits (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - The Reynolds number of the answer is above 1 (`OutOfRange`). Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.hadamard_rybczynski_terminal_velocity(2e-5, 2650, 1000, 1e-3, 1e-5, 9.81));
```

```text
0.000536892118227
```

- **Method:** It computes g d^2 |density difference| / (18 mu f), with f the Hadamard-Rybczynski factor.

### `holzer_sommerfeld_drag_coefficient`

- **In plain words:** Gives the drag coefficient of a particle that is not round, with the fit of Holzer and Sommerfeld.

- **Call:** `out = ricemath.fluidparticles.holzer_sommerfeld_drag_coefficient(re, sphericity, crosswise_sphericity)` or `[out, err] = ricemath.fluidparticles.holzer_sommerfeld_drag_coefficient(re, sphericity, crosswise_sphericity)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | double or single, scalar or array | none | Particle Reynolds number | finite and more than 0; inside the range of the method |
| `sphericity` | double or single, scalar or array | none | Sphericity | finite, more than 0, 1 or less |
| `crosswise_sphericity` | double or single, scalar or array | none | Crosswise sphericity | finite, more than 0, 1 or less |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The drag coefficient `Cd` (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or a sphericity is outside its limits (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - `re` is above 3e5 (`OutOfRange`). Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.holzer_sommerfeld_drag_coefficient(10, 0.8, 0.7));
```

```text
4.93549253757
```

- **Method:** It sums four terms of the Holzer-Sommerfeld fit, with the two sphericities.

### `mikhailov_freire_drag_coefficient`

- **In plain words:** Gives the drag coefficient of a sphere with the fit of Mikhailov and Freire. Use it to compare drag laws.

- **Call:** `out = ricemath.fluidparticles.mikhailov_freire_drag_coefficient(re)` or `[out, err] = ricemath.fluidparticles.mikhailov_freire_drag_coefficient(re)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | double or single, scalar or array | none | Particle Reynolds number | finite and more than 0; inside the range of the method |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The drag coefficient `Cd` (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or `re` is 0 or less (`InvalidInput`, named `re`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - `re` is above the range of the method (`OutOfRange`). Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.mikhailov_freire_drag_coefficient(10));
```

```text
4.49660793646
```

- **Method:** It evaluates a ratio of two polynomials in Re, divided by Re.

### `munroe_wall_factor`

- **In plain words:** Gives the factor by which a tube wall slows a falling sphere, with the formula of Munroe. 1 means no effect.

- **Call:** `out = ricemath.fluidparticles.munroe_wall_factor(wall_ratio)` or `[out, err] = ricemath.fluidparticles.munroe_wall_factor(wall_ratio)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `wall_ratio` | double or single, scalar or array | none | Particle diameter divided by tube diameter | finite, 0 or more, less than 1 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The wall factor (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - `wall_ratio` is not finite, or is less than 0, or is 1 or more (`InvalidInput`, named `wall_ratio`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.munroe_wall_factor(0.1));
```

```text
0.968377223398
```

- **Method:** It computes 1 - l^1.5, with l the wall ratio.

### `richardson_minimum_fluidization_reynolds`

- **In plain words:** Gives the Reynolds number at which a bed starts to fluidize, with the fit of Richardson.

- **Call:** `out = ricemath.fluidparticles.richardson_minimum_fluidization_reynolds(ar)` or `[out, err] = ricemath.fluidparticles.richardson_minimum_fluidization_reynolds(ar)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ar` | double or single, scalar or array | none | Archimedes number | finite and 0 or more |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The Reynolds number at minimum fluidization (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - `ar` is not finite or is less than 0 (`InvalidInput`, named `ar`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.richardson_minimum_fluidization_reynolds(1000));
```

```text
0.700568175704
```

- **Method:** It solves Re = c2 Ar / (sqrt(c1^2 + c2 Ar) + c1) with the constants of Richardson.

### `saxena_vogel_minimum_fluidization_reynolds`

- **In plain words:** Gives the Reynolds number at which a bed starts to fluidize, with the fit of Saxena and Vogel.

- **Call:** `out = ricemath.fluidparticles.saxena_vogel_minimum_fluidization_reynolds(ar)` or `[out, err] = ricemath.fluidparticles.saxena_vogel_minimum_fluidization_reynolds(ar)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ar` | double or single, scalar or array | none | Archimedes number | finite and 0 or more |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The Reynolds number at minimum fluidization (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - `ar` is not finite or is less than 0 (`InvalidInput`, named `ar`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.saxena_vogel_minimum_fluidization_reynolds(1000));
```

```text
1.10519281718
```

- **Method:** It solves Re = c2 Ar / (sqrt(c1^2 + c2 Ar) + c1) with the constants of Saxena and Vogel.

### `stokes_number`

- **In plain words:** Tells you how well a particle follows the fluid around an obstacle. A small number means that it follows well.

- **Call:** `out = ricemath.fluidparticles.stokes_number(velocity, diameter, rho_particle, mu, length)` or `[out, err] = ricemath.fluidparticles.stokes_number(velocity, diameter, rho_particle, mu, length)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `velocity` | double or single, scalar or array | m/s | Speed | finite |
| `diameter` | double or single, scalar or array | m | Particle diameter | finite and more than 0 |
| `rho_particle` | double or single, scalar or array | kg/m^3 | Particle density | finite and more than 0 |
| `mu` | double or single, scalar or array | Pa s | Fluid viscosity | finite and more than 0 |
| `length` | double or single, scalar or array | m | Length of the obstacle | finite and more than 0 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The Stokes number (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or is 0 or less (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.stokes_number(0.01, 1e-4, 2650, 1e-3, 0.01));
```

```text
0.00147222222222
```

- **Method:** It computes rho_particle d^2 |v| / (18 mu length).

### `thonglimp_minimum_fluidization_reynolds`

- **In plain words:** Gives the Reynolds number at which a bed starts to fluidize, with the fit of Thonglimp.

- **Call:** `out = ricemath.fluidparticles.thonglimp_minimum_fluidization_reynolds(ar)` or `[out, err] = ricemath.fluidparticles.thonglimp_minimum_fluidization_reynolds(ar)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ar` | double or single, scalar or array | none | Archimedes number | finite and 0 or more |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The Reynolds number at minimum fluidization (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - `ar` is not finite or is less than 0 (`InvalidInput`, named `ar`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.thonglimp_minimum_fluidization_reynolds(1000));
```

```text
0.665461409997
```

- **Method:** It solves Re = c2 Ar / (sqrt(c1^2 + c2 Ar) + c1) with the constants of Thonglimp.

### `tran_cong_drag_coefficient`

- **In plain words:** Gives the drag coefficient of a particle that is not round, with the fit of Tran-Cong.

- **Call:** `out = ricemath.fluidparticles.tran_cong_drag_coefficient(re, diameter_ratio, circularity)` or `[out, err] = ricemath.fluidparticles.tran_cong_drag_coefficient(re, diameter_ratio, circularity)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | double or single, scalar or array | none | Particle Reynolds number | finite and more than 0; inside the range of the method |
| `diameter_ratio` | double or single, scalar or array | none | Area diameter divided by nominal diameter | finite and more than 0 |
| `circularity` | double or single, scalar or array | none | Circularity | finite, more than 0, 1 or less |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The drag coefficient `Cd` (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or `diameter_ratio` or `circularity` is outside its limits (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - `re` is above 1500 (`OutOfRange`). Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.tran_cong_drag_coefficient(10, 1, 0.9));
```

```text
4.2459360874
```

- **Method:** It evaluates the Tran-Cong fit with the area diameter and the circularity.

### `wen_yu_voidage_inertial`

- **In plain words:** Gives the voidage of a bed at minimum fluidization when inertia rules the flow, with the Wen-Yu fit.

- **Call:** `out = ricemath.fluidparticles.wen_yu_voidage_inertial(sphericity)` or `[out, err] = ricemath.fluidparticles.wen_yu_voidage_inertial(sphericity)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sphericity` | double or single, scalar or array | none | Sphericity | finite, more than 0, 1 or less |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The voidage (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - `sphericity` is not finite, or is outside its limits (`InvalidInput`, named `sphericity`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.wen_yu_voidage_inertial(0.8));
```

```text
0.446892166032
```

- **Method:** It computes (1.75 * 0.0408 / sphericity)^(1/3).

### `wen_yu_voidage_viscous`

- **In plain words:** Gives the voidage of a bed at minimum fluidization when viscosity rules the flow, with the Wen-Yu fit.

- **Call:** `out = ricemath.fluidparticles.wen_yu_voidage_viscous(sphericity)` or `[out, err] = ricemath.fluidparticles.wen_yu_voidage_viscous(sphericity)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sphericity` | double or single, scalar or array | none | Sphericity | finite, more than 0, 1 or less |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The voidage (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - `sphericity` is not finite, or is outside its limits (`InvalidInput`, named `sphericity`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.wen_yu_voidage_viscous(0.8));
```

```text
0.431949386583
```

- **Method:** It solves 150 (1 - e) 0.0408 = 2 * 33.7 * sphericity^2 * e^3 for the voidage e.

### `version`

- **In plain words:** Tells you which version of the library you use.

- **Call:** `out = ricemath.fluidparticles.version()`
- **Inputs:** none.
- **Result:** a char row vector, such as `0.1.1`.
- **Errors:** none. It accepts one output and has no error form.
- **Example:**

```matlab
disp(ricemath.fluidparticles.version())
```

```text
0.1.1
```

- **Method:** It returns the version text of the C library.

## Errors

A call has two forms.

- `out = ricemath.fluidparticles.<function>(...)` returns the value. On an error, it throws an error. The `identifier` is `ricemath:fluidparticles:<kind>`, and the `message` is the text of the Rust error. Catch it with `try` and `catch err`.
- `[out, err] = ricemath.fluidparticles.<function>(...)` returns `err = []` on success. On an error of the library, it returns `out = []` and the struct `err`.

Fields of `err`:

| Field | Meaning |
|---|---|
| `status`, `code` | The C status code. Both are equal. |
| `kind_name` | The name of the kind of error. |
| `set` | A mask. It tells which optional numeric fields are present. |
| `field` | The name of the input, or empty. |
| `reason` | The reason, from the core. |
| `message` | The complete text of the Rust error. |
| `expected`, `found`, `index` | `uint64` fields. They are present only when their mask bits are set. |
| `expected_value`, `found_value` | `double` fields. They are present only when their mask bits are set. |

The identifiers of errors from the library end with `invalid_input`, `out_of_range`, `no_value`, `no_convergence`, `null_pointer`, `panic` or `unknown_error`. The current errors of the core have no numeric fields.

Misuse of the binding throws an error in both forms:

- `invalid_argument`: an input of the wrong type, or the wrong number of arguments.
- `size_mismatch`: arrays with shapes that do not fit.
- `unknown_function`: a gateway name that does not exist.
- `callback_error`: your drag function returned a value of the wrong type.

All use the prefix `ricemath:fluidparticles:`. `version()` accepts one output and has no error form.

Difference between MATLAB and Octave: the calls and the error identifiers are the same. The package install (`pkg`) exists in Octave only. In MATLAB, you use `addpath`.

### `power_law_particle_reynolds_number`

- **In plain words:** Gives the Reynolds number of a particle that moves in a power-law fluid.

- **Call:** `out = ricemath.fluidparticles.power_law_particle_reynolds_number(velocity, diameter, rho_fluid, consistency, flow_index)` or `[out, err] = ricemath.fluidparticles.power_law_particle_reynolds_number(velocity, diameter, rho_fluid, consistency, flow_index)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `velocity` | double or single, scalar or array | m/s | The speed of the particle | It must be finite and at least 0 |
| `diameter` | double or single, scalar or array | m | The particle diameter | It must be finite and more than 0 |
| `rho_fluid` | double or single, scalar or array | kg/m^3 | The density of the fluid | It must be finite and more than 0 |
| `consistency` | double or single, scalar or array | Pa s^n | The consistency of the power-law fluid | It must be finite and more than 0 |
| `flow_index` | double or single, scalar or array | none | The flow index n | It must be finite and more than 0 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The particle Reynolds number (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or is outside its domain (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.power_law_particle_reynolds_number(2, 1, 3, 6, 1));
```

```text
1
```

- **Method:** It uses a commonly quoted published formula. A person must check it against the paper before release.

### `power_law_drag_coefficient_amu`

- **In plain words:** Gives the creeping drag on a sphere in a power-law fluid, with the factor of Acharya and others.

- **Call:** `out = ricemath.fluidparticles.power_law_drag_coefficient_amu(re, flow_index)` or `[out, err] = ricemath.fluidparticles.power_law_drag_coefficient_amu(re, flow_index)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | double or single, scalar or array | none | The power-law particle Reynolds number | It must be finite and in 0 to 1, more than 0 |
| `flow_index` | double or single, scalar or array | none | The flow index n of the power-law fluid | It must be finite and in 0.1 to 1 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The drag coefficient `Cd` (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or is outside its domain (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - An input is outside the range of the method (`OutOfRange`). Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.power_law_drag_coefficient_amu(0.5, 0.8));
```

```text
55.8359495968
```

- **Method:** It uses a commonly quoted published formula. A person must check it against the paper before release.

### `power_law_drag_coefficient_kmy`

- **In plain words:** Gives the creeping drag on a sphere in a power-law fluid, with the factor of Kawase and Moo-Young.

- **Call:** `out = ricemath.fluidparticles.power_law_drag_coefficient_kmy(re, flow_index)` or `[out, err] = ricemath.fluidparticles.power_law_drag_coefficient_kmy(re, flow_index)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | double or single, scalar or array | none | The power-law particle Reynolds number | It must be finite and in 0 to 1, more than 0 |
| `flow_index` | double or single, scalar or array | none | The flow index n of the power-law fluid | It must be finite and in 0.1 to 1 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The drag coefficient `Cd` (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or is outside its domain (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - An input is outside the range of the method (`OutOfRange`). Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.power_law_drag_coefficient_kmy(0.5, 0.8));
```

```text
65.9156109707
```

- **Method:** It uses a commonly quoted published formula. A person must check it against the paper before release.

### `power_law_terminal_velocity_amu`

- **In plain words:** Gives the settling speed of a sphere in a power-law fluid, with the factor of Acharya and others.

- **Call:** `out = ricemath.fluidparticles.power_law_terminal_velocity_amu(diameter, rho_particle, rho_fluid, consistency, flow_index, g)` or `[out, err] = ricemath.fluidparticles.power_law_terminal_velocity_amu(diameter, rho_particle, rho_fluid, consistency, flow_index, g)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | double or single, scalar or array | m | The particle diameter | It must be finite and more than 0 |
| `rho_particle` | double or single, scalar or array | kg/m^3 | The density of the particle | It must be finite and more than 0 |
| `rho_fluid` | double or single, scalar or array | kg/m^3 | The density of the fluid | It must be finite and more than 0 |
| `consistency` | double or single, scalar or array | Pa s^n | The consistency of the power-law fluid | It must be finite and more than 0 |
| `flow_index` | double or single, scalar or array | none | The flow index n of the power-law fluid | It must be finite and in 0.1 to 1 |
| `g` | double or single, scalar or array | m/s^2 | The gravity | It must be finite and more than 0 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The terminal velocity (m/s).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or is outside its domain (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - An input is outside the range of the method (`OutOfRange`). Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.power_law_terminal_velocity_amu(1e-3, 2500, 1000, 1, 0.8, 9.81));
```

```text
0.000643456015306
```

- **Method:** It uses a commonly quoted published formula. A person must check it against the paper before release.

### `power_law_terminal_velocity_kmy`

- **In plain words:** Gives the settling speed of a sphere in a power-law fluid, with the factor of Kawase and Moo-Young.

- **Call:** `out = ricemath.fluidparticles.power_law_terminal_velocity_kmy(diameter, rho_particle, rho_fluid, consistency, flow_index, g)` or `[out, err] = ricemath.fluidparticles.power_law_terminal_velocity_kmy(diameter, rho_particle, rho_fluid, consistency, flow_index, g)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | double or single, scalar or array | m | The particle diameter | It must be finite and more than 0 |
| `rho_particle` | double or single, scalar or array | kg/m^3 | The density of the particle | It must be finite and more than 0 |
| `rho_fluid` | double or single, scalar or array | kg/m^3 | The density of the fluid | It must be finite and more than 0 |
| `consistency` | double or single, scalar or array | Pa s^n | The consistency of the power-law fluid | It must be finite and more than 0 |
| `flow_index` | double or single, scalar or array | none | The flow index n of the power-law fluid | It must be finite and in 0.1 to 1 |
| `g` | double or single, scalar or array | m/s^2 | The gravity | It must be finite and more than 0 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The terminal velocity (m/s).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or is outside its domain (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - An input is outside the range of the method (`OutOfRange`). Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.power_law_terminal_velocity_kmy(1e-3, 2500, 1000, 1, 0.8, 9.81));
```

```text
0.000522908734263
```

- **Method:** It uses a commonly quoted published formula. A person must check it against the paper before release.

### `gravity_yield_number`

- **In plain words:** Gives the ratio of the yield stress to the weight of a particle in a fluid.

- **Call:** `out = ricemath.fluidparticles.gravity_yield_number(yield_stress, diameter, rho_particle, rho_fluid, g)` or `[out, err] = ricemath.fluidparticles.gravity_yield_number(yield_stress, diameter, rho_particle, rho_fluid, g)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `yield_stress` | double or single, scalar or array | Pa | The yield stress of the fluid | It must be finite and more than 0 |
| `diameter` | double or single, scalar or array | m | The particle diameter | It must be finite and more than 0 |
| `rho_particle` | double or single, scalar or array | kg/m^3 | The density of the particle | It must be finite and more than 0 |
| `rho_fluid` | double or single, scalar or array | kg/m^3 | The density of the fluid | It must be finite and more than 0 |
| `g` | double or single, scalar or array | m/s^2 | The gravity | It must be finite and more than 0 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The gravity yield number (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or is outside its domain (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.gravity_yield_number(5, 1e-3, 2500, 1000, 9.81));
```

```text
0.339789330615
```

- **Method:** It uses a commonly quoted published formula. A person must check it against the paper before release.

### `eotvos_number`

- **In plain words:** Gives the Eotvos number of a bubble or drop.

- **Call:** `out = ricemath.fluidparticles.eotvos_number(diameter, rho_particle, rho_fluid, surface_tension, g)` or `[out, err] = ricemath.fluidparticles.eotvos_number(diameter, rho_particle, rho_fluid, surface_tension, g)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | double or single, scalar or array | m | The particle diameter | It must be finite and more than 0 |
| `rho_particle` | double or single, scalar or array | kg/m^3 | The density of the particle | It must be finite and more than 0 |
| `rho_fluid` | double or single, scalar or array | kg/m^3 | The density of the fluid | It must be finite and more than 0 |
| `surface_tension` | double or single, scalar or array | N/m | The surface tension | It must be finite and more than 0 |
| `g` | double or single, scalar or array | m/s^2 | The gravity | It must be finite and more than 0 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The Eotvos number (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or is outside its domain (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.eotvos_number(3e-3, 1000, 1.2, 0.072, 9.81));
```

```text
1.2247785
```

- **Method:** It uses a commonly quoted published formula. A person must check it against the paper before release.

### `morton_number`

- **In plain words:** Gives the Morton number of a bubble or drop in a fluid.

- **Call:** `out = ricemath.fluidparticles.morton_number(rho_particle, rho_fluid, mu, surface_tension, g)` or `[out, err] = ricemath.fluidparticles.morton_number(rho_particle, rho_fluid, mu, surface_tension, g)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho_particle` | double or single, scalar or array | kg/m^3 | The density of the particle | It must be finite and more than 0 |
| `rho_fluid` | double or single, scalar or array | kg/m^3 | The density of the fluid | It must be finite and more than 0 |
| `mu` | double or single, scalar or array | Pa s | The dynamic viscosity of the fluid | It must be finite and more than 0 |
| `surface_tension` | double or single, scalar or array | N/m | The surface tension | It must be finite and more than 0 |
| `g` | double or single, scalar or array | m/s^2 | The gravity | It must be finite and more than 0 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The Morton number (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or is outside its domain (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.morton_number(1000, 1.2, 1e-3, 0.072, 9.81));
```

```text
1.82300374014e-05
```

- **Method:** It uses a commonly quoted published formula. A person must check it against the paper before release.

### `mendelson_bubble_velocity`

- **In plain words:** Gives the rise speed of a large bubble with the formula of Mendelson.

- **Call:** `out = ricemath.fluidparticles.mendelson_bubble_velocity(diameter, rho_fluid, surface_tension, g)` or `[out, err] = ricemath.fluidparticles.mendelson_bubble_velocity(diameter, rho_fluid, surface_tension, g)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | double or single, scalar or array | m | The particle diameter | It must be finite and more than 0 |
| `rho_fluid` | double or single, scalar or array | kg/m^3 | The density of the fluid | It must be finite and more than 0 |
| `surface_tension` | double or single, scalar or array | N/m | The surface tension | It must be finite and more than 0 |
| `g` | double or single, scalar or array | m/s^2 | The gravity | It must be finite and more than 0 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The rise velocity (m/s).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or is outside its domain (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.mendelson_bubble_velocity(0.01, 1000, 0.072, 9.81));
```

```text
0.251892834356
```

- **Method:** It uses a commonly quoted published formula. A person must check it against the paper before release.

### `davies_taylor_bubble_velocity`

- **In plain words:** Gives the rise speed of a spherical-cap bubble with the formula of Davies and Taylor.

- **Call:** `out = ricemath.fluidparticles.davies_taylor_bubble_velocity(curvature_radius, g)` or `[out, err] = ricemath.fluidparticles.davies_taylor_bubble_velocity(curvature_radius, g)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature_radius` | double or single, scalar or array | m | The radius of curvature of the cap | It must be finite and more than 0 |
| `g` | double or single, scalar or array | m/s^2 | The gravity | It must be finite and more than 0 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The rise velocity (m/s).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or is outside its domain (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.davies_taylor_bubble_velocity(0.01, 9.81));
```

```text
0.208806130178
```

- **Method:** It uses a commonly quoted published formula. A person must check it against the paper before release.

### `bubble_drag_coefficient_tomiyama_clean`

- **In plain words:** Gives the drag on a bubble in a clean fluid, with the formula of Tomiyama.

- **Call:** `out = ricemath.fluidparticles.bubble_drag_coefficient_tomiyama_clean(re, eotvos)` or `[out, err] = ricemath.fluidparticles.bubble_drag_coefficient_tomiyama_clean(re, eotvos)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | double or single, scalar or array | none | The bubble Reynolds number | It must be finite and more than 0 |
| `eotvos` | double or single, scalar or array | none | The Eotvos number | It must be finite and more than 0 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The drag coefficient `Cd` (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or is outside its domain (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.bubble_drag_coefficient_tomiyama_clean(100, 1));
```

```text
0.533333333333
```

- **Method:** It uses a commonly quoted published formula. A person must check it against the paper before release.

### `bubble_drag_coefficient_tomiyama_contaminated`

- **In plain words:** Gives the drag on a bubble in a fluid with some dirt, with the formula of Tomiyama.

- **Call:** `out = ricemath.fluidparticles.bubble_drag_coefficient_tomiyama_contaminated(re, eotvos)` or `[out, err] = ricemath.fluidparticles.bubble_drag_coefficient_tomiyama_contaminated(re, eotvos)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | double or single, scalar or array | none | The bubble Reynolds number | It must be finite and more than 0 |
| `eotvos` | double or single, scalar or array | none | The Eotvos number | It must be finite and more than 0 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The drag coefficient `Cd` (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or is outside its domain (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.bubble_drag_coefficient_tomiyama_contaminated(100, 1));
```

```text
1.09173109109
```

- **Method:** It uses a commonly quoted published formula. A person must check it against the paper before release.

### `distorted_drag_coefficient_ishii_zuber`

- **In plain words:** Gives the drag on a distorted bubble, with the formula of Ishii and Zuber.

- **Call:** `out = ricemath.fluidparticles.distorted_drag_coefficient_ishii_zuber(eotvos)` or `[out, err] = ricemath.fluidparticles.distorted_drag_coefficient_ishii_zuber(eotvos)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `eotvos` | double or single, scalar or array | none | The Eotvos number | It must be finite and more than 0 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The drag coefficient `Cd` (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or is outside its domain (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.distorted_drag_coefficient_ishii_zuber(2));
```

```text
0.942809041582
```

- **Method:** It uses a commonly quoted published formula. A person must check it against the paper before release.

### `grace_terminal_velocity`

- **In plain words:** Gives the rise or fall speed of a bubble or drop, with the method of Grace.

- **Call:** `out = ricemath.fluidparticles.grace_terminal_velocity(diameter, rho_particle, rho_fluid, mu, surface_tension, g)` or `[out, err] = ricemath.fluidparticles.grace_terminal_velocity(diameter, rho_particle, rho_fluid, mu, surface_tension, g)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | double or single, scalar or array | m | The particle diameter | It must be finite and more than 0 |
| `rho_particle` | double or single, scalar or array | kg/m^3 | The density of the particle | It must be finite and more than 0 |
| `rho_fluid` | double or single, scalar or array | kg/m^3 | The density of the fluid | It must be finite and more than 0 |
| `mu` | double or single, scalar or array | Pa s | The dynamic viscosity of the fluid | It must be finite and more than 0 |
| `surface_tension` | double or single, scalar or array | N/m | The surface tension | It must be finite and more than 0 |
| `g` | double or single, scalar or array | m/s^2 | The gravity | It must be finite and more than 0 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The terminal velocity (m/s).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or is outside its domain (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - An input is outside the range of the method (`OutOfRange`). Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.grace_terminal_velocity(3e-3, 1.2, 1000, 1e-3, 0.072, 9.81));
```

```text
0.252139968987
```

- **Method:** It uses a commonly quoted published formula. A person must check it against the paper before release.

### `random_bed_voidage_jeschar`

- **In plain words:** Gives the voidage of a random bed of equal spheres in a tube, with the formula of Jeschar.

- **Call:** `out = ricemath.fluidparticles.random_bed_voidage_jeschar(diameter_ratio)` or `[out, err] = ricemath.fluidparticles.random_bed_voidage_jeschar(diameter_ratio)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter_ratio` | double or single, scalar or array | none | The particle diameter divided by the tube diameter | It must be finite and in 0 to 0.5, more than 0 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The voidage (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or is outside its domain (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - An input is outside the range of the method (`OutOfRange`). Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.random_bed_voidage_jeschar(0.2));
```

```text
0.443
```

- **Method:** It uses a commonly quoted published formula. A person must check it against the paper before release.

### `random_bed_voidage_dixon`

- **In plain words:** Gives the voidage of a random bed of equal spheres in a tube, with the formula of Dixon.

- **Call:** `out = ricemath.fluidparticles.random_bed_voidage_dixon(diameter_ratio)` or `[out, err] = ricemath.fluidparticles.random_bed_voidage_dixon(diameter_ratio)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter_ratio` | double or single, scalar or array | none | The particle diameter divided by the tube diameter | It must be finite and in 0 to 0.5, more than 0 |

- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. The voidage (no unit).
- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).
  - An input is not finite, or is outside its domain (`InvalidInput`). Identifier: `ricemath:fluidparticles:invalid_input`. To fix it: Give a finite value that is inside the limits of the input.
  - An input is outside the range of the method (`OutOfRange`). Identifier: `ricemath:fluidparticles:out_of_range`. To fix it: Use an input inside the range of the method.
  - The result is too large for the number type (`NoValue`). Identifier: `ricemath:fluidparticles:no_value`. To fix it: Use smaller values, so that the result fits the number type.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.fluidparticles.random_bed_voidage_dixon(0.2));
```

```text
0.42648
```

- **Method:** It uses a commonly quoted published formula. A person must check it against the paper before release.

## Number types

- Inputs are `double` or `single`. Integer and logical inputs are accepted and count as `double`.
- If any input is `single`, the call uses single precision (`f32`) for all floating inputs, and the result is `single`. Otherwise, it uses `double` (`f64`).
- Complex, sparse and non-numeric inputs are rejected with `ricemath:fluidparticles:invalid_argument`.
- Each element calls the Rust core. The gateway keeps the bits of `double`. It widens `single` exactly, and it restores `single` for the result.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/validation-report.json) covers 36 functions, each in `f64` and in `f32`. It checks 4322 reference cases. 1196 of them are error cases. The largest error is 39.34, in units of `eps * scale` (`khan_richardson_drag_coefficient`, `f64`). Some coefficients come from the commonly quoted forms of the formulas. They are not yet checked against their papers.

The MATLAB and Octave tests replay the reference cases through the binding. They check both number types against the native Rust results, including error codes, fields and reasons.

## Release notes

Newest first. This list holds what a MATLAB or Octave user can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-particles/blob/main/CHANGELOG.md).

### 0.1.1 (2026-12-13)

- The package `ricemath.fluidparticles` builds the archive `ricemath-fluidparticles-0.1.1.tar.gz`. You build it from a checkout. It is not in a package registry.
- The C library has a static and a shared build. Each function exists in `f64` and in `f32`. The package uses them through one MEX gateway.

### 0.1.0 (2026-12-08)

- First release of the Rust crate `ricemath-fluid-particles` on crates.io. The MATLAB and Octave package builds on it.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-fluid-particles/issues).

The batch functions and `batch_kernel` are in the Rust library only.
Not in this language: stokes_drag_coefficient_batch, oseen_drag_coefficient_batch, rouse_drag_coefficient_batch, batch_kernel

## Technical notes

### Build and package

#### Build with Octave

Requires Octave >= 8.0.0, `mkoctfile`, a C compiler, Rust/Cargo and Python 3. From the repository root, use the gate's Linux commands:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-fluid-particles-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_fluid_particles_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_fluidparticles_mex.mex
```

Then in Octave at the repository root:

```octave
root = pwd();
addpath(fullfile(root, 'matlab/src'), fullfile(root, 'matlab/generated'), ...
        fullfile(root, 'target/matlab'));
addpath(fullfile(root, 'matlab/pkg'));
archive = build_pkg(tempname(), fullfile(root, 'target/matlab/ricemath_fluidparticles_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-fluidparticles');
ricemath.fluidparticles.stokes_drag_coefficient(0.5)
```

`build_pkg(out_dir, mex_file)` stages outside the checkout and returns `ricemath-fluidparticles-0.1.1.tar.gz`. It rejects paths and symlinks into the checkout, removes staging, and retains the archive. The package contains helper sources, wrappers, the MEX file, DESCRIPTION, INDEX from `tools/matlab/gen_mex.py --list`, LICENSE-MIT, LICENSE-APACHE and MIT COPYING. Build for the installing host's Octave MEX ABI, OS and architecture; installation does not compile code.
For installed use, start a fresh Octave session and run `pkg load ricemath-fluidparticles`. Unload and uninstall with `pkg('unload', 'ricemath-fluidparticles')` and `pkg('uninstall', '-local', 'ricemath-fluidparticles')`.

#### Build with MATLAB

Build the static library and create `target/matlab` as above. In MATLAB at the repository root, use this Linux command; other platforms need native linker flags:

```octave
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_fluid_particles_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_fluidparticles_mex');
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
```

MATLAB uses `addpath`; packaging is Octave-only. No MATLAB licence is available to the gate: native MATLAB build and `checkcode` remain untested owner steps (D54).

### How the binding works

The binding calls the Rust core through the C library and one MEX gateway. Each C export is named `rm_fluidparticles_<function>`, with `_f32` for single precision. The C status helpers `rm_fluidparticles_error_kind` and `rm_fluidparticles_error_kind_name` have no public MATLAB wrapper; use the `status` and `kind_name` fields of `err`. The list of numerical functions comes from `python3 -I tools/matlab/gen_mex.py --list`. Domains and ranges are in [the C API](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/c-api.md).

The `ctx` pointer of the C callbacks is managed by the gateway and is not a MATLAB argument. Failed array calls return no partial result. Calls hold no shared error state. The status code holds the kind in its low byte and, when known, the C argument position in its high bits; see the [C error details](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/c-api.md#status-and-caller-owned-details).

### Bits

Each element calls the Rust core through C and `libm`, with no replacement formulas. The gateway preserves f64 bits and widens f32 exactly before restoring `single`. Generated-fixture replay checks both precisions against native Rust results, including callback solves, error codes, fields and reasons.

### Lint and tests

Run `nice -n 10 tools/gate.sh`; the last line must be `GATE GREEN`. MATLAB steps check generated files; run miss_hit `mh_style`, `mh_lint` and `mh_metric --ci`; lint the C gateway; build with `mkoctfile --mex`; and run every `matlab/tests/test_*.m` through `matlab/tests/run_tests.m`. Replay uses native results supplied via `RICEMATH_FLUID_PARTICLES_RESULTS`; never type fixtures by hand.
`test_docs.m` compares the script and output below, names mismatching output lines, and checks every generated API name. `test_pkg.m` installs, loads, calls and uninstalls with temporary prefix, list and configuration folders in a child Octave; `onCleanup` removes temporary folders.
Generated wrappers come from `tools/matlab/gen_mex.py`; never edit them by hand. Justified exceptions use `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`. MATLAB `checkcode` is an owner step (D54).

The tests run each example of this page: `matlab/tests/test_docs.m` runs the code block and compares its output with the text block after it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
