# Fluid and particle calculations for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-particles/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-particles/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-particles/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-particles/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-particles/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-particles/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-particles/blob/main/cobol/README.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-particles/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-particles/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-particles/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-particles/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-particles/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-particles/blob/main/vb/README.md)

This library tells you how small solid particles move through a [fluid](https://en.wikipedia.org/wiki/Fluid), such as a sand grain that sinks in water. It also tells you how a fluid flows through a tube that is full of grains.

![A particle falls at a steady speed when the pull of gravity equals the push of buoyancy and drag together.](../docs/images/forces-on-a-falling-particle.svg)

**What you can do with it:**
- Find how fast a sand grain sinks in water: [`stokes_terminal_velocity`](#stokes_terminal_velocity) for slow flow, or [`terminal_velocity`](#terminal_velocity) with any drag law.
- Check if the flow around a particle is smooth or turbulent: [`particle_reynolds_number`](#particle_reynolds_number).
- Get the drag on a sphere or on a grain that is not round: [`schiller_naumann_drag_coefficient`](#schiller_naumann_drag_coefficient) and [`ganser_drag_coefficient`](#ganser_drag_coefficient).
- Follow the speed and the distance of a particle after it starts to fall: [`stokes_transient_velocity`](#stokes_transient_velocity) and [`stokes_transient_distance`](#stokes_transient_distance).
- Find how much slower a crowd of particles settles: [`hindered_settling_velocity`](#hindered_settling_velocity).
- Find the pressure that a fluid loses in a packed bed: [`ergun_pressure_gradient`](#ergun_pressure_gradient).
- Find the flow at which a bed of grains starts to float: [`wen_yu_minimum_fluidization_reynolds`](#wen_yu_minimum_fluidization_reynolds).
- Pick the drag law with a setting of your program: [`drag_coefficient`](#drag_coefficient).

**Who uses it:**
- Chemical engineers size packed columns and fluidized bed reactors, and the pumps for them.
- Water-treatment engineers design settling tanks and sand filters.
- River and coastal engineers estimate how fast sand and silt settle in water.
- Students check the hand calculations of a fluid-mechanics course.

**Main topics:**
- [Reynolds number](https://en.wikipedia.org/wiki/Reynolds_number) and [Archimedes number](https://en.wikipedia.org/wiki/Archimedes_number): two numbers with no unit that tell the type of flow and the strength of gravity against viscosity.
- [Drag coefficient](https://en.wikipedia.org/wiki/Drag_coefficient): how hard the fluid pushes against a moving sphere or a grain that is not round.
- [Terminal velocity](https://en.wikipedia.org/wiki/Terminal_velocity): the steady speed of a falling particle.
- [Stokes' law](https://en.wikipedia.org/wiki/Stokes%27_law): the classical formulas for slow, smooth flow, and how a particle changes its speed with time.
- [Sedimentation](https://en.wikipedia.org/wiki/Sedimentation): why a crowd of particles settles slower than one particle.
- [Pressure drop](https://en.wikipedia.org/wiki/Pressure_drop) in a [packed bed](https://en.wikipedia.org/wiki/Packed_bed): the pressure that the fluid loses between the grains (the [Ergun equation](https://en.wikipedia.org/wiki/Ergun_equation)).
- [Fluidization](https://en.wikipedia.org/wiki/Fluidization): the flow at which a bed of grains starts to float like a liquid.

**A small example.** A sand grain of 0.1 mm diameter (2650 kg/m^3) sinks in water (1000 kg/m^3, viscosity 1e-3 Pa s). The [Archimedes number](https://en.wikipedia.org/wiki/Archimedes_number) of this grain is 16.18 (this value is in the doc test of [`archimedes_number`](#archimedes_number)). The Reynolds number of its fall is below 1 (about 0.9), so the [Stokes' law](https://en.wikipedia.org/wiki/Stokes%27_law) applies:

```rust
use ricemath_fluid_particles::stokes_terminal_velocity;
let speed = stokes_terminal_velocity(1e-4_f64, 2650.0, 1000.0, 1e-3, 9.80665)?;
// speed = 0.008989... m/s, about 9 mm each second
```

You give SI units (metres, kilograms, seconds). You get a number back, or an error that says what is wrong with your input. The library never guesses outside the range where a published method is valid.

This page tells you how to call the library from Fortran. The package calls the ricemath C library. You give sizes, densities and fluid properties in SI units (metres, kilograms, seconds). Each function returns a result. When the input is not valid, the status is not zero and your program keeps running.

## Install

You need gfortran, the Fortran Package Manager (`fpm`) and a C toolchain. Build the C library, then test this package.

```sh
git clone https://github.com/ricemath/ricemath-fluid-particles
cd ricemath-fluid-particles
cargo build --release -p ricemath-fluid-particles-capi
export RICEMATH_LIB="$PWD/target/release"
export LIBRARY_PATH="$RICEMATH_LIB${LIBRARY_PATH:+:$LIBRARY_PATH}"
export LD_LIBRARY_PATH="$RICEMATH_LIB${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
cd fortran
fpm test --link-flag "-L$RICEMATH_LIB -Wl,-rpath,$RICEMATH_LIB"
```

To use the module in your own fpm project, add `fortran/` as a path dependency and link `ricemath_fluid_particles_capi` from the same `RICEMATH_LIB` directory. The shared library is `libricemath_fluid_particles_capi.so`. The static library is `libricemath_fluid_particles_capi.a`.

## Example

How fast does a sand grain of 0.1 mm settle in water?

```fortran
program sand
  use iso_c_binding, only: c_double
  use ricemath_fluidparticles, only: rm_result, settling_velocity, &
    particle_reynolds_number, RM_FLUIDPARTICLES_LAW_SCHILLER_NAUMANN
  implicit none
  type(rm_result) :: speed, re
  speed = settling_velocity(RM_FLUIDPARTICLES_LAW_SCHILLER_NAUMANN, 1.0_c_double, &
    0.0001_c_double, 2650.0_c_double, 1000.0_c_double, 0.001_c_double, 9.80665_c_double)
  re = particle_reynolds_number(speed%value, 0.0001_c_double, 1000.0_c_double, 0.001_c_double)
  if (speed%status == 0 .and. re%status == 0) then
    write(*, "(a, f8.6, a)") "settling speed: ", speed%value, " m/s"
    write(*, "(a, f6.4)") "Reynolds number: ", re%value
  else
    write(*, "(a)") "error"
  end if
end program
```

Output:

```text
settling speed: 0.007967 m/s
Reynolds number: 0.7967
```

## Errors

Each function returns `rm_result`. The `_f32` form returns `rm_result32`. `status` is 0 when the call worked, and `value` then holds the number. When `status` is not 0, the call failed, `value` is 0, and your program keeps running. `kind` is the error class. `field` is the name of the input. `reason` is a short explanation. `position` is the zero-based input index.

| kind | name | meaning |
|---|---|---|
| 0 | ok | The call worked. |
| 1 | invalid_input | An input is not allowed. |
| 2 | out_of_range | The input is outside the range of the method. |
| 3 | no_value | The result is not a finite number. |
| 4 | no_convergence | The solver did not finish. |

`error_kind(status)` returns the kind. `error_kind_name(status)` returns the name. `version()` returns the version text.

```fortran
bad = stokes_drag_coefficient(10.0_c_double)
write(*, "(a, a, a, a)") trim(error_kind_name(bad%status)), " ", trim(bad%field), &
  " "//trim(bad%reason)
good = stokes_drag_coefficient(0.5_c_double)
write(*, "(a, f0.1)") "Stokes Cd: ", good%value
```

Output:

```text
out_of_range re above the upper end of the stated range of the correlation
Stokes Cd: 48.0
```

The second call runs after the rejected call. The process does not stop.

## Optional uncertainty

Everything above is unchanged: a plain call such as `stokes_drag_coefficient(0.5_c_double)` takes real numbers and returns an `rm_result`. This section is for inputs that come from a measurement.

Each double precision function in the list of this page has a second form with the same name. Give each input as `rm_measured(value, std_dev)`, with the standard deviation in the unit of the input (for a temperature, a difference). An input with no `std_dev` is exact. The result is an `rm_measured_result` with `value`, `std_dev`, `gradient`, `note`, `note_input`, and the same `status`, `kind`, `field` and `reason` as a plain result. An optional last argument `correlation` is an n by n matrix; leave it out and the inputs are independent. A negative, infinite or NaN `std_dev` is rejected with `std_dev` in the reason. Read `note`: 0 means nothing to report, and `note_text(note)` gives the text.

```fortran
program measured
  use, intrinsic :: iso_c_binding, only: c_double
  use ricemath_fluidparticles
  implicit none
  type(rm_result) :: plain
  type(rm_measured_result) :: r
  plain = stokes_drag_coefficient(0.5_c_double)
  write(*, "(a, f0.1)") "plain Stokes Cd: ", plain%value
  r = stokes_drag_coefficient(rm_measured(0.5_c_double, 0.005_c_double))
  write(*, "(a, f0.1, a, f0.2)") "measured Stokes Cd: ", r%value, " +/- ", r%std_dev
  write(*, "(a, i0)") "note: ", r%note
  r = stokes_drag_coefficient(rm_measured(0.99_c_double, 0.01_c_double))
  write(*, "(a, f0.2, a, f0.2)") "near the limit: ", r%value, " +/- ", r%std_dev
  write(*, "(a)") trim(note_text(r%note))//": "//trim(r%note_input)
end program measured
```

Output:

```text
plain Stokes Cd: 48.0
measured Stokes Cd: 48.0 +/- .48
note: 0
near the limit: 24.24 +/- .24
near_limit: an input interval reaches a limit or a corner: re
```

| Call | Result |
|---|---|
| `stokes_drag_coefficient(0.5_c_double)` | `rm_result`, as before |
| `stokes_drag_coefficient(rm_measured(0.5_c_double, 0.005_c_double))` | `rm_measured_result` |

The value of the measured call is bit for bit the value of the plain call. The plain calls do not change: their signatures, errors, results and speed are the same, and they need no new argument. Measured forms exist for all 74 functions of the in-scope list in `docs/uncertainty-scope.md`; the single precision forms follow.

## Particle motion

`basset_history_force(history, dt, diameter, rho_fluid, mu)` returns `rm_result`.
The history is a vector of at least two uniformly spaced relative velocities.
`particle_trajectory_step(drag, state, diameter, rho_particle, rho_fluid, mu, g,
fluid_velocity, dt, ctx)` returns `rm_trajectory_result`: `state` holds the four
components `[x, y, vx, vy]`, and `error` holds the usual status and detail fields.
The callback is a C function pointer and `ctx` is optional, as for terminal velocity.
The `_f32` forms use `rm_result32` and `rm_trajectory_result_f32`. All material
inputs are scalars; `fluid_velocity` has two entries. Inputs are unchanged and
failed trajectory results have zero state. Motion functions have no measured form
in the C header. The replay test is `fortran/test/motion.f90`.

## Functions

Each function below has a double precision form and a form whose name ends in `_f32`. Inputs and results use SI units: metre, kilogram, second and pascal. A velocity is in m/s. A density is in kg/m^3. A viscosity is in Pa s. Gravity is in m/s^2. A pressure gradient is in Pa/m. A time is in s. A number with no unit is a pure number.

A drag law is an integer code: `stokes` = 0, `oseen` = 1, `schiller_naumann` = 2, `clift_gauvin` = 3, `haider_levenspiel` = 4, `morrison` = 5, `cheng` = 6, `khan_richardson` = 7, `swamee_ojha` = 8, `rouse` = 9, `haider_levenspiel_shape` = 10, `ganser` = 11. For a sphere law, pass a quiet NaN as `sphericity`. For `haider_levenspiel_shape` and `ganser`, pass the sphericity. A function that takes `drag` wants `c_funloc` of a `bind(C)` function. That function takes the Reynolds number by value and a `type(c_ptr)` context, and it returns the drag coefficient. `ctx` is optional and defaults to a null pointer.

### `particle_reynolds_number`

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

**Fortran:** `particle_reynolds_number(velocity, diameter, rho_fluid, mu)` returns `rm_result`.

The single precision form is `particle_reynolds_number_f32(velocity, diameter, rho_fluid, mu)` returns `rm_result32`.

### `packed_bed_reynolds_number`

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

**Fortran:** `packed_bed_reynolds_number(velocity, diameter, rho_fluid, mu, voidage)` returns `rm_result`.

The single precision form is `packed_bed_reynolds_number_f32(velocity, diameter, rho_fluid, mu, voidage)` returns `rm_result32`.

### `archimedes_number`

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

**Fortran:** `archimedes_number(diameter, rho_particle, rho_fluid, mu, g)` returns `rm_result`.

The single precision form is `archimedes_number_f32(diameter, rho_particle, rho_fluid, mu, g)` returns `rm_result32`.

### `stokes_number`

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

**Fortran:** `stokes_number(velocity, diameter, rho_particle, mu, length)` returns `rm_result`.

The single precision form is `stokes_number_f32(velocity, diameter, rho_particle, mu, length)` returns `rm_result32`.

### `dimensionless_diameter`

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

**Fortran:** `dimensionless_diameter(diameter, rho_particle, rho_fluid, mu, g)` returns `rm_result`.

The single precision form is `dimensionless_diameter_f32(diameter, rho_particle, rho_fluid, mu, g)` returns `rm_result32`.

### `dimensionless_velocity`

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

**Fortran:** `dimensionless_velocity(velocity, rho_particle, rho_fluid, mu, g)` returns `rm_result`.

The single precision form is `dimensionless_velocity_f32(velocity, rho_particle, rho_fluid, mu, g)` returns `rm_result32`.

### `ferguson_church_dimensionless_velocity`

**In plain words:** Gives the dimensionless settling velocity of a grain from its dimensionless diameter, with the law of Ferguson and Church.

**Inputs:**
- `d_star`: the dimensionless diameter (no unit). It must be finite and 0 or more.
- `c1`: the viscous constant (no unit). It must be more than 0. The usual value is 18.
- `c2`: the shape constant (no unit). It must be more than 0. The usual values are 0.4 (smooth spheres), 1.0 (natural grains) and 1.2 (angular grains).

**Result:** The dimensionless velocity `w*` (no unit). It is 0 for `d_star` 0.

**It fails when:**
- An input is not finite, `c1` or `c2` is 0 or less, or `d_star` is below 0 (`InvalidInput`).
- The result is not finite (`NoValue`).

**Fortran:** `ferguson_church_dimensionless_velocity(d_star, c1, c2)` returns `rm_result`.

The single precision form is `ferguson_church_dimensionless_velocity_f32(d_star, c1, c2)` returns `rm_result32`.

### `stokes_drag_coefficient`

**In plain words:** Gives the drag on a sphere when the flow is very slow and smooth. Use it for tiny particles in a thick fluid.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Fortran:** `stokes_drag_coefficient(re)` returns `rm_result`.

The single precision form is `stokes_drag_coefficient_f32(re)` returns `rm_result32`.

### `oseen_drag_coefficient`

**In plain words:** Gives the drag on a sphere for slow flow, a little more exact than the Stokes value.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Fortran:** `oseen_drag_coefficient(re)` returns `rm_result`.

The single precision form is `oseen_drag_coefficient_f32(re)` returns `rm_result32`.

### `schiller_naumann_drag_coefficient`

**In plain words:** Gives the drag on a sphere for flow from slow up to fast but not yet chaotic. It is a good default for many sand and droplet jobs.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1000.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1000 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Fortran:** `schiller_naumann_drag_coefficient(re)` returns `rm_result`.

The single precision form is `schiller_naumann_drag_coefficient_f32(re)` returns `rm_result32`.

### `clift_gauvin_drag_coefficient`

**In plain words:** Gives the drag on a sphere over a very wide range of flow speed. Use it when the flow can be fast.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 3e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 3e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Fortran:** `clift_gauvin_drag_coefficient(re)` returns `rm_result`.

The single precision form is `clift_gauvin_drag_coefficient_f32(re)` returns `rm_result32`.

### `haider_levenspiel_drag_coefficient`

**In plain words:** Gives the drag on a sphere with the sphere form of the Haider and Levenspiel fit.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 2.6e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 2.6e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Fortran:** `haider_levenspiel_drag_coefficient(re)` returns `rm_result`.

The single precision form is `haider_levenspiel_drag_coefficient_f32(re)` returns `rm_result32`.

### `morrison_drag_coefficient`

**In plain words:** Gives the drag on a sphere for the widest range of the sphere fits of this library.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1e6.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1e6 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Fortran:** `morrison_drag_coefficient(re)` returns `rm_result`.

The single precision form is `morrison_drag_coefficient_f32(re)` returns `rm_result32`.

### `cheng_drag_coefficient`

**In plain words:** Gives the drag on a sphere with a short formula by Cheng. Use it when you want a simple explicit formula.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 2e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 2e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Fortran:** `cheng_drag_coefficient(re)` returns `rm_result`.

The single precision form is `cheng_drag_coefficient_f32(re)` returns `rm_result32`.

### `khan_richardson_drag_coefficient`

**In plain words:** Gives the drag on a sphere with a short formula by Khan and Richardson.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Fortran:** `khan_richardson_drag_coefficient(re)` returns `rm_result`.

The single precision form is `khan_richardson_drag_coefficient_f32(re)` returns `rm_result32`.

### `swamee_ojha_drag_coefficient`

**In plain words:** Gives the drag on a sphere with a short formula by Swamee and Ojha.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1.5e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1.5e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Fortran:** `swamee_ojha_drag_coefficient(re)` returns `rm_result`.

The single precision form is `swamee_ojha_drag_coefficient_f32(re)` returns `rm_result32`.

### `rouse_drag_coefficient`

**In plain words:** Gives the drag on a sphere with the simple formula that Rouse proposed.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 2e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 2e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Fortran:** `rouse_drag_coefficient(re)` returns `rm_result`.

The single precision form is `rouse_drag_coefficient_f32(re)` returns `rm_result32`.

### `haider_levenspiel_shape_drag_coefficient`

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

**Fortran:** `haider_levenspiel_shape_drag_coefficient(re, sphericity)` returns `rm_result`.

The single precision form is `haider_levenspiel_shape_drag_coefficient_f32(re, sphericity)` returns `rm_result32`.

### `ganser_drag_coefficient`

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

**Fortran:** `ganser_drag_coefficient(re, sphericity)` returns `rm_result`.

The single precision form is `ganser_drag_coefficient_f32(re, sphericity)` returns `rm_result32`.

### `hadamard_rybczynski_factor`

**In plain words:** Tells how much a drop or bubble with a fluid inside drags less than a solid sphere of the same size.

**Inputs:**
- `viscosity_ratio`: inner viscosity divided by outer viscosity (no unit). It must be finite and 0 or more.

**Result:** The factor (no unit), from 2/3 for a bubble to 1 for a solid sphere.

**It fails when:**
- `viscosity_ratio` is not finite or is below 0 (`InvalidInput`).
- The result is not finite (`NoValue`).

**Fortran:** `hadamard_rybczynski_factor(viscosity_ratio)` returns `rm_result`.

The single precision form is `hadamard_rybczynski_factor_f32(viscosity_ratio)` returns `rm_result32`.

### `hadamard_rybczynski_drag_coefficient`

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

**Fortran:** `hadamard_rybczynski_drag_coefficient(re, viscosity_ratio)` returns `rm_result`.

The single precision form is `hadamard_rybczynski_drag_coefficient_f32(re, viscosity_ratio)` returns `rm_result32`.

### `hadamard_rybczynski_terminal_velocity`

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

**Fortran:** `hadamard_rybczynski_terminal_velocity(diameter, rho_particle, rho_fluid, mu, mu_particle, g)` returns `rm_result`.

The single precision form is `hadamard_rybczynski_terminal_velocity_f32(diameter, rho_particle, rho_fluid, mu, mu_particle, g)` returns `rm_result32`.

### `terminal_reynolds_number`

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

**Fortran:** `terminal_reynolds_number(drag, ar, re_max)` returns `rm_result`.

The single precision form is `terminal_reynolds_number_f32(drag, ar, re_max)` returns `rm_result32`.

### `terminal_velocity`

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

**Fortran:** `terminal_velocity(drag, diameter, rho_particle, rho_fluid, mu, g, re_max)` returns `rm_result`.

The single precision form is `terminal_velocity_f32(drag, diameter, rho_particle, rho_fluid, mu, g, re_max)` returns `rm_result32`.

### `stokes_terminal_velocity`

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

**Fortran:** `stokes_terminal_velocity(diameter, rho_particle, rho_fluid, mu, g)` returns `rm_result`.

The single precision form is `stokes_terminal_velocity_f32(diameter, rho_particle, rho_fluid, mu, g)` returns `rm_result32`.

### `stokes_relaxation_time`

**In plain words:** Tells you how long a particle needs to adjust to a new fluid speed. A short time means that it follows the fluid fast.

**Inputs:**
- `diameter`: particle diameter, in m. It must be more than 0.
- `rho_particle`: particle density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The relaxation time `tau`, in s.

**It fails when:**
- An input is not finite, or is 0 or less (`InvalidInput`).

**Fortran:** `stokes_relaxation_time(diameter, rho_particle, mu)` returns `rm_result`.

The single precision form is `stokes_relaxation_time_f32(diameter, rho_particle, mu)` returns `rm_result32`.

### `stokes_transient_velocity`

**In plain words:** Tells you how fast a particle moves some time after it starts to fall or to slow down.

**Inputs:**
- `time`: time since the start, in s. It must be 0 or more.
- `tau`: the relaxation time, in s. It must be more than 0.
- `v0`: the speed at the start, in m/s. It must be finite.
- `v_terminal`: the steady speed, in m/s. It must be finite.

**Result:** The speed at `time`, in m/s.

**It fails when:**
- An input is not finite, `time` is negative, or `tau` is 0 or less (`InvalidInput`).

**Fortran:** `stokes_transient_velocity(time, tau, v0, v_terminal)` returns `rm_result`.

The single precision form is `stokes_transient_velocity_f32(time, tau, v0, v_terminal)` returns `rm_result32`.

### `stokes_transient_distance`

**In plain words:** Tells you how far a particle has moved some time after it starts to fall or to slow down.

**Inputs:**
- `time`: time since the start, in s. It must be 0 or more.
- `tau`: the relaxation time, in s. It must be more than 0.
- `v0`: the speed at the start, in m/s. It must be finite.
- `v_terminal`: the steady speed, in m/s. It must be finite.

**Result:** The distance moved, in m.

**It fails when:**
- An input is not finite, `time` is negative, or `tau` is 0 or less (`InvalidInput`).

**Fortran:** `stokes_transient_distance(time, tau, v0, v_terminal)` returns `rm_result`.

The single precision form is `stokes_transient_distance_f32(time, tau, v0, v_terminal)` returns `rm_result32`.

### `richardson_zaki_exponent`

**In plain words:** Gives the exponent that tells how strongly a crowd of particles slows the settling. It also counts the effect of the tube wall.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite and 0 or more.
- `wall_ratio`: particle diameter divided by tube diameter (no unit). It must be 0 or more and less than 1.

**Result:** The exponent `n` (no unit).

**It fails when:**
- `re` or `wall_ratio` is not finite or is out of its limits (`InvalidInput`).

**Fortran:** `richardson_zaki_exponent(re, wall_ratio)` returns `rm_result`.

The single precision form is `richardson_zaki_exponent_f32(re, wall_ratio)` returns `rm_result32`.

### `garside_al_dibouni_exponent`

**In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Garside and Al-Dibouni.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite and 0 or more.

**Result:** The exponent `n` (no unit).

**It fails when:**
- `re` is not finite or is negative (`InvalidInput`).

**Fortran:** `garside_al_dibouni_exponent(re)` returns `rm_result`.

The single precision form is `garside_al_dibouni_exponent_f32(re)` returns `rm_result32`.

### `rowe_exponent`

**In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Rowe.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite and 0 or more.

**Result:** The exponent `n` (no unit).

**It fails when:**
- `re` is not finite or is negative (`InvalidInput`).

**Fortran:** `rowe_exponent(re)` returns `rm_result`.

The single precision form is `rowe_exponent_f32(re)` returns `rm_result32`.

### `hindered_settling_velocity`

**In plain words:** Tells you how fast a particle settles in a crowd, when you know how fast it settles alone.

**Inputs:**
- `v_terminal`: the speed of one particle alone, in m/s. It must be finite.
- `voidage`: the part of the volume that is fluid (no unit). It must be more than 0 and at most 1.
- `n`: the exponent from one of the exponent functions (no unit). It must be 0 or more.

**Result:** The hindered speed, in m/s.

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).

**Fortran:** `hindered_settling_velocity(v_terminal, voidage, n)` returns `rm_result`.

The single precision form is `hindered_settling_velocity_f32(v_terminal, voidage, n)` returns `rm_result32`.

### `expanded_bed_voidage`

**In plain words:** Tells you how open a bed of particles becomes when fluid flows up through it at a given speed.

**Inputs:**
- `velocity`: the upward fluid speed, in m/s. It must be finite and 0 or more.
- `v_terminal`: the speed of one particle alone, in m/s. It must be more than 0.
- `n`: the exponent (no unit). It must be more than 0.

**Result:** The voidage (no unit).

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).
- `velocity` is above `v_terminal` (`NoValue`).

**Fortran:** `expanded_bed_voidage(velocity, v_terminal, n)` returns `rm_result`.

The single precision form is `expanded_bed_voidage_f32(velocity, v_terminal, n)` returns `rm_result32`.

### `ergun_pressure_gradient`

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

**Fortran:** `ergun_pressure_gradient(diameter, voidage, velocity, rho_fluid, mu)` returns `rm_result`.

The single precision form is `ergun_pressure_gradient_f32(diameter, voidage, velocity, rho_fluid, mu)` returns `rm_result32`.

### `kta_pressure_gradient`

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

**Fortran:** `kta_pressure_gradient(diameter, voidage, velocity, rho_fluid, mu)` returns `rm_result`.

The single precision form is `kta_pressure_gradient_f32(diameter, voidage, velocity, rho_fluid, mu)` returns `rm_result32`.

### `kozeny_carman_pressure_gradient`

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

**Fortran:** `kozeny_carman_pressure_gradient(diameter, voidage, velocity, rho_fluid, mu)` returns `rm_result`.

The single precision form is `kozeny_carman_pressure_gradient_f32(diameter, voidage, velocity, rho_fluid, mu)` returns `rm_result32`.

### `ergun_superficial_velocity`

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

**Fortran:** `ergun_superficial_velocity(diameter, voidage, gradient, rho_fluid, mu)` returns `rm_result`.

The single precision form is `ergun_superficial_velocity_f32(diameter, voidage, gradient, rho_fluid, mu)` returns `rm_result32`.

### `ergun_minimum_fluidization_reynolds`

**In plain words:** Tells you at which flow the bed starts to float, when you know the grain shape and the bed voidage.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.
- `voidage`: the empty part of the bed at that point (no unit). It must be more than 0 and less than 1.
- `sphericity`: how close the grain is to a sphere (no unit). It must be more than 0 and at most 1.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).

**Fortran:** `ergun_minimum_fluidization_reynolds(ar, voidage, sphericity)` returns `rm_result`.

The single precision form is `ergun_minimum_fluidization_reynolds_f32(ar, voidage, sphericity)` returns `rm_result32`.

### `wen_yu_minimum_fluidization_reynolds`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Wen and Yu. You only need the Archimedes number.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- `ar` is not finite or is negative (`InvalidInput`).

**Fortran:** `wen_yu_minimum_fluidization_reynolds(ar)` returns `rm_result`.

The single precision form is `wen_yu_minimum_fluidization_reynolds_f32(ar)` returns `rm_result32`.

### `chitester_minimum_fluidization_reynolds`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Chitester and others. You only need the Archimedes number.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- `ar` is not finite or is negative (`InvalidInput`).

**Fortran:** `chitester_minimum_fluidization_reynolds(ar)` returns `rm_result`.

The single precision form is `chitester_minimum_fluidization_reynolds_f32(ar)` returns `rm_result32`.

### `grace_minimum_fluidization_reynolds`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Grace. You only need the Archimedes number.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- `ar` is not finite or is negative (`InvalidInput`).

**Fortran:** `grace_minimum_fluidization_reynolds(ar)` returns `rm_result`.

The single precision form is `grace_minimum_fluidization_reynolds_f32(ar)` returns `rm_result32`.

### `drag_coefficient`

**In plain words:** Gives the drag coefficient with the law that you choose. Use it when the law is a setting of your program.

**Inputs:**
- `law`: the drag law (`DragLaw`). Some laws carry a sphericity or other shape values.
- `re`: the particle Reynolds number (no unit). It must be more than 0 and in the range of the law.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- An input is not valid for the law (`InvalidInput`).
- An input is outside the range of the law (`OutOfRange`).

**Fortran:** `drag_coefficient(law, sphericity, re)` returns `rm_result`.

The single precision form is `drag_coefficient_f32(law, sphericity, re)` returns `rm_result32`.

### `settling_velocity`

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

**Fortran:** `settling_velocity(law, sphericity, diameter, rho_particle, rho_fluid, mu, g)` returns `rm_result`.

The single precision form is `settling_velocity_f32(law, sphericity, diameter, rho_particle, rho_fluid, mu, g)` returns `rm_result32`.


## More functions

These functions use the same result type and the same units.

### `almedeij_drag_coefficient`

**In plain words:** Computes the Almedeij dimensionless result (1).

**Inputs:**
- `re`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `almedeij_drag_coefficient(re)` returns `rm_result`.

The single precision form is `almedeij_drag_coefficient_f32(re)` returns `rm_result32`.

### `ceylan_drag_coefficient`

**In plain words:** Computes the Ceylan dimensionless result (1).

**Inputs:**
- `re`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `ceylan_drag_coefficient(re)` returns `rm_result`.

The single precision form is `ceylan_drag_coefficient_f32(re)` returns `rm_result32`.

### `engelund_hansen_drag_coefficient`

**In plain words:** Computes the Engelund hansen dimensionless result (1).

**Inputs:**
- `re`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `engelund_hansen_drag_coefficient(re)` returns `rm_result`.

The single precision form is `engelund_hansen_drag_coefficient_f32(re)` returns `rm_result32`.

### `graf_drag_coefficient`

**In plain words:** Computes the Graf dimensionless result (1).

**Inputs:**
- `re`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `graf_drag_coefficient(re)` returns `rm_result`.

The single precision form is `graf_drag_coefficient_f32(re)` returns `rm_result32`.

### `mikhailov_freire_drag_coefficient`

**In plain words:** Computes the Mikhailov freire dimensionless result (1).

**Inputs:**
- `re`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `mikhailov_freire_drag_coefficient(re)` returns `rm_result`.

The single precision form is `mikhailov_freire_drag_coefficient_f32(re)` returns `rm_result32`.

### `wen_yu_voidage_inertial`

**In plain words:** Computes the Wen yu voidage inertial dimensionless result (1).

**Inputs:**
- `sphericity`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `wen_yu_voidage_inertial(sphericity)` returns `rm_result`.

The single precision form is `wen_yu_voidage_inertial_f32(sphericity)` returns `rm_result32`.

### `wen_yu_voidage_viscous`

**In plain words:** Computes the Wen yu voidage viscous dimensionless result (1).

**Inputs:**
- `sphericity`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `wen_yu_voidage_viscous(sphericity)` returns `rm_result`.

The single precision form is `wen_yu_voidage_viscous_f32(sphericity)` returns `rm_result32`.

### `fluidized_bed_pressure_drop`

**In plain words:** Computes the pressure drop across a fluidized bed.

**Inputs:**
- `height`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `voidage`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `rho_particle`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `rho_fluid`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `g`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `fluidized_bed_pressure_drop(height, voidage, rho_particle, rho_fluid, g)` returns `rm_result`.

The single precision form is `fluidized_bed_pressure_drop_f32(height, voidage, rho_particle, rho_fluid, g)` returns `rm_result32`.

### `bed_height_at_voidage`

**In plain words:** Computes the bed height after expansion.

**Inputs:**
- `height0`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `voidage0`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `voidage`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `bed_height_at_voidage(height0, voidage0, voidage)` returns `rm_result`.

The single precision form is `bed_height_at_voidage_f32(height0, voidage0, voidage)` returns `rm_result32`.

### `richardson_minimum_fluidization_reynolds`

**In plain words:** Computes the Richardson dimensionless minimum fluidization Reynolds number.

**Inputs:**
- `ar`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `richardson_minimum_fluidization_reynolds(ar)` returns `rm_result`.

The single precision form is `richardson_minimum_fluidization_reynolds_f32(ar)` returns `rm_result32`.

### `saxena_vogel_minimum_fluidization_reynolds`

**In plain words:** Computes the Saxena Vogel dimensionless minimum fluidization Reynolds number.

**Inputs:**
- `ar`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `saxena_vogel_minimum_fluidization_reynolds(ar)` returns `rm_result`.

The single precision form is `saxena_vogel_minimum_fluidization_reynolds_f32(ar)` returns `rm_result32`.

### `babu_minimum_fluidization_reynolds`

**In plain words:** Computes the Babu dimensionless minimum fluidization Reynolds number.

**Inputs:**
- `ar`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `babu_minimum_fluidization_reynolds(ar)` returns `rm_result`.

The single precision form is `babu_minimum_fluidization_reynolds_f32(ar)` returns `rm_result32`.

### `thonglimp_minimum_fluidization_reynolds`

**In plain words:** Computes the Thonglimp dimensionless minimum fluidization Reynolds number.

**Inputs:**
- `ar`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `thonglimp_minimum_fluidization_reynolds(ar)` returns `rm_result`.

The single precision form is `thonglimp_minimum_fluidization_reynolds_f32(ar)` returns `rm_result32`.

### `francis_wall_factor`

**In plain words:** Computes the Francis wall factor (1).

**Inputs:**
- `wall_ratio`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `francis_wall_factor(wall_ratio)` returns `rm_result`.

The single precision form is `francis_wall_factor_f32(wall_ratio)` returns `rm_result32`.

### `haberman_sayre_wall_factor`

**In plain words:** Computes the Haberman-Sayre wall factor (1).

**Inputs:**
- `wall_ratio`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `haberman_sayre_wall_factor(wall_ratio)` returns `rm_result`.

The single precision form is `haberman_sayre_wall_factor_f32(wall_ratio)` returns `rm_result32`.

### `munroe_wall_factor`

**In plain words:** Computes the Munroe wall factor (1).

**Inputs:**
- `wall_ratio`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `munroe_wall_factor(wall_ratio)` returns `rm_result`.

The single precision form is `munroe_wall_factor_f32(wall_ratio)` returns `rm_result32`.

### `di_felice_wall_factor`

**In plain words:** Computes the Di Felice wall factor (1).

**Inputs:**
- `re`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `wall_ratio`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `di_felice_wall_factor(re, wall_ratio)` returns `rm_result`.

The single precision form is `di_felice_wall_factor_f32(re, wall_ratio)` returns `rm_result32`.

### `holzer_sommerfeld_drag_coefficient`

**In plain words:** Computes the Holzer-Sommerfeld drag coefficient (1).

**Inputs:**
- `re`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `sphericity`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `crosswise_sphericity`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `holzer_sommerfeld_drag_coefficient(re, sphericity, crosswise_sphericity)` returns `rm_result`.

The single precision form is `holzer_sommerfeld_drag_coefficient_f32(re, sphericity, crosswise_sphericity)` returns `rm_result32`.

### `tran_cong_drag_coefficient`

**In plain words:** Computes the Tran-Cong drag coefficient (1).

**Inputs:**
- `re`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `diameter_ratio`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `circularity`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `tran_cong_drag_coefficient(re, diameter_ratio, circularity)` returns `rm_result`.

The single precision form is `tran_cong_drag_coefficient_f32(re, diameter_ratio, circularity)` returns `rm_result32`.

### `power_law_particle_reynolds_number`

**In plain words:** Computes the power-law particle Reynolds number.

**Inputs:**
- `velocity`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `diameter`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `rho_fluid`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `consistency`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `flow_index`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `power_law_particle_reynolds_number(velocity, diameter, rho_fluid, consistency, flow_index)` returns `rm_result`.

The single precision form is `power_law_particle_reynolds_number_f32(velocity, diameter, rho_fluid, consistency, flow_index)` returns `rm_result32`.

### `power_law_drag_coefficient_amu`

**In plain words:** Computes the power-law drag coefficient (AMU form).

**Inputs:**
- `re`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `flow_index`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `power_law_drag_coefficient_amu(re, flow_index)` returns `rm_result`.

The single precision form is `power_law_drag_coefficient_amu_f32(re, flow_index)` returns `rm_result32`.

### `power_law_drag_coefficient_kmy`

**In plain words:** Computes the power-law drag coefficient (KMY form).

**Inputs:**
- `re`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `flow_index`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `power_law_drag_coefficient_kmy(re, flow_index)` returns `rm_result`.

The single precision form is `power_law_drag_coefficient_kmy_f32(re, flow_index)` returns `rm_result32`.

### `power_law_terminal_velocity_amu`

**In plain words:** Computes the power-law terminal velocity (AMU form).

**Inputs:**
- `diameter`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `rho_particle`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `rho_fluid`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `consistency`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `flow_index`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `g`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `power_law_terminal_velocity_amu(diameter, rho_particle, rho_fluid, consistency, flow_index, g)` returns `rm_result`.

The single precision form is `power_law_terminal_velocity_amu_f32(diameter, rho_particle, rho_fluid, consistency, flow_index, g)` returns `rm_result32`.

### `power_law_terminal_velocity_kmy`

**In plain words:** Computes the power-law terminal velocity (KMY form).

**Inputs:**
- `diameter`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `rho_particle`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `rho_fluid`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `consistency`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `flow_index`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `g`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `power_law_terminal_velocity_kmy(diameter, rho_particle, rho_fluid, consistency, flow_index, g)` returns `rm_result`.

The single precision form is `power_law_terminal_velocity_kmy_f32(diameter, rho_particle, rho_fluid, consistency, flow_index, g)` returns `rm_result32`.

### `gravity_yield_number`

**In plain words:** Computes the dimensionless gravity yield number.

**Inputs:**
- `yield_stress`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `diameter`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `rho_particle`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `rho_fluid`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `g`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `gravity_yield_number(yield_stress, diameter, rho_particle, rho_fluid, g)` returns `rm_result`.

The single precision form is `gravity_yield_number_f32(yield_stress, diameter, rho_particle, rho_fluid, g)` returns `rm_result32`.

### `eotvos_number`

**In plain words:** Computes the dimensionless Eotvos number.

**Inputs:**
- `diameter`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `rho_particle`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `rho_fluid`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `surface_tension`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `g`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `eotvos_number(diameter, rho_particle, rho_fluid, surface_tension, g)` returns `rm_result`.

The single precision form is `eotvos_number_f32(diameter, rho_particle, rho_fluid, surface_tension, g)` returns `rm_result32`.

### `morton_number`

**In plain words:** Computes the dimensionless Morton number.

**Inputs:**
- `rho_particle`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `rho_fluid`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `mu`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `surface_tension`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `g`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `morton_number(rho_particle, rho_fluid, mu, surface_tension, g)` returns `rm_result`.

The single precision form is `morton_number_f32(rho_particle, rho_fluid, mu, surface_tension, g)` returns `rm_result32`.

### `mendelson_bubble_velocity`

**In plain words:** Computes the Mendelson bubble rise velocity.

**Inputs:**
- `diameter`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `rho_fluid`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `surface_tension`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `g`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `mendelson_bubble_velocity(diameter, rho_fluid, surface_tension, g)` returns `rm_result`.

The single precision form is `mendelson_bubble_velocity_f32(diameter, rho_fluid, surface_tension, g)` returns `rm_result32`.

### `davies_taylor_bubble_velocity`

**In plain words:** Computes the Davies-Taylor bubble rise velocity.

**Inputs:**
- `curvature_radius`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `g`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `davies_taylor_bubble_velocity(curvature_radius, g)` returns `rm_result`.

The single precision form is `davies_taylor_bubble_velocity_f32(curvature_radius, g)` returns `rm_result32`.

### `bubble_drag_coefficient_tomiyama_clean`

**In plain words:** Computes the Tomiyama bubble drag coefficient, clean liquid.

**Inputs:**
- `re`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `eotvos`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `bubble_drag_coefficient_tomiyama_clean(re, eotvos)` returns `rm_result`.

The single precision form is `bubble_drag_coefficient_tomiyama_clean_f32(re, eotvos)` returns `rm_result32`.

### `bubble_drag_coefficient_tomiyama_contaminated`

**In plain words:** Computes the Tomiyama bubble drag coefficient, contaminated liquid.

**Inputs:**
- `re`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `eotvos`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `bubble_drag_coefficient_tomiyama_contaminated(re, eotvos)` returns `rm_result`.

The single precision form is `bubble_drag_coefficient_tomiyama_contaminated_f32(re, eotvos)` returns `rm_result32`.

### `distorted_drag_coefficient_ishii_zuber`

**In plain words:** Computes the Ishii-Zuber distorted-bubble drag coefficient.

**Inputs:**
- `eotvos`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `distorted_drag_coefficient_ishii_zuber(eotvos)` returns `rm_result`.

The single precision form is `distorted_drag_coefficient_ishii_zuber_f32(eotvos)` returns `rm_result32`.

### `grace_terminal_velocity`

**In plain words:** Computes the Grace terminal velocity of a bubble or drop.

**Inputs:**
- `diameter`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `rho_particle`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `rho_fluid`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `mu`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `surface_tension`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.
- `g`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `grace_terminal_velocity(diameter, rho_particle, rho_fluid, mu, surface_tension, g)` returns `rm_result`.

The single precision form is `grace_terminal_velocity_f32(diameter, rho_particle, rho_fluid, mu, surface_tension, g)` returns `rm_result32`.

### `random_bed_voidage_jeschar`

**In plain words:** Computes the Jeschar random-bed voidage.

**Inputs:**
- `diameter_ratio`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `random_bed_voidage_jeschar(diameter_ratio)` returns `rm_result`.

The single precision form is `random_bed_voidage_jeschar_f32(diameter_ratio)` returns `rm_result32`.

### `random_bed_voidage_dixon`

**In plain words:** Computes the Dixon random-bed voidage.

**Inputs:**
- `diameter_ratio`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) or with no unit.

**Result:** One number. A status other than 0 means the input was rejected.

**Fortran:** `random_bed_voidage_dixon(diameter_ratio)` returns `rm_result`.

The single precision form is `random_bed_voidage_dixon_f32(diameter_ratio)` returns `rm_result32`.


Not in this language: stokes_drag_coefficient_batch, oseen_drag_coefficient_batch, rouse_drag_coefficient_batch, batch_kernel.

## Release notes

- 0.1.1: first Fortran package. It calls the C library. Each function has a double precision form and an `_f32` form.

## Source

The source of this package is in [the fortran folder](https://github.com/ricemath/ricemath-fluid-particles/tree/main/fortran).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
