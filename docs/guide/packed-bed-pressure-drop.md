# Compute packed-bed pressure drop and superficial velocity

Compute packed-bed pressure gradient in Pa/m with Ergun, KTA 3102.3, or Kozeny-Carman, and recover superficial velocity in m/s with the Ergun inverse. Multiply the gradient by bed length to get pressure drop in Pa when using SI units.

## Compute Ergun pressure drop and invert for flow velocity

```rust
use ricemath_fluid_particles::{
    Error, ergun_pressure_gradient, ergun_superficial_velocity,
    kozeny_carman_pressure_gradient, kta_pressure_gradient,
};
use std::io::Write;
let diameter = 0.002_f64; // particle diameter, m
let voidage = 0.4; // fluid volume fraction, dimensionless
let velocity = 0.001; // superficial velocity, m/s
let density = 1000.0; // fluid density, kg/m^3
let mu = 1e-3; // dynamic viscosity, Pa s
let gradient = ergun_pressure_gradient(diameter, voidage, velocity, density, mu).unwrap();
let recovered = ergun_superficial_velocity(diameter, voidage, gradient, density, mu).unwrap();
let kta = kta_pressure_gradient(diameter, voidage, velocity, density, mu).unwrap();
let kozeny = kozeny_carman_pressure_gradient(diameter, voidage, velocity, density, mu).unwrap();
writeln!(
    std::io::stdout(),
    "Ergun = {gradient} Pa/m; KTA = {kta} Pa/m; Kozeny-Carman = {kozeny} Pa/m"
)
.unwrap();
assert!((recovered - velocity).abs() <= 16.0 * f64::EPSILON * velocity);
assert_eq!(
    ergun_superficial_velocity(diameter, voidage, 0.0, density, mu),
    Ok(0.0)
);
assert!(matches!(
    kta_pressure_gradient(diameter, voidage, 0.0, density, mu),
    Err(Error::OutOfRange { .. })
));
```

## Supply bed geometry and superficial velocity

Use one consistent unit system. All inputs must be finite. Rules: [packed-bed spec](../../spec/packed_bed.yaml) and [Reynolds-number spec](../../spec/numbers.yaml).

| Input | SI unit | Valid range | Outside range |
|---|---|---|---|
| `diameter` | m | > 0 | `InvalidInput` |
| `voidage` | none | 0 < value < 1; KTA additionally 0.36 <= value <= 0.42 | Domain: `InvalidInput`; KTA range: `OutOfRange` |
| `velocity` | m/s | >= 0; KTA requires 1 <= Re′ <= 1e5; Kozeny-Carman requires Re′ <= 10 | Domain: `InvalidInput`; correlation range: `OutOfRange` |
| `rho_fluid` | kg/m³ | > 0 | `InvalidInput` |
| `mu` | Pa s | > 0 | `InvalidInput` |
| `gradient`, inverse only | Pa/m | >= 0 | `InvalidInput` |

Ergun has no stated Reynolds limit in this crate. KTA is the pebble-bed alternative; Kozeny-Carman keeps viscous resistance only. Re′ = rho_fluid × velocity × diameter / (mu × (1 − voidage)); compute it with `packed_bed_reynolds_number`.

## Handle errors and check accuracy

Correct `Error::InvalidInput`. For `Error::OutOfRange`, choose a correlation whose range covers the bed and flow. `Error::NoValue` means a result is not finite in the chosen type. Handle or propagate `Result`; the example unwraps known inputs. [Validation report](../validation-report.json): worst route O errors in `eps * scale` units:

| Function | f64 | f32 |
|---|---|---|
| `ergun_pressure_gradient` | 1.822 | 1.705 |
| `kta_pressure_gradient` | 1.963 | 2.643 |
| `kozeny_carman_pressure_gradient` | 2.124 | 2.227 |
| `ergun_superficial_velocity` | 2.930 | 1.914 |

These check formula evaluation, not measured bed accuracy. See [PLAN C8–C9](../../PLAN.md#design-points).

## Avoid pressure-drop and voidage mistakes

Supply superficial velocity based on the empty vessel area, not interstitial velocity. Voidage is fluid fraction, not solids fraction or percent. Supply dynamic viscosity, not kinematic viscosity. For a non-spherical particle, the packed-bed diameter is sphericity times equal-volume sphere diameter, as specified in [the module documentation](../../src/packed_bed.rs). The inverse takes pressure drop per length, not total pressure drop. Zero flow is valid for Ergun and Kozeny-Carman; KTA rejects it through its Re′ limit.

## Related

[Minimum fluidization](minimum-fluidization-reynolds-number.md), [bed expansion](hindered-settling-and-bed-expansion.md), [guide index](index.md), and [function index](../../README.md#function-index).
