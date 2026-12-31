# Fluid and particle calculations for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-particles/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-particles/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-particles/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-particles/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-particles/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-particles/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-particles/blob/main/cobol/README.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-particles/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-particles/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-particles/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-particles/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-particles/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-particles/blob/main/vb/README.md)

This package computes how particles move in a gas or a liquid: drag, settling speed, hindered
settling, packed beds and fluidized beds. All inputs and results use SI units. The package calls
the ricemath C library.

## Install

You need R 4.0 or newer, a C compiler and Rust. Get the source, build the C library, then
install the package.

```sh
git clone https://github.com/ricemath/ricemath-fluid-particles
cd ricemath-fluid-particles
cargo build --release -p ricemath-fluid-particles-capi
export RICEMATH_FLUIDPARTICLES_INCLUDE="$PWD/capi/include"
export RICEMATH_FLUIDPARTICLES_LIB="$PWD/target/release/libricemath_fluid_particles_capi.a"
R CMD INSTALL r
```

## Example

How fast does a sand grain of 0.1 mm settle in water?

```r
library(ricemathfluidparticles)

# diameter (m), particle and water density (kg/m^3), viscosity (Pa s), gravity (m/s^2)
speed <- settling_velocity("schiller_naumann", 1, 0.0001, 2650, 1000, 0.001, 9.80665)
cat(sprintf("settling speed: %.6f m/s\n", speed))
cat(sprintf("Reynolds number: %.4f\n", particle_reynolds_number(speed, 0.0001, 1000, 0.001)))
```

Output:

<!-- expected output of r/tests/example.R -->
```text
settling speed: 0.007967 m/s
Reynolds number: 0.7967
```

## Errors

When the library rejects an input, the function raises an R error. Your session goes on.
The message names the kind of error, the input and the reason. The classes of the error are
`ricemath_<kind>` and `ricemath_error`. The kinds are `invalid_input`, `out_of_range`,
`no_value`, `no_convergence` and `panic`. The error also has the fields `status`, `name`
and `reason`.

```r
result <- tryCatch(stokes_drag_coefficient(10),
  ricemath_out_of_range = function(e) conditionMessage(e))
```

If your own drag function raises an error, you get that error back.

## Measured inputs

Plain calls do not change: `stokes_drag_coefficient(0.5)` gives the same number as before. The
call with a measured input has the same name and the same argument order:

```r
stokes_drag_coefficient(0.5)
stokes_drag_coefficient(errors::set_errors(0.5, 0.01))
```

The `std_dev` is one standard deviation in the unit of the input. A temperature difference uses
the difference unit. A `std_dev` of zero, and a plain number, mean the input is exact. A
`near_limit` warning says the interval reaches a limit and the result is still returned. An
output with no single-valued uncertainty raises `ricemath_unavailable`.

## Uncertain inputs (details)

See also the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/guide/numbers-with-an-uncertainty.md).

A function that has a propagation form in the C library also accepts S3 objects of the class
`uncertain` (or `errors`) in any scalar position. Plain numbers stay exact. The package imports
no uncertainty package: you supply the accessors `nominal(x)` and `std_dev(x)` (or `drop_errors`
and `errors`), and optionally `covariance(x, y)`, and the operators `+`, `-` and `*` of your
class. The result is the plain value plus the gradient times the centered inputs. A bad standard
deviation raises an error that names `std_dev`. An interval that reaches a limit gives a warning
of class `near_limit`. An output with no single-valued uncertainty raises an error of class
`ricemath_unavailable`. A batch of measured values is a type error.

## Functions

Each function takes single numbers and gives one number. Each function also has a form that
ends in `_f32` and computes in single precision. `version()` gives the version of the library.
`drag_law` holds the codes of the drag laws, for example `drag_law[["MORRISON"]]`.
A function that takes `law` accepts a code or a name, such as `"morrison"`.
A function that takes `drag` accepts your own R function of the Reynolds number.

### `particle_reynolds_number`

`particle_reynolds_number(velocity, diameter, rho_fluid, mu)`

**In plain words:** Tells you if the flow around a moving particle is smooth or turbulent. You need it before you pick a drag law.

**Inputs:**
- `velocity`: speed of the particle against the fluid, in m/s. It must be finite.
- `diameter`: particle diameter, in m. It must be more than 0.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The Reynolds number `Re` (no unit).

**It fails when:**
- An input is not finite, or a positive input is 0 or less (`InvalidInput`).
- The result is too large for the number type (`NoValue`).

### `packed_bed_reynolds_number`

`packed_bed_reynolds_number(velocity, diameter, rho_fluid, mu, voidage)`

**In plain words:** Tells you if the flow between the grains of a packed bed is smooth or turbulent. Use it for a bed of particles, not for one particle.

**Inputs:**
- `velocity`: speed of the fluid if the bed were empty, in m/s. It must be finite.
- `diameter`: grain diameter, in m. It must be more than 0.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `voidage`: the part of the bed volume that is empty (no unit). It must be more than 0 and less than 1.

**Result:** The bed Reynolds number `Re'` (no unit).

**It fails when:**
- An input is not finite, or a positive input is 0 or less (`InvalidInput`).
- `voidage` is 0 or less, or 1 or more (`InvalidInput`).
- The result is too large for the number type (`NoValue`).

### `archimedes_number`

`archimedes_number(diameter, rho_particle, rho_fluid, mu, g)`

**In plain words:** Tells you how strongly gravity drives a particle through a fluid, compared with the drag of the fluid. You need it to find the terminal speed.

**Inputs:**
- `diameter`: particle diameter, in m. It must be more than 0.
- `rho_particle`: particle density, in kg/m^3. It must be more than 0.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `g`: gravity, in m/s^2. It must be more than 0.

**Result:** The Archimedes number `Ar` (no unit).

**It fails when:**
- An input is not finite, or is 0 or less (`InvalidInput`).
- The result is too large for the number type (`NoValue`).

### `stokes_drag_coefficient`

`stokes_drag_coefficient(re)`

**In plain words:** Gives the drag on a sphere when the flow is very slow and smooth. Use it for tiny particles in a thick fluid.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

### `oseen_drag_coefficient`

`oseen_drag_coefficient(re)`

**In plain words:** Gives the drag on a sphere for slow flow, a little more exact than the Stokes value.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

### `schiller_naumann_drag_coefficient`

`schiller_naumann_drag_coefficient(re)`

**In plain words:** Gives the drag on a sphere for flow from slow up to fast but not yet chaotic. It is a good default for many sand and droplet jobs.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1000.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1000 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

### `clift_gauvin_drag_coefficient`

`clift_gauvin_drag_coefficient(re)`

**In plain words:** Gives the drag on a sphere over a very wide range of flow speed. Use it when the flow can be fast.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 3e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 3e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

### `haider_levenspiel_drag_coefficient`

`haider_levenspiel_drag_coefficient(re)`

**In plain words:** Gives the drag on a sphere with the sphere form of the Haider and Levenspiel fit.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 2.6e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 2.6e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

### `morrison_drag_coefficient`

`morrison_drag_coefficient(re)`

**In plain words:** Gives the drag on a sphere for the widest range of the sphere fits of this library.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1e6.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1e6 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

### `almedeij_drag_coefficient`

`almedeij_drag_coefficient(re)`

**In plain words:** Computes the Almedeij dimensionless result (1).

**Inputs:** `re` (SI units).

**Result:** One number.

### `ceylan_drag_coefficient`

`ceylan_drag_coefficient(re)`

**In plain words:** Computes the Ceylan dimensionless result (1).

**Inputs:** `re` (SI units).

**Result:** One number.

### `cheng_drag_coefficient`

`cheng_drag_coefficient(re)`

**In plain words:** Gives the drag on a sphere with a short formula by Cheng. Use it when you want a simple explicit formula.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 2e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 2e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

### `khan_richardson_drag_coefficient`

`khan_richardson_drag_coefficient(re)`

**In plain words:** Gives the drag on a sphere with a short formula by Khan and Richardson.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

### `swamee_ojha_drag_coefficient`

`swamee_ojha_drag_coefficient(re)`

**In plain words:** Gives the drag on a sphere with a short formula by Swamee and Ojha.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1.5e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1.5e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

### `rouse_drag_coefficient`

`rouse_drag_coefficient(re)`

**In plain words:** Gives the drag on a sphere with the simple formula that Rouse proposed.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 2e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 2e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

### `engelund_hansen_drag_coefficient`

`engelund_hansen_drag_coefficient(re)`

**In plain words:** Computes the Engelund hansen dimensionless result (1).

**Inputs:** `re` (SI units).

**Result:** One number.

### `graf_drag_coefficient`

`graf_drag_coefficient(re)`

**In plain words:** Computes the Graf dimensionless result (1).

**Inputs:** `re` (SI units).

**Result:** One number.

### `mikhailov_freire_drag_coefficient`

`mikhailov_freire_drag_coefficient(re)`

**In plain words:** Computes the Mikhailov freire dimensionless result (1).

**Inputs:** `re` (SI units).

**Result:** One number.

### `haider_levenspiel_shape_drag_coefficient`

`haider_levenspiel_shape_drag_coefficient(re, sphericity)`

**In plain words:** Gives the drag on a grain that is not round, when you know its sphericity.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 2.6e5.
- `sphericity`: how close the particle is to a sphere (no unit). 1 is a sphere. It must be at least 0.026 and at most 1.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` or `sphericity` is not finite, or is 0 or less, or `sphericity` is above 1 (`InvalidInput`).
- `re` is above 2.6e5 (`OutOfRange`).
- `sphericity` is below 0.026 (`OutOfRange`).
- The result is too large for the number type (`NoValue`).

### `ganser_drag_coefficient`

`ganser_drag_coefficient(re, sphericity)`

**In plain words:** Gives the drag on a grain of about equal size in all directions (such as a cube or a rounded stone), when you know its sphericity.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1e5.
- `sphericity`: how close the particle is to a sphere (no unit). 1 is a sphere. It must be at least 0.1 and at most 1.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` or `sphericity` is not finite, or is 0 or less, or `sphericity` is above 1 (`InvalidInput`).
- `re` is above 1e5 (`OutOfRange`).
- `sphericity` is below 0.1 (`OutOfRange`).
- The result is too large for the number type (`NoValue`).

### `ergun_minimum_fluidization_reynolds`

`ergun_minimum_fluidization_reynolds(ar, voidage, sphericity)`

**In plain words:** Tells you at which flow the bed starts to float, when you know the grain shape and the bed voidage.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.
- `voidage`: the empty part of the bed at that point (no unit). It must be more than 0 and less than 1.
- `sphericity`: how close the grain is to a sphere (no unit). It must be more than 0 and at most 1.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).

### `wen_yu_minimum_fluidization_reynolds`

`wen_yu_minimum_fluidization_reynolds(ar)`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Wen and Yu. You only need the Archimedes number.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- `ar` is not finite or is negative (`InvalidInput`).

### `chitester_minimum_fluidization_reynolds`

`chitester_minimum_fluidization_reynolds(ar)`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Chitester and others. You only need the Archimedes number.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- `ar` is not finite or is negative (`InvalidInput`).

### `grace_minimum_fluidization_reynolds`

`grace_minimum_fluidization_reynolds(ar)`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Grace. You only need the Archimedes number.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- `ar` is not finite or is negative (`InvalidInput`).

### `wen_yu_voidage_inertial`

`wen_yu_voidage_inertial(sphericity)`

**In plain words:** Computes the Wen yu voidage inertial dimensionless result (1).

**Inputs:** `sphericity` (SI units).

**Result:** One number.

### `wen_yu_voidage_viscous`

`wen_yu_voidage_viscous(sphericity)`

**In plain words:** Computes the Wen yu voidage viscous dimensionless result (1).

**Inputs:** `sphericity` (SI units).

**Result:** One number.

### `richardson_zaki_exponent`

`richardson_zaki_exponent(re, wall_ratio)`

**In plain words:** Gives the exponent that tells how strongly a crowd of particles slows the settling. It also counts the effect of the tube wall.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite and 0 or more.
- `wall_ratio`: particle diameter divided by tube diameter (no unit). It must be 0 or more and less than 1.

**Result:** The exponent `n` (no unit).

**It fails when:**
- `re` or `wall_ratio` is not finite or is out of its limits (`InvalidInput`).

### `garside_al_dibouni_exponent`

`garside_al_dibouni_exponent(re)`

**In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Garside and Al-Dibouni.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite and 0 or more.

**Result:** The exponent `n` (no unit).

**It fails when:**
- `re` is not finite or is negative (`InvalidInput`).

### `rowe_exponent`

`rowe_exponent(re)`

**In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Rowe.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite and 0 or more.

**Result:** The exponent `n` (no unit).

**It fails when:**
- `re` is not finite or is negative (`InvalidInput`).

### `hindered_settling_velocity`

`hindered_settling_velocity(v_terminal, voidage, n)`

**In plain words:** Tells you how fast a particle settles in a crowd, when you know how fast it settles alone.

**Inputs:**
- `v_terminal`: the speed of one particle alone, in m/s. It must be finite.
- `voidage`: the part of the volume that is fluid (no unit). It must be more than 0 and at most 1.
- `n`: the exponent from one of the exponent functions (no unit). It must be 0 or more.

**Result:** The hindered speed, in m/s.

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).

### `expanded_bed_voidage`

`expanded_bed_voidage(velocity, v_terminal, n)`

**In plain words:** Tells you how open a bed of particles becomes when fluid flows up through it at a given speed.

**Inputs:**
- `velocity`: the upward fluid speed, in m/s. It must be finite and 0 or more.
- `v_terminal`: the speed of one particle alone, in m/s. It must be more than 0.
- `n`: the exponent (no unit). It must be more than 0.

**Result:** The voidage (no unit).

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).
- `velocity` is above `v_terminal` (`NoValue`).

### `ergun_pressure_gradient`

`ergun_pressure_gradient(diameter, voidage, velocity, rho_fluid, mu)`

**In plain words:** Tells you how much pressure you lose for each metre of a packed bed. Use it to size a pump or a column.

**Inputs:**
- `diameter`: grain diameter, in m. It must be more than 0.
- `voidage`: the part of the bed volume that is empty (no unit). It must be more than 0 and less than 1.
- `velocity`: speed of the fluid if the bed were empty, in m/s. It must be 0 or more.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The pressure drop for each metre of bed, in Pa/m.

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).

### `kta_pressure_gradient`

`kta_pressure_gradient(diameter, voidage, velocity, rho_fluid, mu)`

**In plain words:** Tells you the pressure loss for each metre of a packed bed, with the KTA rule. Use it for beds with a voidage in a narrow band.

**Inputs:**
- `diameter`: grain diameter, in m. It must be more than 0.
- `voidage`: the part of the bed volume that is empty (no unit). It must be more than 0 and less than 1.
- `velocity`: speed of the fluid if the bed were empty, in m/s. It must be 0 or more.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The pressure drop for each metre of bed, in Pa/m.

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).
- `voidage` is below 0.36 or above 0.42 (`OutOfRange`).
- The bed Reynolds number is outside 1 to 1e5 (`OutOfRange`, named `velocity`).

### `kozeny_carman_pressure_gradient`

`kozeny_carman_pressure_gradient(diameter, voidage, velocity, rho_fluid, mu)`

**In plain words:** Tells you the pressure loss for each metre of a packed bed when the flow is slow.

**Inputs:**
- `diameter`: grain diameter, in m. It must be more than 0.
- `voidage`: the part of the bed volume that is empty (no unit). It must be more than 0 and less than 1.
- `velocity`: speed of the fluid if the bed were empty, in m/s. It must be 0 or more.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The pressure drop for each metre of bed, in Pa/m.

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).
- The bed Reynolds number is above 10 (`OutOfRange`, named `velocity`).

### `ergun_superficial_velocity`

`ergun_superficial_velocity(diameter, voidage, gradient, rho_fluid, mu)`

**In plain words:** Tells you how fast the fluid can flow through a packed bed for a pressure loss that you allow.

**Inputs:**
- `diameter`: grain diameter, in m. It must be more than 0.
- `voidage`: the part of the bed volume that is empty (no unit). It must be more than 0 and less than 1.
- `gradient`: the allowed pressure drop for each metre, in Pa/m. It must be 0 or more.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The speed of the fluid if the bed were empty, in m/s.

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).

### `stokes_relaxation_time`

`stokes_relaxation_time(diameter, rho_particle, mu)`

**In plain words:** Tells you how long a particle needs to adjust to a new fluid speed. A short time means that it follows the fluid fast.

**Inputs:**
- `diameter`: particle diameter, in m. It must be more than 0.
- `rho_particle`: particle density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The relaxation time `tau`, in s.

**It fails when:**
- An input is not finite, or is 0 or less (`InvalidInput`).

### `stokes_transient_velocity`

`stokes_transient_velocity(time, tau, v0, v_terminal)`

**In plain words:** Tells you how fast a particle moves some time after it starts to fall or to slow down.

**Inputs:**
- `time`: time since the start, in s. It must be 0 or more.
- `tau`: the relaxation time, in s. It must be more than 0.
- `v0`: the speed at the start, in m/s. It must be finite.
- `v_terminal`: the steady speed, in m/s. It must be finite.

**Result:** The speed at `time`, in m/s.

**It fails when:**
- An input is not finite, `time` is negative, or `tau` is 0 or less (`InvalidInput`).

### `stokes_transient_distance`

`stokes_transient_distance(time, tau, v0, v_terminal)`

**In plain words:** Tells you how far a particle has moved some time after it starts to fall or to slow down.

**Inputs:**
- `time`: time since the start, in s. It must be 0 or more.
- `tau`: the relaxation time, in s. It must be more than 0.
- `v0`: the speed at the start, in m/s. It must be finite.
- `v_terminal`: the steady speed, in m/s. It must be finite.

**Result:** The distance moved, in m.

**It fails when:**
- An input is not finite, `time` is negative, or `tau` is 0 or less (`InvalidInput`).

### `stokes_terminal_velocity`

`stokes_terminal_velocity(diameter, rho_particle, rho_fluid, mu, g)`

**In plain words:** Tells you how fast a small particle falls in a thick fluid. It is the quick closed formula for slow flow.

**Inputs:**
- `diameter`: particle diameter, in m. It must be more than 0.
- `rho_particle`: particle density, in kg/m^3. It must be more than 0.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `g`: gravity, in m/s^2. It must be more than 0.

**Result:** The steady speed, in m/s.

**It fails when:**
- An input is not finite, or is 0 or less (`InvalidInput`).
- The particle Reynolds number of the answer is above 1 (`OutOfRange`, named `diameter`).

### `fluidized_bed_pressure_drop`

`fluidized_bed_pressure_drop(height, voidage, rho_particle, rho_fluid, g)`

**In plain words:** Computes the pressure drop across a fluidized bed.

**Inputs:** `height`, `voidage`, `rho_particle`, `rho_fluid`, `g` (SI units).

**Result:** One number.

### `bed_height_at_voidage`

`bed_height_at_voidage(height0, voidage0, voidage)`

**In plain words:** Computes the bed height after expansion.

**Inputs:** `height0`, `voidage0`, `voidage` (SI units).

**Result:** One number.

### `richardson_minimum_fluidization_reynolds`

`richardson_minimum_fluidization_reynolds(ar)`

**In plain words:** Computes the Richardson dimensionless minimum fluidization Reynolds number.

**Inputs:** `ar` (SI units).

**Result:** One number.

### `saxena_vogel_minimum_fluidization_reynolds`

`saxena_vogel_minimum_fluidization_reynolds(ar)`

**In plain words:** Computes the Saxena Vogel dimensionless minimum fluidization Reynolds number.

**Inputs:** `ar` (SI units).

**Result:** One number.

### `babu_minimum_fluidization_reynolds`

`babu_minimum_fluidization_reynolds(ar)`

**In plain words:** Computes the Babu dimensionless minimum fluidization Reynolds number.

**Inputs:** `ar` (SI units).

**Result:** One number.

### `thonglimp_minimum_fluidization_reynolds`

`thonglimp_minimum_fluidization_reynolds(ar)`

**In plain words:** Computes the Thonglimp dimensionless minimum fluidization Reynolds number.

**Inputs:** `ar` (SI units).

**Result:** One number.

### `drag_coefficient`

`drag_coefficient(law, sphericity, re)`

**In plain words:** Gives the drag coefficient with the law that you choose. Use it when the law is a setting of your program.

**Inputs:**
- `law`: the drag law (`DragLaw`). Some laws carry a sphericity or other shape values.
- `re`: the particle Reynolds number (no unit). It must be more than 0 and in the range of the law.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- An input is not valid for the law (`InvalidInput`).
- An input is outside the range of the law (`OutOfRange`).

### `settling_velocity`

`settling_velocity(law, sphericity, diameter, rho_particle, rho_fluid, mu, g)`

**In plain words:** Tells you how fast a particle falls at a steady speed, with the drag law that you choose.

**Inputs:**
- `law`: the drag law (`DragLaw`). Some laws carry a sphericity or other shape values. The type lists the laws that this function accepts.
- `diameter`: particle diameter, in m. It must be more than 0.
- `rho_particle`: particle density, in kg/m^3. It must be more than 0.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `g`: gravity, in m/s^2. It must be more than 0.

**Result:** The steady speed, in m/s.

**It fails when:**
- An input is not valid (`InvalidInput`), for example a `diameter`, `rho_particle`, `rho_fluid`, `mu` or `g` that is not more than 0, or not finite, or a sphericity outside `(0, 1]` for a shape law.
- The answer is outside the range of the law (`OutOfRange`), for example when the terminal Reynolds number is above the limit of the law.

### `terminal_reynolds_number`

`terminal_reynolds_number(drag, ar, re_max)`

**In plain words:** Finds the Reynolds number of a particle that falls at its steady speed. Use it when you pick the drag law yourself.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.
- `re_max`: the largest Reynolds number that your drag law accepts (no unit). It must be finite and more than 0.
- `drag`: your drag function. It takes `Re` and gives `Cd`, or an error.

**Result:** The Reynolds number at the steady speed (no unit).

**It fails when:**
- `ar` or `re_max` is not valid (`InvalidInput`).
- The answer is above `re_max` (`OutOfRange`).
- Your drag function gives an error. The function passes that error on.

### `terminal_velocity`

`terminal_velocity(drag, diameter, rho_particle, rho_fluid, mu, g, re_max)`

**In plain words:** Tells you how fast a particle falls at a steady speed in a fluid, with the drag law that you give. Use it for sand in water, dust in air and similar jobs.

**Inputs:**
- `diameter`: particle diameter, in m. It must be more than 0.
- `rho_particle`: particle density, in kg/m^3. It must be more than 0.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `g`: gravity, in m/s^2. It must be more than 0.
- `re_max`: the largest Reynolds number that your drag law accepts (no unit). It must be more than 0.
- `drag`: your drag function. It takes `Re` and gives `Cd`, or an error.

**Result:** The steady speed, in m/s.

**It fails when:**
- An input is not finite, or is 0 or less (`InvalidInput`).
- The answer is above `re_max` (`OutOfRange`).
- Your drag function gives an error. The function passes that error on.

### `francis_wall_factor`

`francis_wall_factor(wall_ratio)`

**In plain words:** Computes the Francis wall factor (1).

**Inputs:** `wall_ratio` (SI units).

**Result:** One number.

### `haberman_sayre_wall_factor`

`haberman_sayre_wall_factor(wall_ratio)`

**In plain words:** Computes the Haberman-Sayre wall factor (1).

**Inputs:** `wall_ratio` (SI units).

**Result:** One number.

### `munroe_wall_factor`

`munroe_wall_factor(wall_ratio)`

**In plain words:** Computes the Munroe wall factor (1).

**Inputs:** `wall_ratio` (SI units).

**Result:** One number.

### `di_felice_wall_factor`

`di_felice_wall_factor(re, wall_ratio)`

**In plain words:** Computes the Di Felice wall factor (1).

**Inputs:** `re`, `wall_ratio` (SI units).

**Result:** One number.

### `dimensionless_diameter`

`dimensionless_diameter(diameter, rho_particle, rho_fluid, mu, g)`

**In plain words:** Turns a particle diameter into the dimensionless diameter `d*` that settling laws use.

**Inputs:**
- `diameter`: particle diameter, in m. It must be more than 0.
- `rho_particle`: particle density, in kg/m^3. It must be more than 0.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `g`: gravity, in m/s^2. It must be more than 0.

**Result:** The dimensionless diameter (no unit).

**It fails when:**
- An input is not finite, or is 0 or less (`InvalidInput`).
- The result is too large for the number type (`NoValue`).

### `dimensionless_velocity`

`dimensionless_velocity(velocity, rho_particle, rho_fluid, mu, g)`

**In plain words:** Turns a particle speed into the dimensionless velocity `v*` that settling laws use. The sign of the speed does not matter.

**Inputs:**
- `velocity`: particle speed, in m/s. It must be finite; the sign is ignored.
- `rho_particle`: particle density, in kg/m^3. It must be more than 0.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `g`: gravity, in m/s^2. It must be more than 0.

**Result:** The dimensionless velocity (no unit).

**It fails when:**
- An input is not finite, or the density, viscosity or gravity is 0 or less (`InvalidInput`).
- The two densities are equal, or the result is too large (`NoValue`).

### `stokes_number`

`stokes_number(velocity, diameter, rho_particle, mu, length)`

**In plain words:** Tells you how well a particle follows the flow: the ratio of its stopping time to a flow time.

**Inputs:**
- `velocity`: flow speed, in m/s. It must be finite; the sign is ignored.
- `diameter`: particle diameter, in m. It must be more than 0.
- `rho_particle`: particle density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `length`: length of the flow, in m. It must be more than 0.

**Result:** The Stokes number (no unit): `rho_particle * diameter^2 * |velocity| / (18 * mu * length)`.

**It fails when:**
- An input is outside its range or not finite (`InvalidInput`).
- The result is not finite (`NoValue`).

**Example:** With `velocity` 0.1, `diameter` 1e-5, `rho_particle` 2650, `mu` 1e-3 and `length` 0.01, the result is `1.47222222222222e-4`.

**How it fits:** Use it with [`stokes_relaxation_time`](#stokes_relaxation_time) to judge if a particle follows the flow.

### `ferguson_church_dimensionless_velocity`

`ferguson_church_dimensionless_velocity(d_star, c1, c2)`

**In plain words:** Gives the dimensionless settling velocity of a grain from its dimensionless diameter, with the law of Ferguson and Church.

**Inputs:**
- `d_star`: the dimensionless diameter (no unit). It must be finite and 0 or more.
- `c1`: the viscous constant (no unit). It must be more than 0. The usual value is 18.
- `c2`: the shape constant (no unit). It must be more than 0. The usual values are 0.4 (smooth spheres), 1.0 (natural grains) and 1.2 (angular grains).

**Result:** The dimensionless velocity `w*` (no unit). It is 0 for `d_star` 0.

**It fails when:**
- An input is not finite, `c1` or `c2` is 0 or less, or `d_star` is below 0 (`InvalidInput`).
- The result is not finite (`NoValue`).

### `hadamard_rybczynski_factor`

`hadamard_rybczynski_factor(viscosity_ratio)`

**In plain words:** Tells how much a drop or bubble with a fluid inside drags less than a solid sphere of the same size.

**Inputs:**
- `viscosity_ratio`: inner viscosity divided by outer viscosity (no unit). It must be finite and 0 or more.

**Result:** The factor (no unit), from 2/3 for a bubble to 1 for a solid sphere.

**It fails when:**
- `viscosity_ratio` is not finite or is below 0 (`InvalidInput`).
- The result is not finite (`NoValue`).

### `hadamard_rybczynski_drag_coefficient`

`hadamard_rybczynski_drag_coefficient(re, viscosity_ratio)`

**In plain words:** Gives the drag coefficient of a drop or bubble in slow flow.

**Inputs:**
- `re`: Reynolds number (no unit). It must be more than 0 and at most 1.
- `viscosity_ratio`: inner viscosity divided by outer viscosity (no unit). It must be finite and 0 or more.

**Result:** The drag coefficient (no unit): the factor of `Hadamard_Rybczynski_Factor` times `24 / re`.

**It fails when:**
- An input is not finite or outside its range (`InvalidInput`).
- `re` is above 1 (`OutOfRange`).
- The result is not finite (`NoValue`).

**Example:** With `re` 0.1 and `viscosity_ratio` 0.5, the result is `186.666666666667`.

**How it fits:** It uses [`hadamard_rybczynski_factor`](#hadamard_rybczynski_factor) and [`stokes_drag_coefficient`](#stokes_drag_coefficient).

### `hadamard_rybczynski_terminal_velocity`

`hadamard_rybczynski_terminal_velocity(diameter, rho_particle, rho_fluid, mu, mu_particle, g)`

**In plain words:** Tells you how fast a drop or bubble rises or falls at its steady speed in slow flow.

**Inputs:**
- `diameter`: diameter, in m. It must be more than 0.
- `rho_particle`: density of the drop, in kg/m^3. It must be more than 0.
- `rho_fluid`: density of the fluid, in kg/m^3. It must be more than 0.
- `mu`: viscosity of the fluid, in Pa s. It must be more than 0.
- `mu_particle`: viscosity inside the drop, in Pa s. It must be finite and 0 or more.
- `g`: gravity, in m/s^2. It must be more than 0.

**Result:** The speed, in m/s. It is a magnitude and is 0 for equal densities. A ratio `mu_particle / mu` that overflows gives the solid-sphere limit (factor 1).

**It fails when:**
- An input is not finite or outside its range (`InvalidInput`).
- The Reynolds number of the particle is above 1 (`OutOfRange`).
- The result is not finite (`NoValue`).

**Example:** With `diameter` 1e-4, `rho_particle` 1000.01, `rho_fluid` 1000, `mu` 1e-3, `mu_particle` 1e-6 and `g` 9.81, the result is `8.17091862205947e-8`.

**How it fits:** For a solid sphere, use [`stokes_terminal_velocity`](#stokes_terminal_velocity).

### `holzer_sommerfeld_drag_coefficient`

`holzer_sommerfeld_drag_coefficient(re, sphericity, crosswise_sphericity)`

**In plain words:** Computes the Holzer-Sommerfeld drag coefficient (1).

**Inputs:** `re`, `sphericity`, `crosswise_sphericity` (SI units).

**Result:** One number.

### `tran_cong_drag_coefficient`

`tran_cong_drag_coefficient(re, diameter_ratio, circularity)`

**In plain words:** Computes the Tran-Cong drag coefficient (1).

**Inputs:** `re`, `diameter_ratio`, `circularity` (SI units).

**Result:** One number.

### `power_law_particle_reynolds_number`

`power_law_particle_reynolds_number(velocity, diameter, rho_fluid, consistency, flow_index)`

**In plain words:** Computes the power-law particle Reynolds number.

**Inputs:** `velocity`, `diameter`, `rho_fluid`, `consistency`, `flow_index` (SI units).

**Result:** One number.

### `power_law_drag_coefficient_amu`

`power_law_drag_coefficient_amu(re, flow_index)`

**In plain words:** Computes the power-law drag coefficient (AMU form).

**Inputs:** `re`, `flow_index` (SI units).

**Result:** One number.

### `power_law_drag_coefficient_kmy`

`power_law_drag_coefficient_kmy(re, flow_index)`

**In plain words:** Computes the power-law drag coefficient (KMY form).

**Inputs:** `re`, `flow_index` (SI units).

**Result:** One number.

### `power_law_terminal_velocity_amu`

`power_law_terminal_velocity_amu(diameter, rho_particle, rho_fluid, consistency, flow_index, g)`

**In plain words:** Computes the power-law terminal velocity (AMU form).

**Inputs:** `diameter`, `rho_particle`, `rho_fluid`, `consistency`, `flow_index`, `g` (SI units).

**Result:** One number.

### `power_law_terminal_velocity_kmy`

`power_law_terminal_velocity_kmy(diameter, rho_particle, rho_fluid, consistency, flow_index, g)`

**In plain words:** Computes the power-law terminal velocity (KMY form).

**Inputs:** `diameter`, `rho_particle`, `rho_fluid`, `consistency`, `flow_index`, `g` (SI units).

**Result:** One number.

### `gravity_yield_number`

`gravity_yield_number(yield_stress, diameter, rho_particle, rho_fluid, g)`

**In plain words:** Computes the dimensionless gravity yield number.

**Inputs:** `yield_stress`, `diameter`, `rho_particle`, `rho_fluid`, `g` (SI units).

**Result:** One number.

### `eotvos_number`

`eotvos_number(diameter, rho_particle, rho_fluid, surface_tension, g)`

**In plain words:** Computes the dimensionless Eotvos number.

**Inputs:** `diameter`, `rho_particle`, `rho_fluid`, `surface_tension`, `g` (SI units).

**Result:** One number.

### `morton_number`

`morton_number(rho_particle, rho_fluid, mu, surface_tension, g)`

**In plain words:** Computes the dimensionless Morton number.

**Inputs:** `rho_particle`, `rho_fluid`, `mu`, `surface_tension`, `g` (SI units).

**Result:** One number.

### `mendelson_bubble_velocity`

`mendelson_bubble_velocity(diameter, rho_fluid, surface_tension, g)`

**In plain words:** Computes the Mendelson bubble rise velocity.

**Inputs:** `diameter`, `rho_fluid`, `surface_tension`, `g` (SI units).

**Result:** One number.

### `davies_taylor_bubble_velocity`

`davies_taylor_bubble_velocity(curvature_radius, g)`

**In plain words:** Computes the Davies-Taylor bubble rise velocity.

**Inputs:** `curvature_radius`, `g` (SI units).

**Result:** One number.

### `bubble_drag_coefficient_tomiyama_clean`

`bubble_drag_coefficient_tomiyama_clean(re, eotvos)`

**In plain words:** Computes the Tomiyama bubble drag coefficient, clean liquid.

**Inputs:** `re`, `eotvos` (SI units).

**Result:** One number.

### `bubble_drag_coefficient_tomiyama_contaminated`

`bubble_drag_coefficient_tomiyama_contaminated(re, eotvos)`

**In plain words:** Computes the Tomiyama bubble drag coefficient, contaminated liquid.

**Inputs:** `re`, `eotvos` (SI units).

**Result:** One number.

### `distorted_drag_coefficient_ishii_zuber`

`distorted_drag_coefficient_ishii_zuber(eotvos)`

**In plain words:** Computes the Ishii-Zuber distorted-bubble drag coefficient.

**Inputs:** `eotvos` (SI units).

**Result:** One number.

### `grace_terminal_velocity`

`grace_terminal_velocity(diameter, rho_particle, rho_fluid, mu, surface_tension, g)`

**In plain words:** Computes the Grace terminal velocity of a bubble or drop.

**Inputs:** `diameter`, `rho_particle`, `rho_fluid`, `mu`, `surface_tension`, `g` (SI units).

**Result:** One number.

### `random_bed_voidage_jeschar`

`random_bed_voidage_jeschar(diameter_ratio)`

**In plain words:** Computes the Jeschar random-bed voidage.

**Inputs:** `diameter_ratio` (SI units).

**Result:** One number.

### `random_bed_voidage_dixon`

`random_bed_voidage_dixon(diameter_ratio)`

**In plain words:** Computes the Dixon random-bed voidage.

**Inputs:** `diameter_ratio` (SI units).

**Result:** One number.

Not in this language: batch_kernel, oseen_drag_coefficient_batch, rouse_drag_coefficient_batch, stokes_drag_coefficient_batch, oseen_drag_coefficient_ratio, schiller_naumann_drag_coefficient_ratio, stokes_drag_coefficient_ratio, clift_gauvin_drag_coefficient_ratio, haider_levenspiel_drag_coefficient_ratio, morrison_drag_coefficient_ratio, ganser_drag_coefficient_ratio, haider_levenspiel_shape_drag_coefficient_ratio, cheng_drag_coefficient_ratio, khan_richardson_drag_coefficient_ratio, rouse_drag_coefficient_ratio, swamee_ojha_drag_coefficient_ratio, chitester_minimum_fluidization_reynolds_ratio, ergun_minimum_fluidization_reynolds_ratio, grace_minimum_fluidization_reynolds_ratio, wen_yu_minimum_fluidization_reynolds_ratio, expanded_bed_voidage_ratio, garside_al_dibouni_exponent_ratio, hindered_settling_velocity_ratio, richardson_zaki_exponent_ratio, rowe_exponent_ratio, drag_coefficient_ratio, settling_velocity_ratio, archimedes_number_ratio, packed_bed_reynolds_number_ratio, particle_reynolds_number_ratio, ergun_pressure_gradient_ratio, ergun_superficial_velocity_ratio, kozeny_carman_pressure_gradient_ratio, kta_pressure_gradient_ratio, stokes_terminal_velocity_ratio, stokes_relaxation_time_ratio, stokes_transient_distance_ratio, stokes_transient_velocity_ratio

## Release notes

- 0.1.2: first R package.

## Source

The source of this package is in [the r folder](https://github.com/ricemath/ricemath-fluid-particles/tree/main/r).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
