# Compute the drag coefficient of a sphere

Compute dimensionless sphere drag coefficient Cd from particle Reynolds number Re with Stokes, Oseen, or Schiller-Naumann. Use `particle_reynolds_number` with consistent units to obtain Re; packed-bed Re is different.

## Compute Cd with Schiller-Naumann

```rust
use ricemath_fluid_particles::{Error, schiller_naumann_drag_coefficient};
use std::io::Write;

let re = 100.0_f64; // particle Reynolds number, dimensionless
let cd = schiller_naumann_drag_coefficient(re).unwrap();
writeln!(std::io::stdout(), "Cd = {cd}").unwrap();
assert!(cd.is_finite() && cd > 0.0);
assert!(matches!(
    schiller_naumann_drag_coefficient(0.0_f64),
    Err(Error::InvalidInput { .. })
));
assert!(matches!(
    schiller_naumann_drag_coefficient(1001.0_f64),
    Err(Error::OutOfRange { .. })
));
```

## Supply inputs within the correlation range

All inputs must be finite. These are the crate's chosen ranges, from [the spec](../../spec/drag_basic.yaml).

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `re`, Stokes | none | 0 < Re <= 1 | Nonpositive/nonfinite: `InvalidInput`; above maximum: `OutOfRange` |
| `re`, Oseen | none | 0 < Re <= 5 | Same errors |
| `re`, Schiller-Naumann | none | 0 < Re <= 1000 | Same errors |

## Handle errors and check accuracy

Match `Error::InvalidInput` to correct the input and `Error::OutOfRange` to choose a suitable correlation. `Error::NoValue` means the result is not finite in the chosen type. Propagate errors rather than substituting zero. Examples use `unwrap()` for known inputs; application code should handle the returned `Result`. [Validation report](../validation-report.json): worst route O errors, in units of `eps * scale`:

| Function | f64 | f32 |
|---|---|---|
| `stokes_drag_coefficient` | 0 | 0.2842 |
| `oseen_drag_coefficient` | 0 | 0.2842 |
| `schiller_naumann_drag_coefficient` | 1.141 | 1.478 |

These measure numerical error against formulas, not agreement with measured drag. See [PLAN C8–C9](../../PLAN.md#design-points).

## Avoid unit and edge-input mistakes

Use dynamic viscosity when computing Re. Zero Re is invalid; do not request Cd at rest. At Re = 1e-38, Stokes Cd exists in f64 but overflows f32 (`NoValue`). Use f64 for this case.

## Related

[Shape drag](drag-coefficient-of-a-non-spherical-particle.md), [terminal speed](terminal-settling-velocity.md), and [function index](../../README.md#function-index) (`particle_reynolds_number`, `drag_coefficient`, Clift-Gauvin and other sphere fits).
