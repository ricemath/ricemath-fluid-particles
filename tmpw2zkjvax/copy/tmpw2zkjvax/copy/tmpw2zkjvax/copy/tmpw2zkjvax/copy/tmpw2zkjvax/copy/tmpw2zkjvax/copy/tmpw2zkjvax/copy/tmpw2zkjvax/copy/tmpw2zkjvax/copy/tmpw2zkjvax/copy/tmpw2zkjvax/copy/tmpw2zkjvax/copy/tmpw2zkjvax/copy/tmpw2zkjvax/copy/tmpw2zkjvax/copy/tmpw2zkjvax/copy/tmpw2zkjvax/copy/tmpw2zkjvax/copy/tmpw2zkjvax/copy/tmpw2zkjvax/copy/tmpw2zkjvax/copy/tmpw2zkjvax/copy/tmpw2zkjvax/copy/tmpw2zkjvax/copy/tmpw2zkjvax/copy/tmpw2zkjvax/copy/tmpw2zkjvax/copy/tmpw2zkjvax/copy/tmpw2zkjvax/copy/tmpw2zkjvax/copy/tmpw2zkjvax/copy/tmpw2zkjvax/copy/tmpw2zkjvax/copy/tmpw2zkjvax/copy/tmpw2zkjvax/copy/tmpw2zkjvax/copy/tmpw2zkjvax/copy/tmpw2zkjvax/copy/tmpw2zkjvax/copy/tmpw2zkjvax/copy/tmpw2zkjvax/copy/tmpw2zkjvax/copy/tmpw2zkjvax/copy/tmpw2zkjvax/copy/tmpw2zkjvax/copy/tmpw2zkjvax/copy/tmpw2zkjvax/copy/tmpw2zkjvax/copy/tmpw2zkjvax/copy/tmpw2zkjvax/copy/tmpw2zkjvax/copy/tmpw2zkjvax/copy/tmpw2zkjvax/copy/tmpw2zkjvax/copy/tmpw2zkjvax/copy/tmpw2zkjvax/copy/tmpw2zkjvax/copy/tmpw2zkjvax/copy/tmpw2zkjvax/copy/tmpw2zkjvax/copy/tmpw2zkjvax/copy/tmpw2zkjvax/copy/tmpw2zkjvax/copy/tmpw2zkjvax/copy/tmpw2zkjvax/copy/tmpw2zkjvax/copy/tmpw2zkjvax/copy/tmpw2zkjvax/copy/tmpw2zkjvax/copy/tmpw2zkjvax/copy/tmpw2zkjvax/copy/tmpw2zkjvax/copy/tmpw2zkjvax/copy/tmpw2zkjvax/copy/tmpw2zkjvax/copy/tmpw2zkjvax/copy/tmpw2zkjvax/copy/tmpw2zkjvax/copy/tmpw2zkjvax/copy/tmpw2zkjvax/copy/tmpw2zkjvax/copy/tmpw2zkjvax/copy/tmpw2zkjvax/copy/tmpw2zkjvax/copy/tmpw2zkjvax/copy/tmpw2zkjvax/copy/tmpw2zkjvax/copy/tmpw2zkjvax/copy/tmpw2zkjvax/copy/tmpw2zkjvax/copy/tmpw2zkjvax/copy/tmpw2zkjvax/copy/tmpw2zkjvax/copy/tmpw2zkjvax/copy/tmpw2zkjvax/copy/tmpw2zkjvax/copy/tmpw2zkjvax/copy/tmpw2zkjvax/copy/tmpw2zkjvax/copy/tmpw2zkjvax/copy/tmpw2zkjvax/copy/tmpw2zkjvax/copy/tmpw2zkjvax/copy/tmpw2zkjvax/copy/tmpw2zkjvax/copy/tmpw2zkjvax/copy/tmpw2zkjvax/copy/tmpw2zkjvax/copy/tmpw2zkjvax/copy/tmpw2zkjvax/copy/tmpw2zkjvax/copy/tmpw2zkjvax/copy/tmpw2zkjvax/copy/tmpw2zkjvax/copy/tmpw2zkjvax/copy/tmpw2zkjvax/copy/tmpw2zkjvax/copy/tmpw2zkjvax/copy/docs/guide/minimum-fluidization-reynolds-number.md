# Compute minimum fluidization Reynolds number and velocity

Compute dimensionless minimum fluidization Reynolds number with the Ergun balance, Wen-Yu, Chitester, or Grace correlations, then convert it to minimum superficial fluidization velocity in m/s. These functions take the Archimedes number, not a particle Reynolds number.

## Compute Wen-Yu minimum fluidization velocity

```rust
use ricemath_fluid_particles::{
    Error, archimedes_number, chitester_minimum_fluidization_reynolds,
    ergun_minimum_fluidization_reynolds, grace_minimum_fluidization_reynolds,
    wen_yu_minimum_fluidization_reynolds,
};
use std::io::Write;
let diameter = 1e-4_f64; // particle diameter, m
let particle_density = 2650.0; // kg/m^3
let fluid_density = 1000.0; // kg/m^3
let mu = 1e-3; // dynamic viscosity, Pa s
let gravity = 9.80665; // m/s^2
let ar = archimedes_number(diameter, particle_density, fluid_density, mu, gravity).unwrap();
let re = wen_yu_minimum_fluidization_reynolds(ar).unwrap();
let velocity = re * mu / (fluid_density * diameter); // m/s
let ergun = ergun_minimum_fluidization_reynolds(ar, 0.4, 1.0).unwrap(); // voidage, sphericity
let chitester = chitester_minimum_fluidization_reynolds(ar).unwrap();
let grace = grace_minimum_fluidization_reynolds(ar).unwrap();
writeln!(
    std::io::stdout(),
    "Wen-Yu: Re_mf = {re}, U_mf = {velocity} m/s; other Re_mf: {ergun}, {chitester}, {grace}"
)
.unwrap();
assert!(velocity.is_finite() && velocity > 0.0);
assert!(ergun > 0.0 && chitester > 0.0 && grace > 0.0);
assert_eq!(wen_yu_minimum_fluidization_reynolds(0.0_f64), Ok(0.0));
assert!(matches!(
    ergun_minimum_fluidization_reynolds(ar, 1.0, 1.0),
    Err(Error::InvalidInput { .. })
));
```

## Supply Archimedes number and choose a correlation

Use the Ergun balance when bed voidage at minimum fluidization and particle sphericity are known. The Wen-Yu, Chitester and Grace fits take only Ar. Rules: [fluidization spec](../../spec/fluidization.yaml) and [Archimedes-number spec](../../spec/numbers.yaml).

| Input | SI unit | Valid range | Outside range |
|---|---|---|---|
| `ar`, all correlations | none | finite, >= 0 | `InvalidInput` |
| `voidage`, Ergun only | none | finite, 0 < value < 1 | `InvalidInput` |
| `sphericity`, Ergun only | none | finite, 0 < value <= 1 | `InvalidInput` |
| `diameter`, `rho_particle`, `rho_fluid`, `mu`, `g`, for Ar | m, kg/m³, kg/m³, Pa s, m/s² | finite, > 0 | `InvalidInput` |

The result is Re_mf = rho_fluid × U_mf × diameter / mu. It uses the particle Reynolds definition, without the packed-bed factor 1 / (1 − voidage). The conversion above uses the same diameter and properties as Ar.

## Handle errors and check accuracy

Correct `Error::InvalidInput`. `Error::NoValue` means the result is not finite in the chosen type; consider f64 if f32 overflows. Handle or propagate `Result`; the example unwraps known inputs. These fits have no additional stated Ar limit in the crate. [Validation report](../validation-report.json): worst route O errors in `eps * scale` units:

| Function | f64 | f32 |
|---|---|---|
| `ergun_minimum_fluidization_reynolds` | 1.881 | 1.438 |
| `wen_yu_minimum_fluidization_reynolds` | 0.8333 | 0.7891 |
| `chitester_minimum_fluidization_reynolds` | 0.9334 | 0.6000 |
| `grace_minimum_fluidization_reynolds` | 1.042 | 0.7850 |

These check formula evaluation, not experimental fluidization accuracy. The fit coefficients have not been checked against source text; see [PLAN C8–C9](../../PLAN.md#design-points).

## Avoid Reynolds-number and geometry mistakes

Do not pass Re or a diameter where Ar is required. Voidage is the fluid fraction at minimum fluidization, not percent or an assumed random-bed value. Sphericity is dimensionless and is not a diameter correction applied to the returned Reynolds number. The library evaluates stable roots; do not replace them with a subtractive quadratic formula at small Ar. Ar = 0 gives Re_mf = 0, but the Ergun geometry inputs must still be valid.

## Related

[Packed-bed pressure drop](packed-bed-pressure-drop.md), [expanded-bed voidage](hindered-settling-and-bed-expansion.md), [guide index](index.md), and [function index](../../README.md#function-index).
