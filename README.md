# ricemath-fluid-particles

Particles in fluids in Rust for `f32` and `f64`: the drag coefficient of spheres (Stokes, Oseen,
Schiller-Naumann, Clift-Gauvin, Haider-Levenspiel, Morrison, Cheng, Khan-Richardson, Swamee-Ojha, Rouse)
and of non-spherical particles (Haider-Levenspiel, Ganser), the terminal velocity with any drag law,
transient settling under Stokes drag, hindered settling and bed expansion (Richardson-Zaki,
Garside-Al-Dibouni, Rowe), the pressure gradient of packed beds (Ergun, KTA, Kozeny-Carman) and minimum
fluidization. `no_std`, no allocation, no unsafe code, results bit-identical on every platform (all
transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API, the dimensionless numbers, the drag laws of Stokes and Oseen
and the Schiller-Naumann correlation, the oracle fixtures of every planned function and the gate. The
SkyBuild factory writes the other functions row by row (`PLAN.md`). Nothing is on crates.io; the crate has
`publish = false`.

Every function is checked against an mpmath oracle at 70 digits (two independent calculations that must
agree), against the Python package `fluids` (where it has the relation) or numpy and scipy in float64, and
by properties (the drag coefficient falls with the Reynolds number, limits at a small Reynolds number,
round trips of the inverse functions). A correlation outside its stated range gives
`Error::OutOfRange`, never an extrapolated value. Some coefficients are not yet checked against their
papers (`PLAN.md`, design point C8).

```rust
use ricemath_fluid_particles::{archimedes_number, schiller_naumann_drag_coefficient};

let cd = schiller_naumann_drag_coefficient(100.0_f64).unwrap(); // 1.0917...
let ar = archimedes_number(1e-4_f64, 2650.0, 1000.0, 1e-3, 9.80665).unwrap(); // 16.18...
```

The crate is unit-neutral: give the inputs of one call in one consistent set of units (for example SI:
m, m/s, kg/m^3, Pa s, m/s^2, s, Pa/m). Reynolds numbers, the Archimedes number, drag coefficients, voidage,
sphericity and exponents have no unit.

## Functions

The release row fills this table (function, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
