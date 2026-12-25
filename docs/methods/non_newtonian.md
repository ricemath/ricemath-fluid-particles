# Methods of `non_newtonian`

A sphere in a power-law fluid in creeping flow. The fluid law is shear stress = K (shear rate)^n; `consistency` is K and `flow_index` is n. Two factors X(n) are given, `amu` and `kmy`. The crate accepts 0.1 <= n <= 1 and Re <= 1; these are limits of the crate, not ranges read from a paper.

## power_law_particle_reynolds_number
**What it calculates.** The Reynolds number of a sphere in a power-law fluid.
**Equation.**
```text
Re = rho_fluid |v|^(2 - n) d^n / K
```
**Steps in the code.**
1. Check that `|velocity|` is a number that is not negative (so a NaN fails; the sign is dropped), then `diameter`, `rho_fluid`, `consistency`, `flow_index` > 0 (`InvalidInput`).
2. Compute |v|^(2 - n) with `powf`, and d^n.
3. Return (rho_fluid / K) * |v|^(2 - n) * d^n through `value`.
**Valid range and errors.** `flow_index` is any positive number here (the 0.1 to 1 limit applies to the drag and velocity functions). The sign of `velocity` is dropped.
**Definition.** This Reynolds number is defined as rho v^(2-n) d^n / K. With n = 1 it is the usual rho v d / mu with mu = K.

## power_law_drag_coefficient_amu
**What it calculates.** The drag coefficient Cd = 24 X(n) / Re with the factor X of the amu form.
**Equation.**
```text
X(n) = 3^(1.5 (n - 1)) (33 n^4 - 63 n^3 - 11 n^2 + 97 n + 16) / (4 n (n + 1) (n + 2) (2 n + 1))
Cd = 24 X(n) / Re
```
**Steps in the code.**
1. `check_reynolds(re, 1.0)`: `re` > 0 and at most 1 (`InvalidInput`, `OutOfRange`).
2. `check_flow_index`: n > 0 (`InvalidInput`) and 0.1 <= n <= 1 (`OutOfRange`).
3. Compute the factor with the polynomial by Horner steps (a common factor n of the numerator and of n^2 is cancelled) and return 24 X / re through `value`.
**Valid range and errors.** As in the steps. X(1) = 1, so Cd = 24/Re (Stokes).
**Source.** The factor is a published form that is commonly quoted (the module text names Acharya, Mashelkar and Ulbrecht, 1976). No source text was read and no work is in the register, so this repository gives no locator.

## power_law_drag_coefficient_kmy
**What it calculates.** The drag coefficient Cd = 24 X(n) / Re with the factor X of the kmy form.
**Equation.**
```text
X(n) = 3^(1.5 (n - 1)) (2 + 29 n - 22 n^2) / (n (n + 2) (2 n + 1))
Cd = 24 X(n) / Re
```
**Steps in the code.** As for the amu form (the same range checks), with the kmy factor.
**Valid range and errors.** As for the amu form. X(1) = 1.
**Source.** The factor is a published form that is commonly quoted (the module text names Kawase and Moo-Young, 1986). No source text was read and no work is in the register, so this repository gives no locator.

## power_law_terminal_velocity_amu
**What it calculates.** The terminal velocity of a sphere in a power-law fluid with the factor X of the amu form.
**Equation.**
```text
v = ( g (rho_particle - rho_fluid) d^(n+1) / (18 X(n) K) )^(1/n)
```
**Steps in the code.**
1. Check `diameter`, `rho_particle`, `rho_fluid`, `consistency`, `g` > 0 and the flow index; reject `rho_particle < rho_fluid` (`InvalidInput`).
2. base = g (rho_particle - rho_fluid) / K * d^(n+1) / (18 X); speed = `powf(base, 1/n)` through `value`.
3. Compute Re at that speed; if Re > 1, return `OutOfRange` named `diameter`.
**Valid range and errors.** As in the steps. The result is a speed (no sign). It follows from the force balance with Cd = 24 X / Re: Cd rho v^2 = (4/3) g d (rho_particle - rho_fluid) gives K 24 X v^n / d^n = (4/3) g d drho.
**Source.** The velocity rests on the factor X, which is published and was not read; so this function is not complete. No work is in the register for it.

## power_law_terminal_velocity_kmy
**What it calculates.** The same terminal velocity with the factor X of the kmy form.
**Equation.** As for the amu form, with the kmy X(n).
**Steps in the code.** The same function `terminal` with the kmy factor.
**Valid range and errors.** As for the amu form.
**Source.** As for the kmy drag coefficient: not read, no work in the register.

## gravity_yield_number
**What it calculates.** The ratio of the yield stress to the gravity stress of a sphere.
**Equation.**
```text
Y_g = tau_y / (g d |rho_particle - rho_fluid|)
```
**Steps in the code.**
1. Check `yield_stress` >= 0 and `diameter`, `rho_particle`, `rho_fluid`, `g` > 0 (`InvalidInput`).
2. Reject equal densities (`InvalidInput` named `rho_particle`).
3. Return tau_y / (g d drho) through `value`.
**Valid range and errors.** As in the steps.
**Definition.** The gravity yield number is defined as the dimensionless group tau_y / (g d drho) (tau_y in Pa, g in m/s^2, d in m, densities in kg/m^3).
