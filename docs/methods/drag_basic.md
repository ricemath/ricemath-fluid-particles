# Methods of `drag_basic`

Laws of the drag coefficient of a sphere at low Reynolds number.

## stokes_drag_coefficient
**What it calculates.** The drag coefficient `Cd` of a sphere in slow flow (Stokes' law).
**Equation.**
```text
Cd = 24 / Re   (Cd and Re without unit)
```
**Steps in the code.**
1. Check the input with `check_reynolds`: `re` finite, `re > 0`, `re <= 1`.
2. Divide 24 by `re` in the type `T`.
3. Pass the value through `value`, which returns `NoValue` when it is not finite.
**Valid range and errors.** `re` must be finite and greater than 0 (`InvalidInput` named `re`). `re` above 1 gives `OutOfRange` named `re`; the end of the range is a choice of this crate. A result that is not finite gives `NoValue`.
**Derivation.** Start from the creeping-flow equations: for a sphere of radius R = d/2 in a uniform stream U the stream function psi = f(r) sin^2 t (t is the angle from the flow direction) must satisfy E^4 psi = 0, where E^2 psi = (f'' - 2 f / r^2) sin^2 t for this form; no slip means f(R) = 0 and f'(R) = 0; far away psi -> U r^2 sin^2 t / 2. Step 1: E^4 psi = 0 for f = r^m gives (m(m-1) - 2)((m-2)(m-3) - 2) = 0, so m = 2, -1, 4, 1. The far field allows only r^2, r and 1/r, so f = U r^2/2 + A r + B / r. Step 2: f(R) = 0 gives U R^2/2 + A R + B / R = 0, and f'(R) = 0 gives U R + A - B / R^2 = 0. Step 3: eliminate B: B = -U R^3/2 - A R^2, so U R + A + U R/2 + A = 0 and A = -3 U R/4, B = U R^3/4. So f = (U r^2/2)(1 - 3 R/(2 r) + R^3/(2 r^3)). Step 4: the momentum equation gives the surface pressure p = p_inf - (3/2) mu U R cos t / r^2 at r = R, and the surface shear stress has the size (3/2) mu U sin t / R. Step 5: the force along the stream is the integral over the surface (dS = 2 pi R^2 sin t dt): the pressure part is (3/2)(mu U / R) 2 pi R^2 integral(cos^2 t sin t dt) = 3 pi mu U R (2/3) = 2 pi mu U R, and the shear part is (3/2)(mu U / R) 2 pi R^2 integral(sin^3 t dt) = 3 pi mu U R (4/3) = 4 pi mu U R. The sum is F = 6 pi mu U R = 3 pi mu d U. Step 6: Cd = F / ((1/2) rho U^2 pi d^2 / 4) = 3 pi mu d U * 8 / (pi d^2 rho U^2) = 24 mu / (rho U d) = 24 / Re with Re = rho U d / mu, the formula of the code. The creeping-flow equations drop the inertia terms, so the formula is an approximation for small Re; the limit re <= 1 is a choice of this crate.

## oseen_drag_coefficient
**What it calculates.** The drag coefficient of a sphere with the first correction of Oseen.
**Equation.**
```text
Cd = 24 / Re + 4.5   (the same as 24/Re * (1 + 3 Re / 16))
```
**Steps in the code.**
1. Check the input with `check_reynolds`: `re` finite, `re > 0`, `re <= 5`.
2. Add 24 / `re` and 4.5 in the type `T`.
3. Pass the value through `value`, which returns `NoValue` when it is not finite.
**Valid range and errors.** `re` must be finite and greater than 0 (`InvalidInput` named `re`). `re` above 5 gives `OutOfRange` named `re`; the end of the range is a choice of this crate. A result that is not finite gives `NoValue`.
**Source.** No work of the register is named for this function yet. No source text was read.

## schiller_naumann_drag_coefficient
**What it calculates.** The drag coefficient of a sphere by the correlation of Schiller and Naumann.
**Equation.**
```text
Cd = 24 / Re * (1 + 0.15 Re^0.687)
```
**Steps in the code.**
1. Check the input with `check_reynolds`: `re` finite, `re > 0`, `re <= 1000`.
2. Convert `re` to `f64`; compute 24 / r * (1 + 0.15 * pow(r, 0.687)) with `libm::pow` in `f64`; round once to `T`.
3. Pass the value through `value`, which returns `NoValue` when it is not finite.
**Valid range and errors.** `re` must be finite and greater than 0 (`InvalidInput` named `re`). `re` above 1000 gives `OutOfRange` named `re`; the end of the range is a choice of this crate. A result that is not finite gives `NoValue`.
**Source.** No work of the register is named for this function yet. No source text was read.

