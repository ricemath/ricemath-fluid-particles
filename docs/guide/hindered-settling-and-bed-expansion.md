# Compute hindered settling velocity and expanded-bed voidage

Compute hindered settling velocity in m/s and dimensionless expanded-bed voidage with Richardson-Zaki, Garside-Al-Dibouni, or Rowe exponents.
The forward relation is velocity = terminal velocity × voidage^n; its inverse gives the fluid volume fraction.

## Compute Richardson-Zaki settling and invert for voidage

```rust
use ricemath_fluid_particles::{
    expanded_bed_voidage, hindered_settling_velocity, richardson_zaki_exponent,
};
use std::io::Write;

let re = 100.0_f64; // isolated particle's terminal Reynolds number, dimensionless
let n = richardson_zaki_exponent(re, 0.0).unwrap(); // diameter/vessel diameter; negligible confinement
let terminal = 0.02; // isolated-particle terminal speed, m/s
let voidage = 0.8; // fluid volume fraction, dimensionless
let velocity = hindered_settling_velocity(terminal, voidage, n).unwrap();
let recovered = expanded_bed_voidage(velocity, terminal, n).unwrap();
writeln!(
    std::io::stdout(),
    "n = {n}; velocity = {velocity} m/s; voidage = {recovered}"
)
.unwrap();
assert!(velocity > 0.0 && velocity < terminal);
assert!((recovered - voidage).abs() <= 16.0 * f64::EPSILON);
assert_eq!(expanded_bed_voidage(0.0, terminal, n), Ok(0.0));
```

## Supply inputs for forward and inverse calculations

All inputs must be finite. Rules come from [the hindered-settling spec](../../spec/hindered.yaml).

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `re` for any exponent | none | >= 0 | `InvalidInput` |
| `wall_ratio` for Richardson-Zaki | none | 0 <= value < 1 | `InvalidInput` |
| `v_terminal` | m/s | Any finite value forward; > 0 inverse | `InvalidInput` |
| `voidage`, forward | none | 0 < value <= 1 | `InvalidInput` |
| `n` | none | >= 0 forward; > 0 inverse | `InvalidInput` |
| `velocity`, inverse | m/s | 0 <= value <= v_terminal | Negative/nonfinite: `InvalidInput`; above terminal: `NoValue` |

## Handle errors and check accuracy

Correct `Error::InvalidInput`. In the inverse, `Error::NoValue` above terminal speed means particles are carried out; it also covers nonfinite results.
Handle or propagate `Result`; examples unwrap known inputs. `rowe_exponent` and `garside_al_dibouni_exponent` give smooth fits without wall corrections.
[Validation report](../validation-report.json): worst route O errors in `eps * scale` units:

| Function | f64 | f32 |
|---|---|---|
| `richardson_zaki_exponent` | 0.8840 | 1.349 |
| `garside_al_dibouni_exponent` | 1.578 | 0.7750 |
| `rowe_exponent` | 0.8537 | 0.9627 |
| `hindered_settling_velocity` | 0.6888 | 0.6344 |
| `expanded_bed_voidage` | 0.9766 | 1.960 |

These check formula evaluation, not measured suspension accuracy. See [PLAN C8–C9](../../PLAN.md#design-points).

## Avoid voidage and edge-input mistakes

Use fluid fraction, not solids fraction or percent. Use isolated-particle Re, not packed-bed Re; diameter units must match for the wall ratio.
Forward velocity retains the terminal velocity's sign; inverse inputs require nonnegative velocity and positive terminal speed.
The inverse accepts zero velocity and returns zero voidage, which the forward relation rejects. f32 rounding near boundaries can change acceptance; use f64 when needed.

## Related

[Terminal speed](terminal-settling-velocity.md), [sphere drag](drag-coefficient-of-a-sphere.md), and [function index](../../README.md#function-index).
