# ricemath-fluid-particles

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-particles/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-particles/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-particles/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-particles/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-particles/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-particles/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-particles/blob/main/cobol/README.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-particles/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-particles/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-particles/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-particles/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-particles/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-particles/blob/main/vb/README.md)

This library calculates how small particles move through a fluid. A fluid is a gas or a liquid. For example, you can ask how fast a grain of sand sinks in a river. You can also ask how much pressure you lose when water flows through a tube that is full of gravel. Engineers, scientists and students use it to size filters, settling tanks and fluidized beds. You give it sizes, densities and fluid properties in SI units (metres, kilograms, seconds). It gives you a number back, or an error that says what is wrong with your input. It never guesses outside the range where a published method is valid.

- `no_std` when you disable the default feature `std`. (`no_std` means that the crate does not need the Rust standard library.)
- No allocation: the functions do not ask for heap memory.
- No `unsafe` code with the default features.
- Generic over `f32` and `f64`.
- Same bits on every platform: all transcendental math goes through `libm`. (A transcendental function is, for example, `exp` or `ln`.)
- No extrapolation: a correlation outside its stated range returns an error. (A correlation is a formula that was fitted to measured data.)

The [bibliography](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/bibliography.md) names the source of each function.

## Install

For Perl, install the binding with [`cpanm Math::RiceMath::FluidParticles`](https://metacpan.org/pod/Math::RiceMath::FluidParticles). Read [the Perl install guide](docs/perl.md) to install its C library.

For Ada, read [the Ada page](docs/ada.md) for install and source build steps.

Run this command in your project folder:

```sh
cargo add ricemath-fluid-particles
```

Or add this line to the `[dependencies]` section of `Cargo.toml`:

```toml
ricemath-fluid-particles = "0.1"
```

- Versions on crates.io: 0.1.0 (2026-12-08), 0.1.1 (2026-12-08) and 0.1.2 (2026-12-14).
- Rust: version 1.85 or newer, edition 2024.
- Platforms: all platforms that Rust supports, also targets without an operating system. The results have the same bits on every platform.
- For `no_std`, set `default-features = false` on the dependency.

The `simd` feature is off by default. To turn it on, use:

```toml
ricemath-fluid-particles = { version = "0.1", features = ["simd"] }
```

The Stokes, Oseen and Rouse batch functions can use AVX2 on x86-64 with `std`,
or NEON on ARM64. Other targets use the scalar kernel. Each batch result has the
same bits as the scalar function. Errors also stay the same. The optional kernels
use checked, documented `unsafe` intrinsics. Speed depends on the function and
batch size. Read the [measurements and repeat commands](docs/benchmarks.md).

Import the functions that you need from the crate root:

```rust,ignore
use ricemath_fluid_particles::{DragLaw, Error, settling_velocity};
```

For worked calculations from daily work, read the [worked examples](docs/pages/examples.md).

## Quick start

The first program calculates the settling velocity of a sand grain in water.
The crate has no fixed units. Use one consistent set of units for the inputs of one call (here SI: metres, kilograms, seconds).

```rust
use ricemath_fluid_particles::{DragLaw, settling_velocity};

let v = settling_velocity(
    DragLaw::SchillerNaumann,
    1e-4,    // diameter, m
    2650.0,  // particle density, kg/m^3
    1000.0,  // fluid density, kg/m^3
    1e-3,    // dynamic viscosity, Pa s
    9.80665, // gravity, m/s^2
)
.unwrap();
println!("{v}");
assert!(v > 0.0 && v < 0.02);
```

```text
0.007967111493586062
```

The second program shows an error. Stokes' law is stated for Re <= 1 only, so Re = 10 gives an error and no number.

```rust
use ricemath_fluid_particles::{Error, stokes_drag_coefficient};

let result = stokes_drag_coefficient(10.0_f64);
println!("{result:?}");
assert!(matches!(result, Err(Error::OutOfRange { .. })));
```

```text
Err(OutOfRange { name: "re", reason: "above the upper end of the stated range of the correlation" })
```

## What you can calculate

- [Drag coefficient of a sphere from the Reynolds number](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/guide/drag-coefficient-of-a-sphere.md)
- [Drag coefficient of a non-spherical particle from its sphericity](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/guide/drag-coefficient-of-a-non-spherical-particle.md)
- [Terminal settling velocity of a particle in a fluid](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/guide/terminal-settling-velocity.md)
- [Transient settling under Stokes drag (relaxation time, velocity and distance)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/guide/transient-settling-under-stokes-drag.md)
- [Hindered settling and bed expansion (Richardson-Zaki, Garside-Al-Dibouni, Rowe)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/guide/hindered-settling-and-bed-expansion.md)
- [Pressure drop of a packed bed (Ergun, KTA, Kozeny-Carman)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/guide/packed-bed-pressure-drop.md)
- [Minimum fluidization Reynolds number](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/guide/minimum-fluidization-reynolds-number.md)

## Functions

The crate root has 36 public functions. The table is the index. Each name links to its section.
Reynolds numbers, the Archimedes number, drag coefficients, voidage, sphericity and exponents have no unit.
Each section shows SI units. The validation report gives the errors of each function.

| Function | What it does |
|---|---|
| [`oseen_drag_coefficient`](#oseen_drag_coefficient) | Gives the drag on a sphere for slow flow, a little more exact than the Stokes value. |
| [`schiller_naumann_drag_coefficient`](#schiller_naumann_drag_coefficient) | Gives the drag on a sphere for flow from slow up to fast but not yet chaotic. |
| [`stokes_drag_coefficient`](#stokes_drag_coefficient) | Gives the drag on a sphere when the flow is very slow and smooth. |
| [`clift_gauvin_drag_coefficient`](#clift_gauvin_drag_coefficient) | Gives the drag on a sphere over a very wide range of flow speed. |
| [`haider_levenspiel_drag_coefficient`](#haider_levenspiel_drag_coefficient) | Gives the drag on a sphere with the sphere form of the Haider and Levenspiel fit. |
| [`morrison_drag_coefficient`](#morrison_drag_coefficient) | Gives the drag on a sphere for the widest range of the sphere fits of this library. |
| [`ganser_drag_coefficient`](#ganser_drag_coefficient) | Gives the drag on a grain of about equal size in all directions (such as a cube or a rounded stone), when you know its sphericity. |
| [`haider_levenspiel_shape_drag_coefficient`](#haider_levenspiel_shape_drag_coefficient) | Gives the drag on a grain that is not round, when you know its sphericity. |
| [`cheng_drag_coefficient`](#cheng_drag_coefficient) | Gives the drag on a sphere with a short formula by Cheng. |
| [`khan_richardson_drag_coefficient`](#khan_richardson_drag_coefficient) | Gives the drag on a sphere with a short formula by Khan and Richardson. |
| [`rouse_drag_coefficient`](#rouse_drag_coefficient) | Gives the drag on a sphere with the simple formula that Rouse proposed. |
| [`swamee_ojha_drag_coefficient`](#swamee_ojha_drag_coefficient) | Gives the drag on a sphere with a short formula by Swamee and Ojha. |
| [`chitester_minimum_fluidization_reynolds`](#chitester_minimum_fluidization_reynolds) | Tells you at which flow the bed starts to float, with the fit of Chitester and others. |
| [`ergun_minimum_fluidization_reynolds`](#ergun_minimum_fluidization_reynolds) | Tells you at which flow the bed starts to float, when you know the grain shape and the bed voidage. |
| [`grace_minimum_fluidization_reynolds`](#grace_minimum_fluidization_reynolds) | Tells you at which flow the bed starts to float, with the fit of Grace. |
| [`wen_yu_minimum_fluidization_reynolds`](#wen_yu_minimum_fluidization_reynolds) | Tells you at which flow the bed starts to float, with the fit of Wen and Yu. |
| [`expanded_bed_voidage`](#expanded_bed_voidage) | Tells you how open a bed of particles becomes when fluid flows up through it at a given speed. |
| [`garside_al_dibouni_exponent`](#garside_al_dibouni_exponent) | Gives the exponent for the slowdown of a crowd of particles, with the method of Garside and Al-Dibouni. |
| [`hindered_settling_velocity`](#hindered_settling_velocity) | Tells you how fast a particle settles in a crowd, when you know how fast it settles alone. |
| [`richardson_zaki_exponent`](#richardson_zaki_exponent) | Gives the exponent that tells how strongly a crowd of particles slows the settling. |
| [`rowe_exponent`](#rowe_exponent) | Gives the exponent for the slowdown of a crowd of particles, with the method of Rowe. |
| [`drag_coefficient`](#drag_coefficient) | Gives the drag coefficient with the law that you choose. |
| [`settling_velocity`](#settling_velocity) | Tells you how fast a particle falls at a steady speed, with the drag law that you choose. |
| [`drag_coefficient_u`](#measured-dispatch-and-history) | Drag coefficient with measured Reynolds number and shape fields (dimensionless). |
| [`settling_velocity_u`](#measured-dispatch-and-history) | Settling speed with measured physical inputs and shape fields (m/s). |
| [`basset_history_force_u`](#measured-dispatch-and-history) | History force with measured velocity samples and physical inputs (N). |
| [`archimedes_number`](#archimedes_number) | Tells you how strongly gravity drives a particle through a fluid, compared with the drag of the fluid. |
| [`packed_bed_reynolds_number`](#packed_bed_reynolds_number) | Tells you if the flow between the grains of a packed bed is smooth or turbulent. |
| [`particle_reynolds_number`](#particle_reynolds_number) | Tells you if the flow around a moving particle is smooth or turbulent. |
| [`ergun_pressure_gradient`](#ergun_pressure_gradient) | Tells you how much pressure you lose for each metre of a packed bed. |
| [`ergun_superficial_velocity`](#ergun_superficial_velocity) | Tells you how fast the fluid can flow through a packed bed for a pressure loss that you allow. |
| [`kozeny_carman_pressure_gradient`](#kozeny_carman_pressure_gradient) | Tells you the pressure loss for each metre of a packed bed when the flow is slow. |
| [`kta_pressure_gradient`](#kta_pressure_gradient) | Tells you the pressure loss for each metre of a packed bed, with the KTA rule. |
| [`stokes_terminal_velocity`](#stokes_terminal_velocity) | Tells you how fast a small particle falls in a thick fluid. |
| [`terminal_reynolds_number`](#terminal_reynolds_number) | Finds the Reynolds number of a particle that falls at its steady speed. |
| [`terminal_velocity`](#terminal_velocity) | Tells you how fast a particle falls at a steady speed in a fluid, with the drag law that you give. |
| [`stokes_relaxation_time`](#stokes_relaxation_time) | Tells you how long a particle needs to adjust to a new fluid speed. |
| [`stokes_transient_distance`](#stokes_transient_distance) | Tells you how far a particle has moved some time after it starts to fall or to slow down. |
| [`stokes_transient_velocity`](#stokes_transient_velocity) | Tells you how fast a particle moves some time after it starts to fall or to slow down. |

The crate root also exports the enum `DragLaw` (see `drag_coefficient`), the trait `Float` (the number types `f32` and `f64` implement it), the type `Error` (see Errors), the constant `VERSION` (the crate version as text) and the range constants (for example `STOKES_RE_MAX`, `KTA_VOIDAGE_MIN`). A range constant holds the limit of one method, in the unit of its input.

### `oseen_drag_coefficient`

- **In plain words:** Gives the drag on a sphere for slow flow, a little more exact than the Stokes value.

- **Call:**

  ```rust
  pub fn oseen_drag_coefficient<T: Float>(re: T) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `re` (`T`, no unit): the particle Reynolds number. Limits: It must be finite, more than 0, and at most 5.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The drag coefficient `Cd` (no unit).

- **Errors:**

  - `Error::InvalidInput`: `re` is not finite, or is 0 or less. **Correct:** Give a finite value that is inside the limit in the Inputs table.
  - `Error::OutOfRange`: `re` is above 5. The crate does not go outside the range of the method. **Correct:** Give a value inside the range of the method, or use a method that covers your case.
  - `Error::NoValue`: The result is too large for the number type. **Correct:** Use smaller or less extreme inputs. The result must fit in the number type.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{oseen_drag_coefficient};

  let result = oseen_drag_coefficient(2.0).unwrap();
  println!("{result}");
  ```

  ```text
  16.5
  ```

- **Method:** It is the Stokes value with one correction term.

### `schiller_naumann_drag_coefficient`

- **In plain words:** Gives the drag on a sphere for flow from slow up to fast but not yet chaotic. It is a good default for many sand and droplet jobs.

- **Call:**

  ```rust
  pub fn schiller_naumann_drag_coefficient<T: Float>(
      re: T,
  ) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `re` (`T`, no unit): the particle Reynolds number. Limits: It must be finite, more than 0, and at most 1000.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The drag coefficient `Cd` (no unit).

- **Errors:**

  - `Error::InvalidInput`: `re` is not finite, or is 0 or less. **Correct:** Give a finite value that is inside the limit in the Inputs table.
  - `Error::OutOfRange`: `re` is above 1000. The crate does not go outside the range of the method. **Correct:** Give a value inside the range of the method, or use a method that covers your case.
  - `Error::NoValue`: The result is too large for the number type. **Correct:** Use smaller or less extreme inputs. The result must fit in the number type.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{schiller_naumann_drag_coefficient};

  let result = schiller_naumann_drag_coefficient(100.0).unwrap();
  println!("{result}");
  ```

  ```text
  1.091731091094873
  ```

- **Method:** It is the Stokes value with a correction for faster flow.

### `stokes_drag_coefficient`

- **In plain words:** Gives the drag on a sphere when the flow is very slow and smooth. Use it for tiny particles in a thick fluid.

- **Call:**

  ```rust
  pub fn stokes_drag_coefficient<T: Float>(re: T) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `re` (`T`, no unit): the particle Reynolds number. Limits: It must be finite, more than 0, and at most 1.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The drag coefficient `Cd` (no unit).

- **Errors:**

  - `Error::InvalidInput`: `re` is not finite, or is 0 or less. **Correct:** Give a finite value that is inside the limit in the Inputs table.
  - `Error::OutOfRange`: `re` is above 1. The crate does not go outside the range of the method. **Correct:** Give a value inside the range of the method, or use a method that covers your case.
  - `Error::NoValue`: The result is too large for the number type. **Correct:** Use smaller or less extreme inputs. The result must fit in the number type.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{stokes_drag_coefficient};

  let result = stokes_drag_coefficient(0.5).unwrap();
  println!("{result}");
  ```

  ```text
  48
  ```

- **Method:** It divides 24 by the Reynolds number.

### `clift_gauvin_drag_coefficient`

- **In plain words:** Gives the drag on a sphere over a very wide range of flow speed. Use it when the flow can be fast.

- **Call:**

  ```rust
  pub fn clift_gauvin_drag_coefficient<T: Float>(re: T) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `re` (`T`, no unit): the particle Reynolds number. Limits: It must be finite, more than 0, and at most 3e5.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The drag coefficient `Cd` (no unit).

- **Errors:**

  - `Error::InvalidInput`: `re` is not finite, or is 0 or less. **Correct:** Give a finite value that is inside the limit in the Inputs table.
  - `Error::OutOfRange`: `re` is above 3e5. The crate does not go outside the range of the method. **Correct:** Give a value inside the range of the method, or use a method that covers your case.
  - `Error::NoValue`: The result is too large for the number type. **Correct:** Use smaller or less extreme inputs. The result must fit in the number type.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{clift_gauvin_drag_coefficient};

  let result = clift_gauvin_drag_coefficient(1000.0).unwrap();
  println!("{result}");
  ```

  ```text
  0.4638673986291454
  ```

- **Method:** It uses a published curve fit of measured data.

### `haider_levenspiel_drag_coefficient`

- **In plain words:** Gives the drag on a sphere with the sphere form of the Haider and Levenspiel fit.

- **Call:**

  ```rust
  pub fn haider_levenspiel_drag_coefficient<T: Float>(
      re: T,
  ) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `re` (`T`, no unit): the particle Reynolds number. Limits: It must be finite, more than 0, and at most 2.6e5.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The drag coefficient `Cd` (no unit).

- **Errors:**

  - `Error::InvalidInput`: `re` is not finite, or is 0 or less. **Correct:** Give a finite value that is inside the limit in the Inputs table.
  - `Error::OutOfRange`: `re` is above 2.6e5. The crate does not go outside the range of the method. **Correct:** Give a value inside the range of the method, or use a method that covers your case.
  - `Error::NoValue`: The result is too large for the number type. **Correct:** Use smaller or less extreme inputs. The result must fit in the number type.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{haider_levenspiel_drag_coefficient};

  let result = haider_levenspiel_drag_coefficient(1000.0).unwrap();
  println!("{result}");
  ```

  ```text
  0.45345666579369537
  ```

- **Method:** It uses a published curve fit of measured data.

### `morrison_drag_coefficient`

- **In plain words:** Gives the drag on a sphere for the widest range of the sphere fits of this library.

- **Call:**

  ```rust
  pub fn morrison_drag_coefficient<T: Float>(re: T) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `re` (`T`, no unit): the particle Reynolds number. Limits: It must be finite, more than 0, and at most 1e6.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The drag coefficient `Cd` (no unit).

- **Errors:**

  - `Error::InvalidInput`: `re` is not finite, or is 0 or less. **Correct:** Give a finite value that is inside the limit in the Inputs table.
  - `Error::OutOfRange`: `re` is above 1e6. The crate does not go outside the range of the method. **Correct:** Give a value inside the range of the method, or use a method that covers your case.
  - `Error::NoValue`: The result is too large for the number type. **Correct:** Use smaller or less extreme inputs. The result must fit in the number type.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{morrison_drag_coefficient};

  let result = morrison_drag_coefficient(1000.0).unwrap();
  println!("{result}");
  ```

  ```text
  0.4840563078307073
  ```

- **Method:** It uses a published curve fit of measured data.

### `ganser_drag_coefficient`

- **In plain words:** Gives the drag on a grain of about equal size in all directions (such as a cube or a rounded stone), when you know its sphericity.

- **Call:**

  ```rust
  pub fn ganser_drag_coefficient<T: Float>(
      re: T,
      sphericity: T,
  ) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `re` (`T`, no unit): the particle Reynolds number. Limits: It must be finite, more than 0, and at most 1e5.
  - `sphericity` (`T`, no unit): how close the particle is to a sphere. 1 is a sphere. Limits: It must be at least 0.1 and at most 1.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The drag coefficient `Cd` (no unit).

- **Errors:**

  - `Error::InvalidInput`: `re` or `sphericity` is not finite, or is 0 or less, or `sphericity` is above 1. **Correct:** Give a finite value that is inside the limit in the Inputs table.
  - `Error::OutOfRange`: `re` is above 1e5. **Correct:** Give a value inside the range of the method, or use a method that covers your case.
  - `Error::OutOfRange`: `sphericity` is below 0.1. **Correct:** Give a value inside the range of the method, or use a method that covers your case.
  - `Error::NoValue`: The result is too large for the number type. **Correct:** Use smaller or less extreme inputs. The result must fit in the number type.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{ganser_drag_coefficient};

  let result = ganser_drag_coefficient(100.0, 0.8).unwrap();
  println!("{result}");
  ```

  ```text
  1.5204032305456965
  ```

- **Method:** It uses a published curve fit for isometric particles.

### `haider_levenspiel_shape_drag_coefficient`

- **In plain words:** Gives the drag on a grain that is not round, when you know its sphericity.

- **Call:**

  ```rust
  pub fn haider_levenspiel_shape_drag_coefficient<T: Float>(
      re: T,
      sphericity: T,
  ) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `re` (`T`, no unit): the particle Reynolds number. Limits: It must be finite, more than 0, and at most 2.6e5.
  - `sphericity` (`T`, no unit): how close the particle is to a sphere. 1 is a sphere. Limits: It must be at least 0.026 and at most 1.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The drag coefficient `Cd` (no unit).

- **Errors:**

  - `Error::InvalidInput`: `re` or `sphericity` is not finite, or is 0 or less, or `sphericity` is above 1. **Correct:** Give a finite value that is inside the limit in the Inputs table.
  - `Error::OutOfRange`: `re` is above 2.6e5. **Correct:** Give a value inside the range of the method, or use a method that covers your case.
  - `Error::OutOfRange`: `sphericity` is below 0.026. **Correct:** Give a value inside the range of the method, or use a method that covers your case.
  - `Error::NoValue`: The result is too large for the number type. **Correct:** Use smaller or less extreme inputs. The result must fit in the number type.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{haider_levenspiel_shape_drag_coefficient};

  let result = haider_levenspiel_shape_drag_coefficient(100.0, 0.8).unwrap();
  println!("{result}");
  ```

  ```text
  1.301697090940992
  ```

- **Method:** It uses a published curve fit that has the sphericity as a parameter.

### `cheng_drag_coefficient`

- **In plain words:** Gives the drag on a sphere with a short formula by Cheng. Use it when you want a simple explicit formula.

- **Call:**

  ```rust
  pub fn cheng_drag_coefficient<T: Float>(re: T) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `re` (`T`, no unit): the particle Reynolds number. Limits: It must be finite, more than 0, and at most 2e5.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The drag coefficient `Cd` (no unit).

- **Errors:**

  - `Error::InvalidInput`: `re` is not finite, or is 0 or less. **Correct:** Give a finite value that is inside the limit in the Inputs table.
  - `Error::OutOfRange`: `re` is above 2e5. The crate does not go outside the range of the method. **Correct:** Give a value inside the range of the method, or use a method that covers your case.
  - `Error::NoValue`: The result is too large for the number type. **Correct:** Use smaller or less extreme inputs. The result must fit in the number type.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{cheng_drag_coefficient};

  let result = cheng_drag_coefficient(1000.0).unwrap();
  println!("{result}");
  ```

  ```text
  0.4663412268413983
  ```

- **Method:** It adds two simple terms that follow the Reynolds number.

### `khan_richardson_drag_coefficient`

- **In plain words:** Gives the drag on a sphere with a short formula by Khan and Richardson.

- **Call:**

  ```rust
  pub fn khan_richardson_drag_coefficient<T: Float>(
      re: T,
  ) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `re` (`T`, no unit): the particle Reynolds number. Limits: It must be finite, more than 0, and at most 1e5.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The drag coefficient `Cd` (no unit).

- **Errors:**

  - `Error::InvalidInput`: `re` is not finite, or is 0 or less. **Correct:** Give a finite value that is inside the limit in the Inputs table.
  - `Error::OutOfRange`: `re` is above 1e5. The crate does not go outside the range of the method. **Correct:** Give a value inside the range of the method, or use a method that covers your case.
  - `Error::NoValue`: The result is too large for the number type. **Correct:** Use smaller or less extreme inputs. The result must fit in the number type.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{khan_richardson_drag_coefficient};

  let result = khan_richardson_drag_coefficient(1000.0).unwrap();
  println!("{result}");
  ```

  ```text
  0.48881956394511744
  ```

- **Method:** It uses a published explicit curve fit.

### `rouse_drag_coefficient`

- **In plain words:** Gives the drag on a sphere with the simple formula that Rouse proposed.

- **Call:**

  ```rust
  pub fn rouse_drag_coefficient<T: Float>(re: T) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `re` (`T`, no unit): the particle Reynolds number. Limits: It must be finite, more than 0, and at most 2e5.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The drag coefficient `Cd` (no unit).

- **Errors:**

  - `Error::InvalidInput`: `re` is not finite, or is 0 or less. **Correct:** Give a finite value that is inside the limit in the Inputs table.
  - `Error::OutOfRange`: `re` is above 2e5. The crate does not go outside the range of the method. **Correct:** Give a value inside the range of the method, or use a method that covers your case.
  - `Error::NoValue`: The result is too large for the number type. **Correct:** Use smaller or less extreme inputs. The result must fit in the number type.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{rouse_drag_coefficient};

  let result = rouse_drag_coefficient(1000.0).unwrap();
  println!("{result}");
  ```

  ```text
  0.45886832980505143
  ```

- **Method:** It uses a published explicit curve fit.

### `swamee_ojha_drag_coefficient`

- **In plain words:** Gives the drag on a sphere with a short formula by Swamee and Ojha.

- **Call:**

  ```rust
  pub fn swamee_ojha_drag_coefficient<T: Float>(re: T) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `re` (`T`, no unit): the particle Reynolds number. Limits: It must be finite, more than 0, and at most 1.5e5.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The drag coefficient `Cd` (no unit).

- **Errors:**

  - `Error::InvalidInput`: `re` is not finite, or is 0 or less. **Correct:** Give a finite value that is inside the limit in the Inputs table.
  - `Error::OutOfRange`: `re` is above 1.5e5. The crate does not go outside the range of the method. **Correct:** Give a value inside the range of the method, or use a method that covers your case.
  - `Error::NoValue`: The result is too large for the number type. **Correct:** Use smaller or less extreme inputs. The result must fit in the number type.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{swamee_ojha_drag_coefficient};

  let result = swamee_ojha_drag_coefficient(1000.0).unwrap();
  println!("{result}");
  ```

  ```text
  0.43561437076252824
  ```

- **Method:** It uses a published explicit curve fit.

### `chitester_minimum_fluidization_reynolds`

- **In plain words:** Tells you at which flow the bed starts to float, with the fit of Chitester and others. You only need the Archimedes number.

- **Call:**

  ```rust
  pub fn chitester_minimum_fluidization_reynolds<T: Float>(
      ar: T,
  ) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `ar` (`T`, no unit): the Archimedes number. Limits: It must be finite and 0 or more.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The Reynolds number at minimum fluidization (no unit).

- **Errors:**

  - `Error::InvalidInput`: `ar` is not finite or is negative. **Correct:** Give a finite value that is inside the limit in the Inputs table.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{chitester_minimum_fluidization_reynolds};

  let result = chitester_minimum_fluidization_reynolds(1000.0).unwrap();
  println!("{result}");
  ```

  ```text
  0.8480963853849645
  ```

- **Method:** It uses a published curve fit.

### `ergun_minimum_fluidization_reynolds`

- **In plain words:** Tells you at which flow the bed starts to float, when you know the grain shape and the bed voidage.

- **Call:**

  ```rust
  pub fn ergun_minimum_fluidization_reynolds<T: Float>(
      ar: T,
      voidage: T,
      sphericity: T,
  ) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `ar` (`T`, no unit): the Archimedes number. Limits: It must be finite and 0 or more.
  - `voidage` (`T`, no unit): the empty part of the bed at that point. Limits: It must be more than 0 and less than 1.
  - `sphericity` (`T`, no unit): how close the grain is to a sphere. Limits: It must be more than 0 and at most 1.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The Reynolds number at minimum fluidization (no unit).

- **Errors:**

  - `Error::InvalidInput`: An input is not finite or is out of its limits. **Correct:** Give a finite value that is inside the limit in the Inputs table.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{ergun_minimum_fluidization_reynolds};

  let result = ergun_minimum_fluidization_reynolds(1000.0, 0.4, 0.8).unwrap();
  println!("{result}");
  ```

  ```text
  0.45193397724769696
  ```

- **Method:** It solves the Ergun balance between the weight of the bed and the pressure drop.

### `grace_minimum_fluidization_reynolds`

- **In plain words:** Tells you at which flow the bed starts to float, with the fit of Grace. You only need the Archimedes number.

- **Call:**

  ```rust
  pub fn grace_minimum_fluidization_reynolds<T: Float>(
      ar: T,
  ) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `ar` (`T`, no unit): the Archimedes number. Limits: It must be finite and 0 or more.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The Reynolds number at minimum fluidization (no unit).

- **Errors:**

  - `Error::InvalidInput`: `ar` is not finite or is negative. **Correct:** Give a finite value that is inside the limit in the Inputs table.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{grace_minimum_fluidization_reynolds};

  let result = grace_minimum_fluidization_reynolds(1000.0).unwrap();
  println!("{result}");
  ```

  ```text
  0.739935576160515
  ```

- **Method:** It uses a published curve fit.

### `wen_yu_minimum_fluidization_reynolds`

- **In plain words:** Tells you at which flow the bed starts to float, with the fit of Wen and Yu. You only need the Archimedes number.

- **Call:**

  ```rust
  pub fn wen_yu_minimum_fluidization_reynolds<T: Float>(
      ar: T,
  ) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `ar` (`T`, no unit): the Archimedes number. Limits: It must be finite and 0 or more.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The Reynolds number at minimum fluidization (no unit).

- **Errors:**

  - `Error::InvalidInput`: `ar` is not finite or is negative. **Correct:** Give a finite value that is inside the limit in the Inputs table.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{wen_yu_minimum_fluidization_reynolds};

  let result = wen_yu_minimum_fluidization_reynolds(1000.0).unwrap();
  println!("{result}");
  ```

  ```text
  0.6000000000000001
  ```

- **Method:** It uses a published curve fit.

### `expanded_bed_voidage`

- **In plain words:** Tells you how open a bed of particles becomes when fluid flows up through it at a given speed.

- **Call:**

  ```rust
  pub fn expanded_bed_voidage<T: Float>(
      velocity: T,
      v_terminal: T,
      n: T,
  ) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `velocity` (`T`, unit m/s): the upward fluid speed. Limits: It must be finite and 0 or more.
  - `v_terminal` (`T`, unit m/s): the speed of one particle alone. Limits: It must be more than 0.
  - `n` (`T`, no unit): the exponent. Limits: It must be more than 0.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The voidage (no unit).

- **Errors:**

  - `Error::InvalidInput`: An input is not finite or is out of its limits. **Correct:** Give a finite value that is inside the limit in the Inputs table.
  - `Error::NoValue`: `velocity` is above `v_terminal`. **Correct:** Use smaller or less extreme inputs. The result must fit in the number type.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{expanded_bed_voidage};

  let result = expanded_bed_voidage(0.004, 0.01, 4.65).unwrap();
  println!("{result}");
  ```

  ```text
  0.821148121131339
  ```

- **Method:** It reverses the hindered settling formula: the voidage is the speed ratio to the power 1 over `n`.

### `garside_al_dibouni_exponent`

- **In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Garside and Al-Dibouni.

- **Call:**

  ```rust
  pub fn garside_al_dibouni_exponent<T: Float>(re: T) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `re` (`T`, no unit): the particle Reynolds number. Limits: It must be finite and 0 or more.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The exponent `n` (no unit).

- **Errors:**

  - `Error::InvalidInput`: `re` is not finite or is negative. **Correct:** Give a finite value that is inside the limit in the Inputs table.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{garside_al_dibouni_exponent};

  let result = garside_al_dibouni_exponent(10.0).unwrap();
  println!("{result}");
  ```

  ```text
  4.037547921029502
  ```

- **Method:** It uses the published Garside and Al-Dibouni fit.

### `hindered_settling_velocity`

- **In plain words:** Tells you how fast a particle settles in a crowd, when you know how fast it settles alone.

- **Call:**

  ```rust
  pub fn hindered_settling_velocity<T: Float>(
      v_terminal: T,
      voidage: T,
      n: T,
  ) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `v_terminal` (`T`, unit m/s): the speed of one particle alone. Limits: It must be finite.
  - `voidage` (`T`, no unit): the part of the volume that is fluid. Limits: It must be more than 0 and at most 1.
  - `n` (`T`, no unit): the exponent from one of the exponent functions. Limits: It must be 0 or more.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The hindered speed, in m/s.

- **Errors:**

  - `Error::InvalidInput`: An input is not finite or is out of its limits. **Correct:** Give a finite value that is inside the limit in the Inputs table.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{hindered_settling_velocity};

  let result = hindered_settling_velocity(0.01, 0.6, 4.65).unwrap();
  println!("{result}");
  ```

  ```text
  0.000929829486478389
  ```

- **Method:** It multiplies the single-particle speed by the voidage to the power `n`.

### `richardson_zaki_exponent`

- **In plain words:** Gives the exponent that tells how strongly a crowd of particles slows the settling. It also counts the effect of the tube wall.

- **Call:**

  ```rust
  pub fn richardson_zaki_exponent<T: Float>(
      re: T,
      wall_ratio: T,
  ) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `re` (`T`, no unit): the particle Reynolds number. Limits: It must be finite and 0 or more.
  - `wall_ratio` (`T`, no unit): particle diameter divided by tube diameter. Limits: It must be 0 or more and less than 1.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The exponent `n` (no unit).

- **Errors:**

  - `Error::InvalidInput`: `re` or `wall_ratio` is not finite or is out of its limits. **Correct:** Give a finite value that is inside the limit in the Inputs table.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{richardson_zaki_exponent};

  let result = richardson_zaki_exponent(10.0, 0.05).unwrap();
  println!("{result}");
  ```

  ```text
  4.249656055774906
  ```

- **Method:** It uses the published Richardson and Zaki fit.

### `rowe_exponent`

- **In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Rowe.

- **Call:**

  ```rust
  pub fn rowe_exponent<T: Float>(re: T) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `re` (`T`, no unit): the particle Reynolds number. Limits: It must be finite and 0 or more.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The exponent `n` (no unit).

- **Errors:**

  - `Error::InvalidInput`: `re` is not finite or is negative. **Correct:** Give a finite value that is inside the limit in the Inputs table.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{rowe_exponent};

  let result = rowe_exponent(10.0).unwrap();
  println!("{result}");
  ```

  ```text
  3.530874905127059
  ```

- **Method:** It uses the published Rowe fit.

### `drag_coefficient`

- **In plain words:** Gives the drag coefficient with the law that you choose. Use it when the law is a setting of your program.

- **Call:**

  ```rust
  pub fn drag_coefficient<T: Float>(
      law: DragLaw<T>,
      re: T,
  ) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `law` (`DragLaw<T>`, no unit): the drag law (`DragLaw`). Some laws carry a sphericity or other shape values. Limits: none.
  - `re` (`T`, no unit): the particle Reynolds number. Limits: It must be more than 0 and in the range of the law.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The drag coefficient `Cd` (no unit).

  The enum `DragLaw<T>` chooses the law. Its unit variants are `Stokes`, `Oseen`, `SchillerNaumann`, `CliftGauvin`, `HaiderLevenspiel`, `Morrison`, `Cheng`, `KhanRichardson`, `SwameeOjha`, `Rouse`, `EngelundHansen`, `Graf`, `MikhailovFreire`, and `Almedeij`. The variants with fields are:

  - `HolzerSommerfeld`: field `sphericity` (`T`). Surface of the equal-volume sphere divided by the particle surface, in (0, 1].
  - `HolzerSommerfeld`: field `crosswise_sphericity` (`T`). Cross section of the equal-volume sphere divided by the projected area, in (0, 1].
  - `TranCong`: field `diameter_ratio` (`T`). Area diameter divided by the equal-volume diameter. Finite and positive.
  - `TranCong`: field `circularity` (`T`). Circularity, in (0, 1].
  - `HaiderLevenspielShape`: field `sphericity` (`T`). Surface of the equal-volume sphere divided by the particle surface.
  - `Ganser`: field `sphericity` (`T`). Surface of the equal-volume sphere divided by the particle surface.

- **Errors:**

  - `Error::InvalidInput`: An input is not valid for the law. **Correct:** Give a finite value that is inside the limit in the Inputs table.
  - `Error::OutOfRange`: An input is outside the range of the law. **Correct:** Give a value inside the range of the method, or use a method that covers your case.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{DragLaw, drag_coefficient};

  let result = drag_coefficient(DragLaw::SchillerNaumann, 100.0).unwrap();
  println!("{result}");
  ```

  ```text
  1.091731091094873
  ```

- **Method:** It calls the function of the law that you choose.

### `settling_velocity`

- **In plain words:** Tells you how fast a particle falls at a steady speed, with the drag law that you choose.

- **Call:**

  ```rust
  pub fn settling_velocity<T: Float>(
      law: DragLaw<T>,
      diameter: T,
      rho_particle: T,
      rho_fluid: T,
      mu: T,
      g: T,
  ) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `law` (`DragLaw<T>`, no unit): the drag law (`DragLaw`). Limits: Some laws carry a sphericity or other shape values. The type lists the laws that this function accepts.
  - `diameter` (`T`, unit m): particle diameter. Limits: It must be more than 0.
  - `rho_particle` (`T`, unit kg/m^3): particle density. Limits: It must be more than 0.
  - `rho_fluid` (`T`, unit kg/m^3): fluid density. Limits: It must be more than 0.
  - `mu` (`T`, unit Pa s): fluid viscosity. Limits: It must be more than 0.
  - `g` (`T`, unit m/s^2): gravity. Limits: It must be more than 0.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The steady speed, in m/s.

- **Errors:**

  - `Error::InvalidInput`: An input is not valid. **Correct:** Give a finite value that is inside the limit in the Inputs table.
  - `Error::OutOfRange`: The answer is outside the range of the law. **Correct:** Give a value inside the range of the method, or use a method that covers your case.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{DragLaw, settling_velocity};

  let result = settling_velocity(DragLaw::SchillerNaumann, 1e-4, 2650.0, 1000.0, 1e-3, 9.80665).unwrap();
  println!("{result}");
  ```

  ```text
  0.007967111493586062
  ```

- **Method:** It runs the terminal velocity solver with the drag function of the law.

### `archimedes_number`

- **In plain words:** Tells you how strongly gravity drives a particle through a fluid, compared with the drag of the fluid. You need it to find the terminal speed.

- **Call:**

  ```rust
  pub fn archimedes_number<T: Float>(
      diameter: T,
      rho_particle: T,
      rho_fluid: T,
      mu: T,
      g: T,
  ) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `diameter` (`T`, unit m): particle diameter. Limits: It must be more than 0.
  - `rho_particle` (`T`, unit kg/m^3): particle density. Limits: It must be more than 0.
  - `rho_fluid` (`T`, unit kg/m^3): fluid density. Limits: It must be more than 0.
  - `mu` (`T`, unit Pa s): fluid viscosity. Limits: It must be more than 0.
  - `g` (`T`, unit m/s^2): gravity. Limits: It must be more than 0.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The Archimedes number `Ar` (no unit).

- **Errors:**

  - `Error::InvalidInput`: An input is not finite, or is 0 or less. **Correct:** Give a finite value that is inside the limit in the Inputs table.
  - `Error::NoValue`: The result is too large for the number type. **Correct:** Use smaller or less extreme inputs. The result must fit in the number type.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{archimedes_number};

  let result = archimedes_number(1e-4, 2650.0, 1000.0, 1e-3, 9.80665).unwrap();
  println!("{result}");
  ```

  ```text
  16.1809725
  ```

- **Method:** It combines the density difference, gravity, diameter and viscosity in one number.

### `packed_bed_reynolds_number`

- **In plain words:** Tells you if the flow between the grains of a packed bed is smooth or turbulent. Use it for a bed of particles, not for one particle.

- **Call:**

  ```rust
  pub fn packed_bed_reynolds_number<T: Float>(
      velocity: T,
      diameter: T,
      rho_fluid: T,
      mu: T,
      voidage: T,
  ) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `velocity` (`T`, unit m/s): speed of the fluid if the bed were empty. Limits: It must be finite.
  - `diameter` (`T`, unit m): grain diameter. Limits: It must be more than 0.
  - `rho_fluid` (`T`, unit kg/m^3): fluid density. Limits: It must be more than 0.
  - `mu` (`T`, unit Pa s): fluid viscosity. Limits: It must be more than 0.
  - `voidage` (`T`, no unit): the part of the bed volume that is empty. Limits: It must be more than 0 and less than 1.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The bed Reynolds number `Re'` (no unit).

- **Errors:**

  - `Error::InvalidInput`: An input is not finite, or a positive input is 0 or less. **Correct:** Give a finite value that is inside the limit in the Inputs table.
  - `Error::InvalidInput`: `voidage` is 0 or less, or 1 or more. **Correct:** Give a finite value that is inside the limit in the Inputs table.
  - `Error::NoValue`: The result is too large for the number type. **Correct:** Use smaller or less extreme inputs. The result must fit in the number type.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{packed_bed_reynolds_number};

  let result = packed_bed_reynolds_number(0.01, 1e-3, 1000.0, 1e-3, 0.4).unwrap();
  println!("{result}");
  ```

  ```text
  16.666666666666668
  ```

- **Method:** It takes the particle Reynolds number and divides it by one minus the voidage.

### `particle_reynolds_number`

- **In plain words:** Tells you if the flow around a moving particle is smooth or turbulent. You need it before you pick a drag law.

- **Call:**

  ```rust
  pub fn particle_reynolds_number<T: Float>(
      velocity: T,
      diameter: T,
      rho_fluid: T,
      mu: T,
  ) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `velocity` (`T`, unit m/s): speed of the particle against the fluid. Limits: It must be finite.
  - `diameter` (`T`, unit m): particle diameter. Limits: It must be more than 0.
  - `rho_fluid` (`T`, unit kg/m^3): fluid density. Limits: It must be more than 0.
  - `mu` (`T`, unit Pa s): fluid viscosity. Limits: It must be more than 0.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The Reynolds number `Re` (no unit).

- **Errors:**

  - `Error::InvalidInput`: An input is not finite, or a positive input is 0 or less. **Correct:** Give a finite value that is inside the limit in the Inputs table.
  - `Error::NoValue`: The result is too large for the number type. **Correct:** Use smaller or less extreme inputs. The result must fit in the number type.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{particle_reynolds_number};

  let result = particle_reynolds_number(0.01, 1e-3, 1000.0, 1e-3).unwrap();
  println!("{result}");
  ```

  ```text
  10
  ```

- **Method:** It multiplies density, speed and diameter, and divides by the viscosity.

### `ergun_pressure_gradient`

- **In plain words:** Tells you how much pressure you lose for each metre of a packed bed. Use it to size a pump or a column.

- **Call:**

  ```rust
  pub fn ergun_pressure_gradient<T: Float>(
      diameter: T,
      voidage: T,
      velocity: T,
      rho_fluid: T,
      mu: T,
  ) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `diameter` (`T`, unit m): grain diameter. Limits: It must be more than 0.
  - `voidage` (`T`, no unit): the part of the bed volume that is empty. Limits: It must be more than 0 and less than 1.
  - `velocity` (`T`, unit m/s): speed of the fluid if the bed were empty. Limits: It must be 0 or more.
  - `rho_fluid` (`T`, unit kg/m^3): fluid density. Limits: It must be more than 0.
  - `mu` (`T`, unit Pa s): fluid viscosity. Limits: It must be more than 0.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The pressure drop for each metre of bed, in Pa/m.

- **Errors:**

  - `Error::InvalidInput`: An input is not finite or is out of its limits. **Correct:** Give a finite value that is inside the limit in the Inputs table.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{ergun_pressure_gradient};

  let result = ergun_pressure_gradient(1e-3, 0.4, 0.01, 1000.0, 1e-3).unwrap();
  println!("{result}");
  ```

  ```text
  10078.124999999998
  ```

- **Method:** It adds a viscous term and an inertial term (the Ergun equation).

### `ergun_superficial_velocity`

- **In plain words:** Tells you how fast the fluid can flow through a packed bed for a pressure loss that you allow.

- **Call:**

  ```rust
  pub fn ergun_superficial_velocity<T: Float>(
      diameter: T,
      voidage: T,
      gradient: T,
      rho_fluid: T,
      mu: T,
  ) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `diameter` (`T`, unit m): grain diameter. Limits: It must be more than 0.
  - `voidage` (`T`, no unit): the part of the bed volume that is empty. Limits: It must be more than 0 and less than 1.
  - `gradient` (`T`, unit Pa/m): the allowed pressure drop for each metre. Limits: It must be 0 or more.
  - `rho_fluid` (`T`, unit kg/m^3): fluid density. Limits: It must be more than 0.
  - `mu` (`T`, unit Pa s): fluid viscosity. Limits: It must be more than 0.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The speed of the fluid if the bed were empty, in m/s.

- **Errors:**

  - `Error::InvalidInput`: An input is not finite or is out of its limits. **Correct:** Give a finite value that is inside the limit in the Inputs table.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{ergun_superficial_velocity};

  let result = ergun_superficial_velocity(1e-3, 0.4, 1000.0, 1000.0, 1e-3).unwrap();
  println!("{result}");
  ```

  ```text
  0.0011590629930916256
  ```

- **Method:** It solves the Ergun equation for the speed.

### `kozeny_carman_pressure_gradient`

- **In plain words:** Tells you the pressure loss for each metre of a packed bed when the flow is slow.

- **Call:**

  ```rust
  pub fn kozeny_carman_pressure_gradient<T: Float>(
      diameter: T,
      voidage: T,
      velocity: T,
      rho_fluid: T,
      mu: T,
  ) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `diameter` (`T`, unit m): grain diameter. Limits: It must be more than 0.
  - `voidage` (`T`, no unit): the part of the bed volume that is empty. Limits: It must be more than 0 and less than 1.
  - `velocity` (`T`, unit m/s): speed of the fluid if the bed were empty. Limits: It must be 0 or more.
  - `rho_fluid` (`T`, unit kg/m^3): fluid density. Limits: It must be more than 0.
  - `mu` (`T`, unit Pa s): fluid viscosity. Limits: It must be more than 0.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The pressure drop for each metre of bed, in Pa/m.

- **Errors:**

  - `Error::InvalidInput`: An input is not finite or is out of its limits. **Correct:** Give a finite value that is inside the limit in the Inputs table.
  - The bed Reynolds number is above 10 (`OutOfRange`, named `velocity`). **Correct:** Read the error that your drag function gave and correct that input.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{kozeny_carman_pressure_gradient};

  let result = kozeny_carman_pressure_gradient(1e-3, 0.4, 0.003, 1000.0, 1e-3).unwrap();
  println!("{result}");
  ```

  ```text
  3037.499999999999
  ```

- **Method:** It uses the Kozeny-Carman equation, which holds for slow flow.

### `kta_pressure_gradient`

- **In plain words:** Tells you the pressure loss for each metre of a packed bed, with the KTA rule. Use it for beds with a voidage in a narrow band.

- **Call:**

  ```rust
  pub fn kta_pressure_gradient<T: Float>(
      diameter: T,
      voidage: T,
      velocity: T,
      rho_fluid: T,
      mu: T,
  ) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `diameter` (`T`, unit m): grain diameter. Limits: It must be more than 0.
  - `voidage` (`T`, no unit): the part of the bed volume that is empty. Limits: It must be more than 0 and less than 1.
  - `velocity` (`T`, unit m/s): speed of the fluid if the bed were empty. Limits: It must be 0 or more.
  - `rho_fluid` (`T`, unit kg/m^3): fluid density. Limits: It must be more than 0.
  - `mu` (`T`, unit Pa s): fluid viscosity. Limits: It must be more than 0.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The pressure drop for each metre of bed, in Pa/m.

- **Errors:**

  - `Error::InvalidInput`: An input is not finite or is out of its limits. **Correct:** Give a finite value that is inside the limit in the Inputs table.
  - `Error::OutOfRange`: `voidage` is below 0.36 or above 0.42. **Correct:** Give a value inside the range of the method, or use a method that covers your case.
  - The bed Reynolds number is outside 1 to 1e5 (`OutOfRange`, named `velocity`). **Correct:** Read the error that your drag function gave and correct that input.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{kta_pressure_gradient};

  let result = kta_pressure_gradient(1e-3, 0.4, 0.05, 1000.0, 1e-3).unwrap();
  println!("{result}");
  ```

  ```text
  90180.46167145393
  ```

- **Method:** It uses the KTA correlation.

### `stokes_terminal_velocity`

- **In plain words:** Tells you how fast a small particle falls in a thick fluid. It is the quick closed formula for slow flow.

- **Call:**

  ```rust
  pub fn stokes_terminal_velocity<T: Float>(
      diameter: T,
      rho_particle: T,
      rho_fluid: T,
      mu: T,
      g: T,
  ) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `diameter` (`T`, unit m): particle diameter. Limits: It must be more than 0.
  - `rho_particle` (`T`, unit kg/m^3): particle density. Limits: It must be more than 0.
  - `rho_fluid` (`T`, unit kg/m^3): fluid density. Limits: It must be more than 0.
  - `mu` (`T`, unit Pa s): fluid viscosity. Limits: It must be more than 0.
  - `g` (`T`, unit m/s^2): gravity. Limits: It must be more than 0.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The steady speed, in m/s.

- **Errors:**

  - `Error::InvalidInput`: An input is not finite, or is 0 or less. **Correct:** Give a finite value that is inside the limit in the Inputs table.
  - The particle Reynolds number of the answer is above 1 (`OutOfRange`, named `diameter`). **Correct:** Read the error that your drag function gave and correct that input.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{stokes_terminal_velocity};

  let result = stokes_terminal_velocity(5e-5, 2650.0, 1000.0, 1e-3, 9.80665).unwrap();
  println!("{result}");
  ```

  ```text
  0.0022473572916666667
  ```

- **Method:** It uses the Stokes formula: gravity times diameter squared times the density difference, divided by 18 times the viscosity.

### `terminal_reynolds_number`

- **In plain words:** Finds the Reynolds number of a particle that falls at its steady speed. Use it when you pick the drag law yourself.

- **Call:**

  ```rust
  pub fn terminal_reynolds_number<T: Float, F: Fn(T) -> Result<T, Error>>(
      ar: T,
      re_max: T,
      drag: F,
  ) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `ar` (`T`, no unit): the Archimedes number. Limits: It must be finite and 0 or more.
  - `re_max` (`T`, no unit): the largest Reynolds number that your drag law accepts. Limits: It must be finite and more than 0.
  - `drag` (`F` (closure `Fn(T) -> Result<T, Error>`), no unit): your drag function. It takes `Re` and gives `Cd`, or an error. Limits: none.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The Reynolds number at the steady speed (no unit).

- **Errors:**

  - `Error::InvalidInput`: `ar` or `re_max` is not valid. **Correct:** Give a finite value that is inside the limit in the Inputs table.
  - `Error::OutOfRange`: The answer is above `re_max`. **Correct:** Give a value inside the range of the method, or use a method that covers your case.
  - Your drag function gives an error. The function passes that error on. **Correct:** Read the error that your drag function gave and correct that input.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{schiller_naumann_drag_coefficient, terminal_reynolds_number};

  let result = terminal_reynolds_number(1000.0, 1000.0, |re| schiller_naumann_drag_coefficient(re)).unwrap();
  println!("{result}");
  ```

  ```text
  23.87750136974763
  ```

- **Method:** It solves the balance of gravity and drag by bracketing and bisection.

### `terminal_velocity`

- **In plain words:** Tells you how fast a particle falls at a steady speed in a fluid, with the drag law that you give. Use it for sand in water, dust in air and similar jobs.

- **Call:**

  ```rust
  pub fn terminal_velocity<T: Float, F: Fn(T) -> Result<T, Error>>(
      diameter: T,
      rho_particle: T,
      rho_fluid: T,
      mu: T,
      g: T,
      re_max: T,
      drag: F,
  ) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `diameter` (`T`, unit m): particle diameter. Limits: It must be more than 0.
  - `rho_particle` (`T`, unit kg/m^3): particle density. Limits: It must be more than 0.
  - `rho_fluid` (`T`, unit kg/m^3): fluid density. Limits: It must be more than 0.
  - `mu` (`T`, unit Pa s): fluid viscosity. Limits: It must be more than 0.
  - `g` (`T`, unit m/s^2): gravity. Limits: It must be more than 0.
  - `re_max` (`T`, no unit): the largest Reynolds number that your drag law accepts. Limits: It must be more than 0.
  - `drag` (`F` (closure `Fn(T) -> Result<T, Error>`), no unit): your drag function. It takes `Re` and gives `Cd`, or an error. Limits: none.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The steady speed, in m/s.

- **Errors:**

  - `Error::InvalidInput`: An input is not finite, or is 0 or less. **Correct:** Give a finite value that is inside the limit in the Inputs table.
  - `Error::OutOfRange`: The answer is above `re_max`. **Correct:** Give a value inside the range of the method, or use a method that covers your case.
  - Your drag function gives an error. The function passes that error on. **Correct:** Read the error that your drag function gave and correct that input.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{schiller_naumann_drag_coefficient, terminal_velocity};

  let result = terminal_velocity(1e-4, 2650.0, 1000.0, 1e-3, 9.80665, 1000.0, |re| schiller_naumann_drag_coefficient(re)).unwrap();
  println!("{result}");
  ```

  ```text
  0.007967111493586062
  ```

- **Method:** It finds the Reynolds number from the force balance, then turns it into a speed.

### `stokes_relaxation_time`

- **In plain words:** Tells you how long a particle needs to adjust to a new fluid speed. A short time means that it follows the fluid fast.

- **Call:**

  ```rust
  pub fn stokes_relaxation_time<T: Float>(
      diameter: T,
      rho_particle: T,
      mu: T,
  ) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `diameter` (`T`, unit m): particle diameter. Limits: It must be more than 0.
  - `rho_particle` (`T`, unit kg/m^3): particle density. Limits: It must be more than 0.
  - `mu` (`T`, unit Pa s): fluid viscosity. Limits: It must be more than 0.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The relaxation time `tau`, in s.

- **Errors:**

  - `Error::InvalidInput`: An input is not finite, or is 0 or less. **Correct:** Give a finite value that is inside the limit in the Inputs table.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{stokes_relaxation_time};

  let result = stokes_relaxation_time(1e-4, 2650.0, 1e-3).unwrap();
  println!("{result}");
  ```

  ```text
  0.0014722222222222224
  ```

- **Method:** It uses the Stokes formula: density times diameter squared, divided by 18 times the viscosity.

### `stokes_transient_distance`

- **In plain words:** Tells you how far a particle has moved some time after it starts to fall or to slow down.

- **Call:**

  ```rust
  pub fn stokes_transient_distance<T: Float>(
      time: T,
      tau: T,
      v0: T,
      v_terminal: T,
  ) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `time` (`T`, unit s): time since the start. Limits: It must be 0 or more.
  - `tau` (`T`, unit s): the relaxation time. Limits: It must be more than 0.
  - `v0` (`T`, unit m/s): the speed at the start. Limits: It must be finite.
  - `v_terminal` (`T`, unit m/s): the steady speed. Limits: It must be finite.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The distance moved, in m.

- **Errors:**

  - `Error::InvalidInput`: An input is not finite, `time` is negative, or `tau` is 0 or less. **Correct:** Give a finite value that is inside the limit in the Inputs table.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{stokes_transient_distance};

  let result = stokes_transient_distance(0.01, 0.0147, 0.0, 0.0090).unwrap();
  println!("{result}");
  ```

  ```text
  0.00002470719235940664
  ```

- **Method:** It adds up the speed over time in closed form.

### `stokes_transient_velocity`

- **In plain words:** Tells you how fast a particle moves some time after it starts to fall or to slow down.

- **Call:**

  ```rust
  pub fn stokes_transient_velocity<T: Float>(
      time: T,
      tau: T,
      v0: T,
      v_terminal: T,
  ) -> Result<T, Error>
  ```

  This function works with `f32` and with `f64`. Use one of them for all values of one call.

- **Inputs:**

  - `time` (`T`, unit s): time since the start. Limits: It must be 0 or more.
  - `tau` (`T`, unit s): the relaxation time. Limits: It must be more than 0.
  - `v0` (`T`, unit m/s): the speed at the start. Limits: It must be finite.
  - `v_terminal` (`T`, unit m/s): the steady speed. Limits: It must be finite.

- **Result:** `Result<T, Error>`. On success, `T` is the value. The speed at `time`, in m/s.

- **Errors:**

  - `Error::InvalidInput`: An input is not finite, `time` is negative, or `tau` is 0 or less. **Correct:** Give a finite value that is inside the limit in the Inputs table.

- **Example:**

  ```rust
  use ricemath_fluid_particles::{stokes_transient_velocity};

  let result = stokes_transient_velocity(0.01, 0.0147, 0.0, 0.0090).unwrap();
  println!("{result}");
  ```

  ```text
  0.004441687594598187
  ```

- **Method:** The speed moves from `v0` to `v_terminal` with an exponential decay.

### Measured dispatch and history

The Rust modules also provide `law::drag_coefficient_u` (dimensionless),
`law::settling_velocity_u` (m/s) and `particle_motion::basset_history_force_u`
(N) for independent measured inputs, including shape fields and history samples.
Examples and input rules are in their Rust API documentation.

## Errors

Each function returns `Result<T, Error>`. All inputs must be finite.

- `Error::InvalidInput { name, reason }`: an input is not finite, a positive input is zero or negative, or voidage or sphericity is outside its bound. `name` is the name of the input and `reason` says what is wrong.
- `Error::OutOfRange { name, reason }`: the input is outside the stated range of the correlation. The crate never extrapolates.
- `Error::NoValue { reason }`: no value exists, or the result overflows the type.
- `Error::NoConvergence { reason }`: an inverse solve did not converge.

## Number types

All functions are generic over `f32` and `f64` (the trait `Float`). The same call gives the same answer in both types, with the precision of the type:

The plain `name` form takes `f64`; `name_f32` takes `f32` and rounds once. `name_u` takes measured numbers. `name_ratio` takes integers and exact ratios. An exact ratio result stays exact; other ratio results round once. A 64-bit integer that `f64` cannot hold returns an error instead of rounding. The full list is in `docs/number-forms.tsv`.

For example, `stokes_drag_coefficient(0.5_f64)` gives `Ok(48.0)`, `stokes_drag_coefficient_f32(0.5_f32)` gives `Ok(48.0)`, `stokes_drag_coefficient_u(Measured::new(0.5_f64, 0.001))` gives a measured result near `48.0`, and `stokes_drag_coefficient_ratio((1, 2))` gives `48/1`.

```rust
use ricemath_fluid_particles::stokes_drag_coefficient;

let single = stokes_drag_coefficient(0.25_f32);
let double = stokes_drag_coefficient(0.25_f64);
println!("{single:?} {double:?}");
assert_eq!(single, Ok(96.0_f32));
assert_eq!(double, Ok(96.0_f64));
```

```text
Ok(96.0) Ok(96.0)
```

## Accuracy

The file [docs/validation-report.json](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/validation-report.json) has 86 rows: 43 functions, each for `f64` and `f32`.
It checks 4684 test rows. Of these, 1351 rows are error cases.
3027 rows were compared with independent values: the Python package `fluids`, or numpy and scipy in float64.
The other rows were compared with mpmath at 70 digits.
For each function, the report gives the largest error in units of `eps * scale`. (`eps` is the smallest step of the number type.)
The largest value over all rows is 39.34 (`khan_richardson_drag_coefficient`, `f64`).
The coefficients of some correlations come from the commonly quoted forms.
They are not yet checked against their papers.

## Sources

Each function uses a published method. The sections above name each method.
The crate has no code from other libraries. It is written from the mathematical relations.
Sources cited: Stokes (1851); Oseen (1910); Schiller and Naumann (1933); Rouse (1938); Clift and Gauvin; Haider and Levenspiel (1989); Ganser (1993); Cheng (2009); Khan and Richardson (1987); Swamee and Ojha (1991); Morrison (2013); Richardson and Zaki (1954); Garside and Al-Dibouni (1977); Rowe (1987); Ergun (1952); Kozeny (1927) and Carman (1937); KTA 3102.3 (1981); Wen and Yu (1966); Chitester and others (1984); Grace (1982).
No source text was read for these methods. The table in [PROVENANCE.md](https://github.com/ricemath/ricemath-fluid-particles/blob/main/PROVENANCE.md) shows, for each source, what it is used for and its "Read" column.
Independent values come from `fluids` (MIT), numpy and scipy (BSD-3-Clause). The details are in PROVENANCE.md.

## Numbers with an uncertainty

If an input is a measurement, you can give it a standard deviation and get one for the result. The plain call stays as it is.

```rust
use ricemath_fluid_particles::{drag_basic::stokes_drag_coefficient_u, stokes_drag_coefficient, uncertain::Measured};

let plain = stokes_drag_coefficient(0.5_f64).unwrap();
let measured = stokes_drag_coefficient_u(Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
println!("{plain} | {measured}");
```

```text
48 | 48 +/- 0.96
```

The measured-value types (`Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable`, `Field`) are the shared types of the ricemath libraries (`ricemath_core::measured`, alias `num_core`), so a measured value can move from one ricemath library to another.

Read more in [the guide](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-particles/blob/main/CHANGELOG.md).

### 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- New batch functions: `stokes_drag_coefficient_batch`, `oseen_drag_coefficient_batch`, `rouse_drag_coefficient_batch` and `batch_kernel`. Each result has the same bits as the function for one value.
- `fluidization::wen_yu_voidage_inertial`: a very small sphericity now gives `OutOfRange`, not `NoValue`.

### 0.1.1 (2026-12-08)

- The crate `ricemath-fluid-particles` 0.1.1 is on crates.io.
- The functions are the same as in 0.1.0.

### 0.1.0 (2026-12-08)

- First release of the crate on crates.io.
- It has 36 functions. They work with `f32` and with `f64`.
- A function outside the range of its method returns an error. The crate never extrapolates.
- The crate works without the Rust standard library (`no_std`), does not allocate memory, and gives the same bits on every platform.
- [docs/validation-report.json](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/validation-report.json) gives the largest error of each function and number type.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-fluid-particles/issues).

Licence: MIT OR Apache-2.0.

## Rust batch functions

### `stokes_drag_coefficient_batch`

- **In plain words:** Calculates Stokes drag for many Reynolds numbers in one call.
- **Call:** `stokes_drag_coefficient_batch(re, out)`.
- **Inputs:** Dimensionless Reynolds numbers in `(0, 1]` and an equally long output slice.
- **Result:** `Ok(())`; each lane holds its scalar result.
- **Errors:** `BatchError::LengthMismatch` writes nothing. Each lane can hold the scalar law's errors.
- **Example:** `let mut out = [Ok(0.0)]; stokes_drag_coefficient_batch(&[0.5_f64], &mut out)?;`.
- **Method:** Calls the scalar law in chunks of at most 64; bits and errors stay the same.

### `oseen_drag_coefficient_batch`

- **In plain words:** Calculates Oseen drag for many Reynolds numbers in one call.
- **Call:** `oseen_drag_coefficient_batch(re, out)`.
- **Inputs:** Dimensionless Reynolds numbers in `(0, 5]` and an equally long output slice.
- **Result:** `Ok(())`; each lane holds its scalar result.
- **Errors:** `BatchError::LengthMismatch` writes nothing. Each lane can hold the scalar law's errors.
- **Example:** `let mut out = [Ok(0.0)]; oseen_drag_coefficient_batch(&[0.5_f64], &mut out)?;`.
- **Method:** Calls the scalar law in chunks of at most 64; bits and errors stay the same.

### `rouse_drag_coefficient_batch`

- **In plain words:** Calculates Rouse drag for many Reynolds numbers in one call.
- **Call:** `rouse_drag_coefficient_batch(re, out)`.
- **Inputs:** Dimensionless Reynolds numbers in `(0, 200000]` and an equally long output slice.
- **Result:** `Ok(())`; each lane holds its scalar result.
- **Errors:** `BatchError::LengthMismatch` writes nothing. Each lane can hold the scalar law's errors.
- **Example:** `let mut out = [Ok(0.0)]; rouse_drag_coefficient_batch(&[0.5_f64], &mut out)?;`.
- **Method:** Calls the scalar law in chunks of at most 64; bits and errors stay the same.

### `batch_kernel`

- **In plain words:** Tells you which implementation the batch functions use.
- **Call:** `batch_kernel()`.
- **Inputs:** None.
- **Result:** `"scalar"` when the `simd` feature is off or no supported SIMD kernel is active; `"avx2"` with active SIMD on x86-64, or `"neon"` with active SIMD on AArch64.
- **Errors:** None.
- **Example:** `assert!(["scalar", "avx2", "neon"].contains(&batch_kernel()));`.
- **Method:** Returns `"scalar"` unless the optional `simd` feature selects an active kernel: `"avx2"` on x86-64 or `"neon"` on AArch64.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
