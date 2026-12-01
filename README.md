# ricemath-fluid-particles

Particles in fluids in Rust for `f32` and `f64`: the drag coefficient of spheres (Stokes, Oseen,
Schiller-Naumann, Clift-Gauvin, Haider-Levenspiel, Morrison, Cheng, Khan-Richardson, Swamee-Ojha, Rouse)
and of non-spherical particles (Haider-Levenspiel, Ganser), the terminal velocity with any drag law,
transient settling under Stokes drag, hindered settling and bed expansion (Richardson-Zaki,
Garside-Al-Dibouni, Rowe), the pressure gradient of packed beds (Ergun, KTA, Kozeny-Carman) and minimum
fluidization. `no_std`, no allocation, no unsafe code, results bit-identical on every platform (all
transcendental math through `libm`).

## Status: release 0.1 ready for the owner

All release 0.1 functions are implemented and validated. Release 0.1.0 is ready for the owner;
nothing is on crates.io yet and the crate keeps `publish = false`. The owner follows
[`docs/release-checklist-0.1.md`](docs/release-checklist-0.1.md) for the first publish.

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

Use a non-spherical drag law for terminal settling (SI inputs here):

```rust
use ricemath_fluid_particles::{DragLaw, settling_velocity};

let velocity = settling_velocity(
    DragLaw::Ganser { sphericity: 0.8_f64 },
    1e-4,   // diameter, m
    2650.0, // particle density, kg/m^3
    1000.0, // fluid density, kg/m^3
    1e-3,   // dynamic viscosity, Pa s
    9.80665, // gravity, m/s^2
).unwrap();
assert!(velocity > 0.0);
```

The crate is unit-neutral: give the inputs of one call in one consistent set of units (for example SI:
m, m/s, kg/m^3, Pa s, m/s^2, s, Pa/m). Reynolds numbers, the Archimedes number, drag coefficients, voidage,
sphericity and exponents have no unit.

## Functions

All inputs must be finite. Positive physical inputs mean d, rho_p, rho_f, mu and g > 0
(as applicable); Re′ = Re / (1 - voidage). Ranges are crate choices, shortened from
`spec/*.yaml`; see those specs for full input and error rules, including `NoValue` on overflow.
The last two columns give the largest route O error in units of `eps * scale` of each fixture
row (not relative error or a fraction of its bound `k`). Values come from
[`docs/validation-report.json`](docs/validation-report.json), over the tested inputs only.

| Function | What it gives | Stated range | O error f64 | O error f32 |
|---|---|---|---:|---:|
| `particle_reynolds_number` | Particle Reynolds number | Finite velocity; d, rho_f, mu > 0 | 9.600e-1 | 6.125e-1 |
| `packed_bed_reynolds_number` | Packed-bed Reynolds number | Finite velocity; d, rho_f, mu > 0; 0 < voidage < 1 | 7.324e-1 | 1.176e0 |
| `archimedes_number` | Archimedes number | d, rho_p, rho_f, mu, g > 0 | 9.631e-1 | 1.084e0 |
| `stokes_drag_coefficient` | Stokes sphere drag coefficient | 0 < Re <= 1 | 0.000e0 | 2.842e-1 |
| `oseen_drag_coefficient` | Oseen sphere drag coefficient | 0 < Re <= 5 | 0.000e0 | 2.842e-1 |
| `schiller_naumann_drag_coefficient` | Schiller-Naumann sphere drag coefficient | 0 < Re <= 1000 | 1.141e0 | 1.478e0 |
| `clift_gauvin_drag_coefficient` | Clift-Gauvin sphere drag coefficient | 0 < Re <= 3e5 | 1.078e0 | 1.900e0 |
| `haider_levenspiel_drag_coefficient` | Haider-Levenspiel sphere drag coefficient | 0 < Re <= 2.6e5 | 1.654e0 | 1.733e0 |
| `morrison_drag_coefficient` | Morrison sphere drag coefficient | 0 < Re <= 1e6 | 2.851e0 | 1.693e0 |
| `cheng_drag_coefficient` | Cheng sphere drag coefficient | 0 < Re <= 2e5 | 8.523e-1 | 7.417e-1 |
| `khan_richardson_drag_coefficient` | Khan-Richardson sphere drag coefficient | 0 < Re <= 1e5 | 3.934e1 | 3.114e1 |
| `swamee_ojha_drag_coefficient` | Swamee-Ojha sphere drag coefficient | 0 < Re <= 1.5e5 | 1.767e0 | 1.337e0 |
| `rouse_drag_coefficient` | Rouse sphere drag coefficient | 0 < Re <= 2e5 | 9.046e-1 | 4.453e-1 |
| `haider_levenspiel_shape_drag_coefficient` | Haider-Levenspiel non-spherical drag coefficient | 0 < Re <= 2.6e5; 0.026 <= sphericity <= 1 | 5.920e0 | 5.923e0 |
| `ganser_drag_coefficient` | Ganser isometric-particle drag coefficient | 0 < Re <= 1e5; 0.1 <= sphericity <= 1 | 2.315e0 | 2.728e0 |
| `terminal_reynolds_number` | Terminal Reynolds number from force balance | Ar >= 0; re_max > 0; root <= re_max | 1.058e0 | 9.316e-1 |
| `terminal_velocity` | Terminal velocity with any drag law | Positive physical inputs; root <= re_max; drag errors pass through | 2.243e0 | 1.666e0 |
| `stokes_terminal_velocity` | Stokes terminal velocity in closed form | Positive physical inputs; resulting Re <= 1 | 8.962e-1 | 1.149e0 |
| `stokes_relaxation_time` | Stokes relaxation time | d, rho_p, mu > 0 | 9.328e-1 | 7.596e-1 |
| `stokes_transient_velocity` | Velocity after a time under Stokes drag | time >= 0; tau > 0; finite v0, v_terminal | 6.250e-1 | 5.020e-1 |
| `stokes_transient_distance` | Distance after a time under Stokes drag | time >= 0; tau > 0; finite v0, v_terminal | 6.644e-1 | 4.223e-1 |
| `richardson_zaki_exponent` | Richardson-Zaki hindered-settling exponent | Re >= 0; 0 <= wall_ratio < 1 | 8.840e-1 | 1.349e0 |
| `garside_al_dibouni_exponent` | Garside-Al-Dibouni hindered-settling exponent | Re >= 0 | 1.578e0 | 7.750e-1 |
| `rowe_exponent` | Rowe hindered-settling exponent | Re >= 0 | 8.537e-1 | 9.627e-1 |
| `hindered_settling_velocity` | Hindered settling velocity, v_terminal voidage^n | 0 < voidage <= 1; n >= 0; finite v_terminal | 6.888e-1 | 6.344e-1 |
| `expanded_bed_voidage` | Expanded-bed voidage from the inverse settling relation | 0 <= velocity <= v_terminal; v_terminal, n > 0 | 9.766e-1 | 1.960e0 |
| `ergun_pressure_gradient` | Ergun packed-bed pressure gradient | d, rho_f, mu > 0; 0 < voidage < 1; velocity >= 0 | 1.822e0 | 1.705e0 |
| `kta_pressure_gradient` | KTA packed-bed pressure gradient | Positive physical inputs; 0.36 <= voidage <= 0.42; 1 <= Re′ <= 1e5 | 1.963e0 | 2.643e0 |
| `kozeny_carman_pressure_gradient` | Kozeny-Carman packed-bed pressure gradient | Positive physical inputs; 0 < voidage < 1; velocity >= 0; Re′ <= 10 | 2.124e0 | 2.227e0 |
| `ergun_superficial_velocity` | Superficial velocity from the Ergun gradient | d, rho_f, mu > 0; 0 < voidage < 1; gradient >= 0 | 2.930e0 | 1.914e0 |
| `ergun_minimum_fluidization_reynolds` | Minimum-fluidization Reynolds number from Ergun balance | Ar >= 0; 0 < voidage < 1; 0 < sphericity <= 1 | 1.881e0 | 1.438e0 |
| `wen_yu_minimum_fluidization_reynolds` | Wen-Yu minimum-fluidization Reynolds number | Ar >= 0 | 8.333e-1 | 7.891e-1 |
| `chitester_minimum_fluidization_reynolds` | Chitester minimum-fluidization Reynolds number | Ar >= 0 | 9.334e-1 | 6.000e-1 |
| `grace_minimum_fluidization_reynolds` | Grace minimum-fluidization Reynolds number | Ar >= 0 | 1.042e0 | 7.850e-1 |
| `drag_coefficient` | Drag coefficient selected by DragLaw | Range and sphericity limits of the selected law | 5.920e0 | 2.934e0 |
| `settling_velocity` | Terminal velocity selected by DragLaw | Positive physical inputs; terminal root within the selected law range | 3.873e0 | 2.665e0 |

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
