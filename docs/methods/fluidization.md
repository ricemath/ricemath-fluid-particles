# Methods of `fluidization`

Minimum-fluidization fits and bed relations. The seven `fit` functions share one form.

## wen_yu_voidage_inertial

**What it calculates.** The voidage at minimum fluidization when the inertial term of the Ergun equation rules.

**Equation.**

```text
eps = (1.75 * 0.0408 / psi)^(1/3)   (psi = sphericity)
```

**Steps in the code.**

1. Check that `sphericity` is finite, greater than 0 and at most 1 (`InvalidInput`).
2. Compute the cube root in `f64` with `libm::pow`; convert to `T`.
3. If eps >= 1, return `OutOfRange` named `sphericity`; else return eps through `value`.

**Valid range and errors.** `OutOfRange` below a sphericity of about 0.0714 (eps would be 1 or more).

**Source.** The formula is the commonly quoted form. The cited work was not read, so this repository gives no locator (see docs/bibliography/functions.toml). The number 0.0408 is the constant of the Wen and Yu fit; fitted constants cannot be derived.

## wen_yu_voidage_viscous

**What it calculates.** The voidage at minimum fluidization when the viscous term of the Ergun equation rules.

**Equation.**

```text
150 (1 - eps) = (2 * 33.7 / 0.0408) psi^2 eps^3, solved for eps in (0, 1)
```

**Steps in the code.**

1. Check the sphericity as for the inertial form.
2. rhs = (2 * 33.7 / 0.0408) psi^2.
3. Bisect on [0, 1] with 128 steps: mid = (lo + hi)/2; if 150 (1 - mid) < rhs mid^3 then hi = mid, else lo = mid.
4. Return (lo + hi)/2 through `value`.

**Valid range and errors.** `sphericity` outside (0, 1] gives `InvalidInput`. The stop rule is the fixed count of 128 steps.

**Source.** The formula is the commonly quoted form. The cited work was not read, so this repository gives no locator (see docs/bibliography/functions.toml).

## fluidized_bed_pressure_drop

**What it calculates.** The pressure drop over a fluidized bed.

**Equation.**

```text
dp = H (1 - eps) (rho_particle - rho_fluid) g
```

**Steps in the code.**

1. Check `height`, `rho_particle`, `rho_fluid`, `g` are positive and `voidage` is in (0, 1) (`InvalidInput`).
2. Reject `rho_particle <= rho_fluid` (`InvalidInput` named `rho_particle`).
3. Compute the product through `value`.

**Valid range and errors.** As in the steps; a result that is not finite gives `NoValue`.

**Derivation.** Start from two stated equations: (1) in a fluidized bed the solids hang in the fluid, so the pressure force on the cross section A balances the weight of the solids less their buoyancy: dp A = V_s (rho_particle - rho_fluid) g. (2) The solids volume is V_s = A H (1 - eps), because (1 - eps) is the fraction of the bed volume A H that the solids fill. Put (2) in (1) and divide by A: dp = H (1 - eps) (rho_particle - rho_fluid) g.

**Source.** Derived in this repository; see the derivation.

## bed_height_at_voidage

**What it calculates.** The height of a bed when its voidage changes and the solids stay.

**Equation.**

```text
H = H0 (1 - eps0) / (1 - eps)
```

**Steps in the code.**

1. Check `height0` > 0 and that `voidage0` and `voidage` are in (0, 1) (`InvalidInput`).
2. Compute height0 * (1 - voidage0) / (1 - voidage), through `value`.

**Valid range and errors.** As in the steps; a result that is not finite gives `NoValue`.

**Derivation.** Start from two stated equations: (1) the solids volume of a bed of cross section A and height H is V_s = A H (1 - eps). (2) The solids volume does not change when the voidage changes. So A H0 (1 - eps0) = A H (1 - eps), and H = H0 (1 - eps0) / (1 - eps).

**Source.** Derived in this repository; see the derivation.

## ergun_minimum_fluidization_reynolds

**What it calculates.** The Reynolds number at minimum fluidization from the Ergun equation with a given voidage.

**Equation.**

```text
Ar = B Re + (B' ) Re^2 form of the code: with m = 1 - eps, b = 150 m / (psi^2 eps^3), q = (7 psi / (150 m)) (Ar / b),   Re = 2 (Ar / b) / (1 + sqrt(1 + q))
```

**Steps in the code.**

1. Check `ar` >= 0, `voidage` in (0, 1), `sphericity` > 0 and at most 1 (`InvalidInput`).
2. Compute m, b and q as in the equation.
3. Return 2 (ar / b) / (1 + sqrt(1 + q)), through `value` (this is the root of the quadratic without a subtraction of close numbers).

**Valid range and errors.** As in the steps.

**Source.** The formula is the commonly quoted form. The cited work was not read, so this repository gives no locator (see docs/bibliography/functions.toml). Publication data: Ergun (1952; not checked).

## wen_yu_minimum_fluidization_reynolds

**What it calculates.** The Reynolds number at minimum fluidization from the Archimedes number by a fit.

**Equation.**

```text
Re = sqrt(33.7^2 + 0.0408 Ar) - 33.7   (written as 0.0408 Ar / (sqrt(33.7^2 + 0.0408 Ar) + 33.7))
```

**Steps in the code.**

1. Check `ar` finite and at least 0 (`InvalidInput` named `ar`).
2. Convert `ar` to `f64`; compute c2 a / (sqrt(c1 c1 + c2 a) + c1) in `f64` (no subtraction of close numbers); round once to `T`.
3. Pass the value through `value`, which returns `NoValue` when it is not finite.

**Valid range and errors.** `ar` not finite or below 0 gives `InvalidInput`; `ar = 0` gives 0. There is no upper end of `ar`.

**Source.** The formula is the commonly quoted form. The cited work was not read, so this repository gives no locator (see docs/bibliography/functions.toml). The constants are fitted and cannot be derived.

## chitester_minimum_fluidization_reynolds

**What it calculates.** The Reynolds number at minimum fluidization from the Archimedes number by a fit.

**Equation.**

```text
Re = sqrt(28.7^2 + 0.0494 Ar) - 28.7   (written as 0.0494 Ar / (sqrt(28.7^2 + 0.0494 Ar) + 28.7))
```

**Steps in the code.**

1. Check `ar` finite and at least 0 (`InvalidInput` named `ar`).
2. Convert `ar` to `f64`; compute c2 a / (sqrt(c1 c1 + c2 a) + c1) in `f64` (no subtraction of close numbers); round once to `T`.
3. Pass the value through `value`, which returns `NoValue` when it is not finite.

**Valid range and errors.** `ar` not finite or below 0 gives `InvalidInput`; `ar = 0` gives 0. There is no upper end of `ar`.

**Source.** The formula is the commonly quoted form. The cited work was not read, so this repository gives no locator (see docs/bibliography/functions.toml). The constants are fitted and cannot be derived.

## grace_minimum_fluidization_reynolds

**What it calculates.** The Reynolds number at minimum fluidization from the Archimedes number by a fit.

**Equation.**

```text
Re = sqrt(27.2^2 + 0.0408 Ar) - 27.2   (written as 0.0408 Ar / (sqrt(27.2^2 + 0.0408 Ar) + 27.2))
```

**Steps in the code.**

1. Check `ar` finite and at least 0 (`InvalidInput` named `ar`).
2. Convert `ar` to `f64`; compute c2 a / (sqrt(c1 c1 + c2 a) + c1) in `f64` (no subtraction of close numbers); round once to `T`.
3. Pass the value through `value`, which returns `NoValue` when it is not finite.

**Valid range and errors.** `ar` not finite or below 0 gives `InvalidInput`; `ar = 0` gives 0. There is no upper end of `ar`.

**Source.** The formula is the commonly quoted form. The cited work was not read, so this repository gives no locator (see docs/bibliography/functions.toml). The constants are fitted and cannot be derived.

## richardson_minimum_fluidization_reynolds

**What it calculates.** The Reynolds number at minimum fluidization from the Archimedes number by a fit.

**Equation.**

```text
Re = sqrt(25.7^2 + 0.0365 Ar) - 25.7   (written as 0.0365 Ar / (sqrt(25.7^2 + 0.0365 Ar) + 25.7))
```

**Steps in the code.**

1. Check `ar` finite and at least 0 (`InvalidInput` named `ar`).
2. Convert `ar` to `f64`; compute c2 a / (sqrt(c1 c1 + c2 a) + c1) in `f64` (no subtraction of close numbers); round once to `T`.
3. Pass the value through `value`, which returns `NoValue` when it is not finite.

**Valid range and errors.** `ar` not finite or below 0 gives `InvalidInput`; `ar = 0` gives 0. There is no upper end of `ar`.

**Source.** No work of the register is named for this function yet. No source text was read. The constants are fitted and cannot be derived.

## saxena_vogel_minimum_fluidization_reynolds

**What it calculates.** The Reynolds number at minimum fluidization from the Archimedes number by a fit.

**Equation.**

```text
Re = sqrt(25.28^2 + 0.0571 Ar) - 25.28   (written as 0.0571 Ar / (sqrt(25.28^2 + 0.0571 Ar) + 25.28))
```

**Steps in the code.**

1. Check `ar` finite and at least 0 (`InvalidInput` named `ar`).
2. Convert `ar` to `f64`; compute c2 a / (sqrt(c1 c1 + c2 a) + c1) in `f64` (no subtraction of close numbers); round once to `T`.
3. Pass the value through `value`, which returns `NoValue` when it is not finite.

**Valid range and errors.** `ar` not finite or below 0 gives `InvalidInput`; `ar = 0` gives 0. There is no upper end of `ar`.

**Source.** No work of the register is named for this function yet. No source text was read. The constants are fitted and cannot be derived.

## babu_minimum_fluidization_reynolds

**What it calculates.** The Reynolds number at minimum fluidization from the Archimedes number by a fit.

**Equation.**

```text
Re = sqrt(25.25^2 + 0.0651 Ar) - 25.25   (written as 0.0651 Ar / (sqrt(25.25^2 + 0.0651 Ar) + 25.25))
```

**Steps in the code.**

1. Check `ar` finite and at least 0 (`InvalidInput` named `ar`).
2. Convert `ar` to `f64`; compute c2 a / (sqrt(c1 c1 + c2 a) + c1) in `f64` (no subtraction of close numbers); round once to `T`.
3. Pass the value through `value`, which returns `NoValue` when it is not finite.

**Valid range and errors.** `ar` not finite or below 0 gives `InvalidInput`; `ar = 0` gives 0. There is no upper end of `ar`.

**Source.** No work of the register is named for this function yet. No source text was read. The constants are fitted and cannot be derived.

## thonglimp_minimum_fluidization_reynolds

**What it calculates.** The Reynolds number at minimum fluidization from the Archimedes number by a fit.

**Equation.**

```text
Re = sqrt(31.6^2 + 0.0425 Ar) - 31.6   (written as 0.0425 Ar / (sqrt(31.6^2 + 0.0425 Ar) + 31.6))
```

**Steps in the code.**

1. Check `ar` finite and at least 0 (`InvalidInput` named `ar`).
2. Convert `ar` to `f64`; compute c2 a / (sqrt(c1 c1 + c2 a) + c1) in `f64` (no subtraction of close numbers); round once to `T`.
3. Pass the value through `value`, which returns `NoValue` when it is not finite.

**Valid range and errors.** `ar` not finite or below 0 gives `InvalidInput`; `ar = 0` gives 0. There is no upper end of `ar`.

**Source.** No work of the register is named for this function yet. No source text was read. The constants are fitted and cannot be derived.

