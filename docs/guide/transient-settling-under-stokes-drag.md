# Compute transient settling under Stokes drag

Compute Stokes relaxation time in seconds, signed settling velocity in m/s, and displacement in metres before terminal conditions.
The linear drag model omits added mass and Basset history force.

## Compute velocity and displacement after a time

```rust
use ricemath_fluid_particles::{
    stokes_relaxation_time, stokes_terminal_velocity, stokes_transient_distance,
    stokes_transient_velocity,
};
use std::io::Write;

let diameter = 1e-4_f64; // m
let tau = stokes_relaxation_time(diameter, 2650.0, 1e-3).unwrap(); // kg/m^3, Pa s; result s
let terminal = stokes_terminal_velocity(diameter, 2650.0, 1000.0, 1e-3, 9.80665).unwrap();
let time = tau; // s; downward is positive, initially at rest
let velocity = stokes_transient_velocity(time, tau, 0.0, terminal).unwrap();
let distance = stokes_transient_distance(time, tau, 0.0, terminal).unwrap();
writeln!(
    std::io::stdout(),
    "tau = {tau} s; velocity = {velocity} m/s; displacement = {distance} m"
)
.unwrap();
assert!(velocity > 0.0 && velocity < terminal);
assert!(distance > 0.0 && distance < terminal * time);
assert_eq!(stokes_transient_velocity(0.0, tau, 0.0, terminal), Ok(0.0));
```

## Supply consistent inputs

All inputs must be finite. Rules come from [the transient spec](../../spec/transient.yaml).

| Input | SI unit | Valid range | Outside range |
|---|---|---|---|
| `diameter`, `rho_particle`, `mu` for relaxation time | m, kg/m³, Pa s | Each > 0 | `InvalidInput` |
| `time` | s | >= 0 | `InvalidInput` |
| `tau` | s | > 0, even at zero time | `InvalidInput` |
| `v0`, `v_terminal` | m/s | Any finite signed value | `InvalidInput` |

## Handle errors and check accuracy

Correct `Error::InvalidInput`; `Error::NoValue` means the computation is not finite in the chosen type.
Handle or propagate `Result`; examples unwrap known inputs. The terminal-speed call also rejects Re > 1 with `OutOfRange`.
[Validation report](../validation-report.json): worst route O errors in `eps * scale` units:

| Function | f64 | f32 |
|---|---|---|
| `stokes_relaxation_time` | 0.9328 | 0.7596 |
| `stokes_transient_velocity` | 0.6250 | 0.5020 |
| `stokes_transient_distance` | 0.6644 | 0.4223 |
| `stokes_terminal_velocity` | 0.8962 | 1.149 |

These measure formula evaluation, not physical model accuracy ([PLAN C9](../../PLAN.md#design-points)).

## Avoid sign and small-time mistakes

Use one positive direction for both velocities. Displacement is signed, not path length. At zero time, velocity is `v0` and displacement is zero.
The transient functions do not check Re; keep the motion within Stokes' range (Re <= 1). Use dynamic viscosity and consistent diameter units.
The implementation avoids cancellation near time/tau = 0. f32 still has finite precision and can overflow; use f64 when needed.

## Related

[Terminal speed](terminal-settling-velocity.md), [sphere drag](drag-coefficient-of-a-sphere.md), and [function index](../../README.md#function-index).
