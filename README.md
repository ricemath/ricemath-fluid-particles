# ricemath-fluid-particles

This Rust crate calculates how particles move through a fluid and how a fluid flows through a bed of particles.
It gives the drag coefficient of spheres and of non-spherical particles (Stokes, Schiller-Naumann, Clift-Gauvin, Haider-Levenspiel, Ganser).
It also gives terminal settling velocity, hindered settling (Richardson-Zaki), packed-bed pressure gradient (Ergun, KTA, Kozeny-Carman) and minimum fluidization (Wen-Yu, Grace).
It is for engineers and scientists who need these published correlations in Rust code.

- `no_std` when you disable the default feature `std`.
- No allocation.
- No `unsafe` code.
- Generic over `f32` and `f64`.
- Same bits on every platform: all transcendental math goes through `libm`.
- No extrapolation: a correlation outside its stated range returns an error.

## Install

```sh
cargo add ricemath-fluid-particles
```

Or add this line to the `[dependencies]` section of `Cargo.toml`:

```toml
ricemath-fluid-particles = "0.1"
```

For `no_std`, set `default-features = false` on the dependency.

## Example

This example calculates the settling velocity of a sand grain in water.
The crate has no fixed units. Use one consistent set of units for the inputs of one call (here SI).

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
assert!(v > 0.0 && v < 0.02);
```

## What you can calculate

- [Drag coefficient of a sphere from the Reynolds number](docs/guide/drag-coefficient-of-a-sphere.md)
- [Drag coefficient of a non-spherical particle from its sphericity](docs/guide/drag-coefficient-of-a-non-spherical-particle.md)
- [Terminal settling velocity of a particle in a fluid](docs/guide/terminal-settling-velocity.md)
- [Transient settling under Stokes drag (relaxation time, velocity and distance)](docs/guide/transient-settling-under-stokes-drag.md)
- [Hindered settling and bed expansion (Richardson-Zaki, Garside-Al-Dibouni, Rowe)](docs/guide/hindered-settling-and-bed-expansion.md)
- [Pressure drop of a packed bed (Ergun, KTA, Kozeny-Carman)](docs/guide/packed-bed-pressure-drop.md)
- [Minimum fluidization Reynolds number](docs/guide/minimum-fluidization-reynolds-number.md)

## Function index

The table shows each public function at the crate root.
Reynolds numbers, the Archimedes number, drag coefficients, voidage, sphericity and exponents have no unit.
The table shows SI units. The range notes come from `spec/*.yaml`.
The validation report gives the errors of each function.

| Function | Returns | Main inputs | Note |
|---|---|---|---|
| `particle_reynolds_number` | Re (no unit) | velocity m/s, diameter m, rho_fluid kg/m^3, mu Pa s | Particle Reynolds number; range: Finite velocity; d, rho_f, mu > 0 |
| `packed_bed_reynolds_number` | Re' (no unit) | velocity m/s, diameter m, rho_fluid kg/m^3, mu Pa s, voidage | Packed-bed Reynolds number; range: Finite velocity; d, rho_f, mu > 0; 0 < voidage < 1 |
| `archimedes_number` | Ar (no unit) | diameter m, rho_particle and rho_fluid kg/m^3, mu Pa s, g m/s^2 | Archimedes number; range: d, rho_p, rho_f, mu, g > 0 |
| `stokes_drag_coefficient` | Cd (no unit) | Re | Stokes sphere drag coefficient; range: 0 < Re <= 1 |
| `oseen_drag_coefficient` | Cd (no unit) | Re | Oseen sphere drag coefficient; range: 0 < Re <= 5 |
| `schiller_naumann_drag_coefficient` | Cd (no unit) | Re | Schiller-Naumann sphere drag coefficient; range: 0 < Re <= 1000 |
| `clift_gauvin_drag_coefficient` | Cd (no unit) | Re | Clift-Gauvin sphere drag coefficient; range: 0 < Re <= 3e5 |
| `haider_levenspiel_drag_coefficient` | Cd (no unit) | Re | Haider-Levenspiel sphere drag coefficient; range: 0 < Re <= 2.6e5 |
| `morrison_drag_coefficient` | Cd (no unit) | Re | Morrison sphere drag coefficient; range: 0 < Re <= 1e6 |
| `cheng_drag_coefficient` | Cd (no unit) | Re | Cheng sphere drag coefficient; range: 0 < Re <= 2e5 |
| `khan_richardson_drag_coefficient` | Cd (no unit) | Re | Khan-Richardson sphere drag coefficient; range: 0 < Re <= 1e5 |
| `swamee_ojha_drag_coefficient` | Cd (no unit) | Re | Swamee-Ojha sphere drag coefficient; range: 0 < Re <= 1.5e5 |
| `rouse_drag_coefficient` | Cd (no unit) | Re | Rouse sphere drag coefficient; range: 0 < Re <= 2e5 |
| `haider_levenspiel_shape_drag_coefficient` | Cd (no unit) | Re, sphericity | Haider-Levenspiel non-spherical drag coefficient; range: 0 < Re <= 2.6e5; 0.026 <= sphericity <= 1 |
| `ganser_drag_coefficient` | Cd (no unit) | Re, sphericity | Ganser isometric-particle drag coefficient; range: 0 < Re <= 1e5; 0.1 <= sphericity <= 1 |
| `terminal_reynolds_number` | Re at terminal velocity (no unit) | Ar, re_max, a drag closure | Terminal Reynolds number from force balance; range: Ar >= 0; re_max > 0; root <= re_max |
| `terminal_velocity` | velocity (m/s in SI) | diameter m, rho_particle, rho_fluid kg/m^3, mu Pa s, g m/s^2, re_max, a drag closure | Terminal velocity with any drag law; range: Positive physical inputs; root <= re_max; drag errors pass through |
| `stokes_terminal_velocity` | velocity (m/s in SI) | diameter m, rho_particle, rho_fluid kg/m^3, mu Pa s, g m/s^2 | Stokes terminal velocity in closed form; range: Positive physical inputs; resulting Re <= 1 |
| `stokes_relaxation_time` | time (s in SI) | diameter m, rho_particle kg/m^3, mu Pa s | Stokes relaxation time; range: d, rho_p, mu > 0 |
| `stokes_transient_velocity` | velocity (m/s) | time s, tau s, v0 m/s, v_terminal m/s | Velocity after a time under Stokes drag; range: time >= 0; tau > 0; finite v0, v_terminal |
| `stokes_transient_distance` | distance (m) | time s, tau s, v0 m/s, v_terminal m/s | Distance after a time under Stokes drag; range: time >= 0; tau > 0; finite v0, v_terminal |
| `richardson_zaki_exponent` | exponent n (no unit) | Re, wall_ratio | Richardson-Zaki hindered-settling exponent; range: Re >= 0; 0 <= wall_ratio < 1 |
| `garside_al_dibouni_exponent` | exponent n (no unit) | Re | Garside-Al-Dibouni hindered-settling exponent; range: Re >= 0 |
| `rowe_exponent` | exponent n (no unit) | Re | Rowe hindered-settling exponent; range: Re >= 0 |
| `hindered_settling_velocity` | velocity (m/s) | v_terminal m/s, voidage, n | Hindered settling velocity, v_terminal voidage^n; range: 0 < voidage <= 1; n >= 0; finite v_terminal |
| `expanded_bed_voidage` | voidage (no unit) | velocity m/s, v_terminal m/s, n | Expanded-bed voidage from the inverse settling relation; range: 0 <= velocity <= v_terminal; v_terminal, n > 0 |
| `ergun_pressure_gradient` | pressure gradient (Pa/m) | diameter m, voidage, velocity m/s, rho_fluid kg/m^3, mu Pa s | Ergun packed-bed pressure gradient; range: d, rho_f, mu > 0; 0 < voidage < 1; velocity >= 0 |
| `kta_pressure_gradient` | pressure gradient (Pa/m) | diameter m, voidage, velocity m/s, rho_fluid kg/m^3, mu Pa s | KTA packed-bed pressure gradient; range: Positive physical inputs; 0.36 <= voidage <= 0.42; 1 <= Re′ <= 1e5 |
| `kozeny_carman_pressure_gradient` | pressure gradient (Pa/m) | diameter m, voidage, velocity m/s, rho_fluid kg/m^3, mu Pa s | Kozeny-Carman packed-bed pressure gradient; range: Positive physical inputs; 0 < voidage < 1; velocity >= 0; Re′ <= 10 |
| `ergun_superficial_velocity` | superficial velocity (m/s) | diameter m, voidage, gradient Pa/m, rho_fluid kg/m^3, mu Pa s | Superficial velocity from the Ergun gradient; range: d, rho_f, mu > 0; 0 < voidage < 1; gradient >= 0 |
| `ergun_minimum_fluidization_reynolds` | Re at minimum fluidization (no unit) | Ar, voidage, sphericity | Minimum-fluidization Reynolds number from Ergun balance; range: Ar >= 0; 0 < voidage < 1; 0 < sphericity <= 1 |
| `wen_yu_minimum_fluidization_reynolds` | Re at minimum fluidization (no unit) | Ar | Wen-Yu minimum-fluidization Reynolds number; range: Ar >= 0 |
| `chitester_minimum_fluidization_reynolds` | Re at minimum fluidization (no unit) | Ar | Chitester minimum-fluidization Reynolds number; range: Ar >= 0 |
| `grace_minimum_fluidization_reynolds` | Re at minimum fluidization (no unit) | Ar | Grace minimum-fluidization Reynolds number; range: Ar >= 0 |
| `drag_coefficient` | Cd (no unit) | law (DragLaw), Re | Drag coefficient selected by DragLaw; range: Range and sphericity limits of the selected law |
| `settling_velocity` | velocity (m/s in SI) | law (DragLaw), diameter m, rho_particle, rho_fluid kg/m^3, mu Pa s, g m/s^2 | Terminal velocity selected by DragLaw; range: Positive physical inputs; terminal root within the selected law range |

The crate root also exports the enum `DragLaw`, the trait `Float`, the type `Error`, the constant `VERSION` and the range constants (for example `STOKES_RE_MAX`, `KTA_VOIDAGE_MIN`).

## Errors and input rules

Each function returns `Result<T, Error>`. All inputs must be finite.

- `Error::InvalidInput { name, reason }`: an input is not finite, a positive input is zero or negative, or voidage or sphericity is outside its bound.
- `Error::OutOfRange { name, reason }`: the input is outside the stated range of the correlation. The crate never extrapolates.
- `Error::NoValue { reason }`: no value exists, or the result overflows the type.
- `Error::NoConvergence { reason }`: an inverse solve did not converge.

```rust
use ricemath_fluid_particles::{Error, stokes_drag_coefficient};

// Stokes' law is stated for Re <= 1 only.
assert!(matches!(
    stokes_drag_coefficient(10.0_f64),
    Err(Error::OutOfRange { .. })
));
```

## Number types

All functions are generic over `f32` and `f64`:

```rust
use ricemath_fluid_particles::stokes_drag_coefficient;

assert_eq!(stokes_drag_coefficient(0.25_f32), Ok(96.0_f32));
assert_eq!(stokes_drag_coefficient(0.25_f64), Ok(96.0_f64));
```

## Accuracy and validation

The file `docs/validation-report.json` has 72 rows: 36 functions, each for `f64` and `f32`.
It checks 4322 fixture rows. Of these, 1196 rows are error cases.
3027 rows are compared with route X: the Python package `fluids`, or numpy and scipy in float64.
Route O is mpmath at 70 digits.
For each function, the report gives the largest error in units of `eps * scale`.
The largest value over all rows is 39.34 (`khan_richardson_drag_coefficient`, `f64`).
The coefficients of some correlations come from the commonly quoted forms.
They are not yet checked against their papers (`PLAN.md`, design point C8).

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python (package `pyrmathfluidparticles`, ctypes). Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a C library over the Rust crate (`capi/`). It uses `unsafe` only at the C boundary. Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a binding over the C library for WebAssembly and JavaScript (`wasm/` and `wasm/js/`). Status: complete, not yet published. Install it from npm: `npm install @ricemath/fluid-particles`. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (package `fluidparticles` in `go/`, standard library only). Status: complete, not yet published. Install it with `go get ricemath.com/fluid-particles@latest`. Package page: https://pkg.go.dev/ricemath.com/fluid-particles. See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl (`perl/`, FFI::Platypus). Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains an Office.js add-in for Excel over the WebAssembly module. Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel (an XLL for 64-bit Excel for Windows). Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave (package `ricemath.fluidparticles`). Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

Each spec in `spec/` records its sources.
At this release, each citation has `read: none` and locator `missing`: no source text was read.
Sources cited: Stokes (1851); Oseen (1910); Schiller and Naumann (1933); Rouse (1938); Clift and Gauvin; Haider and Levenspiel (1989); Ganser (1993); Cheng (2009); Khan and Richardson (1987); Swamee and Ojha (1991); Morrison (2013); Richardson and Zaki (1954); Garside and Al-Dibouni (1977); Rowe (1987); Ergun (1952); Kozeny (1927) and Carman (1937); KTA 3102.3 (1981); Wen and Yu (1966); Chitester and others (1984); Grace (1982).
Route X values come from `fluids` (MIT), numpy and scipy (BSD-3-Clause). See `PROVENANCE.md`.

Licence: MIT OR Apache-2.0.
