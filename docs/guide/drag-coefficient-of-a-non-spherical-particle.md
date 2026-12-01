# Compute the drag coefficient of a non-spherical particle

Compute dimensionless non-spherical particle drag coefficient Cd from Reynolds number and sphericity with Haider-Levenspiel or Ganser.
Ganser here applies to isometric particles without a wall correction.

## Compute Cd with Haider-Levenspiel and Ganser

```rust
use ricemath_fluid_particles::{
    ganser_drag_coefficient, haider_levenspiel_shape_drag_coefficient,
};
use std::io::Write;

let re = 100.0_f64; // based on equal-volume sphere diameter; dimensionless
let sphericity = 0.7; // equal-volume sphere surface / particle surface; dimensionless
let haider = haider_levenspiel_shape_drag_coefficient(re, sphericity).unwrap();
let ganser = ganser_drag_coefficient(re, sphericity).unwrap();
writeln!(
    std::io::stdout(),
    "Haider-Levenspiel Cd = {haider}; Ganser Cd = {ganser}"
)
.unwrap();
assert!(haider.is_finite() && haider > 0.0);
assert!(ganser.is_finite() && ganser > 0.0);
```

## Supply inputs within the correlation range

All inputs must be finite. Bounds come from [the shape spec](../../spec/drag_shape.yaml).

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `re`, Haider-Levenspiel | none | 0 < Re <= 2.6e5 | Nonpositive/nonfinite: `InvalidInput`; above maximum: `OutOfRange` |
| `re`, Ganser | none | 0 < Re <= 1e5 | Same errors |
| `sphericity`, Haider-Levenspiel | none | 0.026 <= value <= 1 | Outside (0, 1] or nonfinite: `InvalidInput`; below minimum: `OutOfRange` |
| `sphericity`, Ganser | none | 0.1 <= value <= 1 | Same errors |

## Handle errors and check accuracy

Correct `Error::InvalidInput`; choose a correlation with a suitable range for `Error::OutOfRange`.
`Error::NoValue` means the result is not finite in the chosen type. Handle or propagate `Result`; examples unwrap known inputs.
[Validation report](../validation-report.json): worst route O errors, in units of `eps * scale`:

| Function | f64 | f32 |
|---|---|---|
| `haider_levenspiel_shape_drag_coefficient` | 5.920 | 5.923 |
| `ganser_drag_coefficient` | 2.315 | 2.728 |

These test evaluation of the formulas, not measured drag. Coefficients remain unchecked against papers ([PLAN C8](../../PLAN.md#design-points)).

## Avoid geometry and edge-input mistakes

Use the equal-volume sphere diameter for Re. Sphericity is a surface ratio, not a percentage or its inverse.
Sphericity 1 is a sphere fit; Ganser does not become Stokes' law at all Re. Tiny Re can overflow f32; use f64 when needed.

## Related

[Sphere drag](drag-coefficient-of-a-sphere.md), [terminal speed](terminal-settling-velocity.md),
and [function index](../../README.md#function-index) (`particle_reynolds_number`, `DragLaw::Ganser`, `DragLaw::HaiderLevenspielShape`).
