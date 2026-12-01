# Compute terminal settling velocity of a particle in a fluid

Compute terminal settling speed in m/s with `settling_velocity` and a selected drag law, such as Schiller-Naumann.
The result is a magnitude: heavier particles fall, lighter particles rise, and equal densities give zero.

## Solve terminal speed with Schiller-Naumann

```rust
use ricemath_fluid_particles::{DragLaw, settling_velocity};
use std::io::Write;

let speed = settling_velocity(
    DragLaw::SchillerNaumann,
    1e-4_f64, // diameter, m
    2650.0,   // particle density, kg/m^3
    1000.0,   // fluid density, kg/m^3
    1e-3,     // dynamic viscosity, Pa s
    9.80665,  // gravity, m/s^2
)
.unwrap();
writeln!(std::io::stdout(), "Terminal speed = {speed} m/s").unwrap();
assert!(speed.is_finite() && speed > 0.0);
```

## Supply physical properties and choose a law

Use one consistent unit system. Rules: [terminal spec](../../spec/terminal.yaml) and [law spec](../../spec/law.yaml).

| Input | SI unit | Valid range | Outside range |
|---|---|---|---|
| `diameter` | m | finite, > 0 | `InvalidInput` |
| `rho_particle`, `rho_fluid` | kg/m³ | finite, > 0 | `InvalidInput` |
| `mu` | Pa s | finite, > 0 | `InvalidInput` |
| `g` | m/s² | finite, > 0 | `InvalidInput` |
| `law` | none | Terminal Re within selected law's range; Schiller-Naumann <= 1000 | `OutOfRange`; shape laws also check sphericity |

## Handle errors and check accuracy

Correct `Error::InvalidInput`. On `Error::OutOfRange`, choose a law that covers the root; never raise a law's limit to extrapolate.
`Error::NoValue` covers overflow or an unrepresentable bracket. Custom drag errors propagate. Handle or propagate `Result`; examples unwrap known inputs.
[Validation report](../validation-report.json): worst route O errors in `eps * scale` units are 3.873 (f64), 2.665 (f32) for `settling_velocity`;
2.243, 1.666 for `terminal_velocity`; 1.058, 0.9316 for `terminal_reynolds_number`; 0.8962, 1.149 for `stokes_terminal_velocity`.
These are numerical checks, not measured settling accuracy ([PLAN C8–C9](../../PLAN.md#design-points)).

## Avoid units and range mistakes

Use dynamic viscosity, not kinematic viscosity; convert diameter to metres for SI. f32 can overflow intermediates; use f64 when needed.
`stokes_terminal_velocity` is a closed form that rejects resulting Re > 1. Zero gravity is invalid even for equal densities.
For custom laws, `terminal_velocity` and `terminal_reynolds_number` require a finite positive `re_max`, Cd >= 24/Re, and increasing Cd Re².
The latter accepts finite Ar >= 0; zero Ar returns zero without calling the closure. A root beyond `re_max` is `OutOfRange`.

## Related

[Sphere drag](drag-coefficient-of-a-sphere.md), [shape drag](drag-coefficient-of-a-non-spherical-particle.md),
[transient settling](transient-settling-under-stokes-drag.md), and [function index](../../README.md#function-index) (`archimedes_number`, custom solvers).
