# Methods of `packed_bed`

Pressure gradient of a fluid through a bed of equal spheres. `voidage` is eps in (0, 1); all inputs are SI. The result is in Pa/m.

## ergun_pressure_gradient
**What it calculates.** The pressure drop per unit bed length by the Ergun equation.
**Equation.**
```text
dp/L = (1 - eps) / eps^3 * (v / d) * (150 mu (1 - eps) / d + 1.75 rho_fluid v)
```
**Steps in the code.**
1. Check `diameter`, `rho_fluid`, `mu` > 0, `voidage` in (0, 1), `velocity` >= 0 (`InvalidInput`).
2. m = 1 - eps; e3 = eps^3; viscous = 150 mu m / d; inertial = 1.75 rho_fluid v.
3. Return (m / e3) (v / d) (viscous + inertial) through `value`.
**Valid range and errors.** As in the steps; there is no range limit on Re in the code.
**Source.** The coefficients 150 and 1.75 are fitted constants. The cited work was not read, so this repository gives no locator (see docs/bibliography/functions.toml).

## kta_pressure_gradient
**What it calculates.** The pressure drop per unit length of a pebble bed by the KTA form.
**Equation.**
```text
psi = 160 / Re + 3 Re^-0.1 ,  Re = rho_fluid v d / (mu (1 - eps))
dp/L = psi (1 - eps) / eps^3 * rho_fluid v * (v / d)
```
**Steps in the code.**
1. Check the inputs as for the Ergun form.
2. Require 0.36 <= eps <= 0.42 (`OutOfRange` named `voidage`).
3. Compute Re with `packed_bed_reynolds_number`; require 1 <= Re <= 1e5 (`OutOfRange` named `velocity`).
4. Return psi (m / e3) (rho_fluid v) (v / d) through `value`.
**Valid range and errors.** The ranges of step 2 and 3 are the constants `KTA_VOIDAGE_MIN`, `KTA_VOIDAGE_MAX`, `KTA_RE_MIN`, `KTA_RE_MAX`. They are the limits that the code applies; no source text was read to check them.
**Source.** The formula is the commonly quoted form of the KTA rule. The rule is a standard that the owner decision in AGENTS.md does not allow us to read. No work is in the register.

## kozeny_carman_pressure_gradient
**What it calculates.** The pressure drop per unit length in laminar flow by the Kozeny-Carman form.
**Equation.**
```text
dp/L = 180 mu (1 - eps)^2 v / (eps^3 d^2)
```
**Steps in the code.**
1. Check the inputs as for the Ergun form.
2. Compute the packed-bed Re; require Re <= 10 (`OutOfRange` named `velocity`).
3. Return (m / e3) (v / d) (180 mu m / d) through `value`.
**Valid range and errors.** As in the steps; the limit is `KOZENY_CARMAN_RE_MAX` = 10, a limit of the code.
**Source.** The formula is the commonly quoted form; no work is in the register for it and no source text was read.

## ergun_superficial_velocity
**What it calculates.** The superficial velocity that gives a stated pressure gradient in the Ergun equation.
**Equation.**
```text
v = 2 (G / B) / (1 + sqrt(1 + q)) ,  B = 150 mu (1 - eps)^2 / (eps^3 d^2) ,  q = 7 rho_fluid d G / (150 mu (1 - eps) B)
```
**Steps in the code.**
1. Check `diameter`, `rho_fluid`, `mu` > 0, `voidage` in (0, 1), `gradient` >= 0 (`InvalidInput`).
2. Compute B and q as above.
3. Return 2 (G / B) / (1 + sqrt(1 + q)) through `value`.
**Valid range and errors.** As in the steps. A gradient of 0 gives 0.
**Derivation.** Start from the Ergun equation (see `ergun_pressure_gradient`), written with G = dp/L: G = A v^2 + B v, where A = 1.75 rho_fluid (1 - eps) / (eps^3 d) and B = 150 mu (1 - eps)^2 / (eps^3 d^2). For G >= 0 and v >= 0 the quadratic A v^2 + B v - G = 0 has one root that is not negative: v = (-B + sqrt(B^2 + 4 A G)) / (2 A). Multiply top and bottom by (B + sqrt(B^2 + 4 A G)) to avoid the loss of digits for small G: v = 4 A G / (2 A (B + sqrt(B^2 + 4 A G))) = 2 G / (B + sqrt(B^2 + 4 A G)). Divide top and bottom by B: v = 2 (G / B) / (1 + sqrt(1 + 4 A G / B^2)). The ratio is 4 A G / B^2 = 4 (A / B) (G / B) with A / B = 1.75 rho_fluid d / (150 mu (1 - eps)), so q = 7 rho_fluid d G / (150 mu (1 - eps) B), the form of the code.
**Source.** Derived in this repository from the Ergun equation; see the derivation.
