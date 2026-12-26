# Methods of `drag_shape`

Drag of a sphere with a viscous inside, and of grains that are not round. `p` is the sphericity.

## hadamard_rybczynski_factor
**What it calculates.** The factor that the drag of a fluid sphere has over the drag of a solid sphere in Stokes flow.
**Equation.**
```text
f = (2/3 + k) / (1 + k),   k = mu_particle / mu_fluid
```
**Steps in the code.**
1. Check that `viscosity_ratio` is finite and at least 0 (`check_non_negative`).
2. Compute (2/3 + k) / (1 + k) in `T`, through `value`.
**Valid range and errors.** `viscosity_ratio` not finite or below 0 gives `InvalidInput`; a result that is not finite gives `NoValue`.
**Derivation.** Start from the creeping-flow equations for a fluid sphere of radius R = d/2 and viscosity mu_p in a stream U of a fluid with viscosity mu; k = mu_p / mu. Write psi = f(r) sin^2 t as in `stokes_drag_coefficient`. Outside f = U r^2/2 + A r + B / r. Inside (finite at r = 0) f = C r^2 + D r^4. Step 1, no flow through the surface: f_out(R) = 0 and f_in(R) = 0, so U R^2/2 + A R + B / R = 0 and C = -D R^2. Step 2, equal tangential speed: f'_out(R) = f'_in(R), so U R + A - B / R^2 = 2 C R + 4 D R^3 = 2 D R^3. Step 3, equal shear stress: with u_r = 0 on the surface the stress is proportional to mu (f'' - 2 f' / r) / r, so mu (f_out'' - 2 f_out' / R) = mu_p (f_in'' - 2 f_in' / R). The left bracket is -U - 2 A / R + 4 B / R^3 and the right bracket is 6 D R^2. Step 4: from step 1, B = -U R^3/2 - A R^2; step 2 becomes 3 U R/2 + 2 A = 2 D R^3; the bracket on the left becomes -3 U - 6 A / R, so step 3 gives D R^3 = -(U R/2 + A) / k. Equate the two forms of D R^3: k (3 U R/4 + A) + U R/2 + A = 0, so A = -(U R/4)(3 k + 2) / (1 + k). Step 5: the force comes from the r-term (the Stokeslet) of the far field, F = -8 pi mu A (for the solid sphere A = -3 U R/4 gives 6 pi mu U R, the Stokes force). So F = 2 pi mu U R (3 k + 2)/(1 + k) = 3 pi mu d U (2/3 + k)/(1 + k). The ratio to the Stokes force is f = (2/3 + k)/(1 + k). Limits: k -> infinity gives f = 1 (Stokes); k = 0 gives f = 2/3.

## hadamard_rybczynski_drag_coefficient
**What it calculates.** The drag coefficient of a fluid sphere in Stokes flow.
**Equation.**
```text
Cd = f * 24 / Re
```
**Steps in the code.**
1. Check the input with `check_reynolds`: `re` finite, `re > 0`, `re <= 1`.
2. Compute the factor `f` of `hadamard_rybczynski_factor`.
3. Multiply by `stokes_drag_coefficient(re)`, through `value`.
**Valid range and errors.** `re` must be finite and greater than 0 (`InvalidInput` named `re`). `re` above 1 gives `OutOfRange` named `re`; the end of the range is a choice of this crate. A result that is not finite gives `NoValue`. The errors of the viscosity ratio are those of the factor.
**Derivation.** Start from the creeping-flow equations for a fluid sphere of radius R = d/2 and viscosity mu_p in a stream U of a fluid with viscosity mu; k = mu_p / mu. Write psi = f(r) sin^2 t as in `stokes_drag_coefficient`. Outside f = U r^2/2 + A r + B / r. Inside (finite at r = 0) f = C r^2 + D r^4. Step 1, no flow through the surface: f_out(R) = 0 and f_in(R) = 0, so U R^2/2 + A R + B / R = 0 and C = -D R^2. Step 2, equal tangential speed: f'_out(R) = f'_in(R), so U R + A - B / R^2 = 2 C R + 4 D R^3 = 2 D R^3. Step 3, equal shear stress: with u_r = 0 on the surface the stress is proportional to mu (f'' - 2 f' / r) / r, so mu (f_out'' - 2 f_out' / R) = mu_p (f_in'' - 2 f_in' / R). The left bracket is -U - 2 A / R + 4 B / R^3 and the right bracket is 6 D R^2. Step 4: from step 1, B = -U R^3/2 - A R^2; step 2 becomes 3 U R/2 + 2 A = 2 D R^3; the bracket on the left becomes -3 U - 6 A / R, so step 3 gives D R^3 = -(U R/2 + A) / k. Equate the two forms of D R^3: k (3 U R/4 + A) + U R/2 + A = 0, so A = -(U R/4)(3 k + 2) / (1 + k). Step 5: the force comes from the r-term (the Stokeslet) of the far field, F = -8 pi mu A (for the solid sphere A = -3 U R/4 gives 6 pi mu U R, the Stokes force). So F = 2 pi mu U R (3 k + 2)/(1 + k) = 3 pi mu d U (2/3 + k)/(1 + k). The ratio to the Stokes force is f = (2/3 + k)/(1 + k). Limits: k -> infinity gives f = 1 (Stokes); k = 0 gives f = 2/3.
The drag coefficient is Cd = F / ((1/2) rho U^2 pi d^2 / 4) = f * 24 / Re, as in `stokes_drag_coefficient`.

## hadamard_rybczynski_terminal_velocity
**What it calculates.** The steady fall speed of a fluid sphere in Stokes flow.
**Equation.**
```text
v = v_Stokes / f,   f as in the factor with k = mu_particle / mu
```
**Steps in the code.**
1. Check `diameter`, `rho_particle`, `rho_fluid`, `mu`, `g` are positive and `mu_particle` is not negative.
2. k = mu_particle / mu; when k is infinite the factor is 1 (a solid sphere), else `hadamard_rybczynski_factor(k)`.
3. Get `v_Stokes` from `stokes_terminal_velocity`.
4. speed = v_Stokes / f; compute Re = rho_fluid speed diameter / mu; if Re > 1 return `OutOfRange` named `re`.
5. Return the speed through `value`.
**Valid range and errors.** Inputs that are not positive (or `mu_particle` below 0) give `InvalidInput`; Re above 1 gives `OutOfRange` named `re`; a result that is not finite gives `NoValue`.
**Derivation.** Start from the creeping-flow equations for a fluid sphere of radius R = d/2 and viscosity mu_p in a stream U of a fluid with viscosity mu; k = mu_p / mu. Write psi = f(r) sin^2 t as in `stokes_drag_coefficient`. Outside f = U r^2/2 + A r + B / r. Inside (finite at r = 0) f = C r^2 + D r^4. Step 1, no flow through the surface: f_out(R) = 0 and f_in(R) = 0, so U R^2/2 + A R + B / R = 0 and C = -D R^2. Step 2, equal tangential speed: f'_out(R) = f'_in(R), so U R + A - B / R^2 = 2 C R + 4 D R^3 = 2 D R^3. Step 3, equal shear stress: with u_r = 0 on the surface the stress is proportional to mu (f'' - 2 f' / r) / r, so mu (f_out'' - 2 f_out' / R) = mu_p (f_in'' - 2 f_in' / R). The left bracket is -U - 2 A / R + 4 B / R^3 and the right bracket is 6 D R^2. Step 4: from step 1, B = -U R^3/2 - A R^2; step 2 becomes 3 U R/2 + 2 A = 2 D R^3; the bracket on the left becomes -3 U - 6 A / R, so step 3 gives D R^3 = -(U R/2 + A) / k. Equate the two forms of D R^3: k (3 U R/4 + A) + U R/2 + A = 0, so A = -(U R/4)(3 k + 2) / (1 + k). Step 5: the force comes from the r-term (the Stokeslet) of the far field, F = -8 pi mu A (for the solid sphere A = -3 U R/4 gives 6 pi mu U R, the Stokes force). So F = 2 pi mu U R (3 k + 2)/(1 + k) = 3 pi mu d U (2/3 + k)/(1 + k). The ratio to the Stokes force is f = (2/3 + k)/(1 + k). Limits: k -> infinity gives f = 1 (Stokes); k = 0 gives f = 2/3.
At the terminal speed the force F = 3 pi mu d v f (v the speed) equals the weight less the buoyancy, (pi/6) d^3 (rho_particle - rho_fluid) g. So v = (rho_particle - rho_fluid) g d^2 / (18 mu f) = v_Stokes / f, with v_Stokes the Stokes terminal speed (`stokes_terminal_velocity`).

## haider_levenspiel_shape_drag_coefficient
**What it calculates.** The drag coefficient of a grain of sphericity `p` by the fit of Haider and Levenspiel.
**Equation.**
```text
Cd = 24/Re (1 + A Re^B) + C Re / (Re + D)
A = exp(2.3288 - 6.4581 p + 2.4486 p^2),  B = 0.0964 + 0.5565 p
C = exp(4.905 - 13.8944 p + 18.4222 p^2 - 10.2599 p^3),  D = exp(1.4681 + 12.2584 p - 20.7322 p^2 + 15.8855 p^3)
```
**Steps in the code.**
1. Check the input with `check_reynolds`: `re` finite, `re > 0`, `re <= 2.6e5`.
2. Check the sphericity: finite, greater than 0, at most 1 (`InvalidInput`), and at least 0.026 (`OutOfRange`).
3. Compute A, B, C and D with Horner's rule and `exp`.
4. Return the formula through `value`.
**Valid range and errors.** `re` must be finite and greater than 0 (`InvalidInput` named `re`). `re` above 2.6e5 gives `OutOfRange` named `re`; the end of the range is a choice of this crate. A result that is not finite gives `NoValue`. The sphericity is checked as in the steps.
**Source.** The formula is the commonly quoted form. The cited work was not read, so this repository gives no locator (see docs/bibliography/functions.toml). Publication data: Haider and Levenspiel (1989). The fitted coefficients cannot be derived.

## ganser_drag_coefficient
**What it calculates.** The drag coefficient of a grain by the correlation of Ganser.
**Equation.**
```text
w = sqrt(p); K1 = 3 w / (w + 2); K2 = 10^(1.8148 (-log10 p)^0.5743); r = Re K1 K2
Cd = K2 (24/r (1 + 0.1118 r^0.6567) + 0.4305 r / (r + 3305))
```
**Steps in the code.**
1. Check the input with `check_reynolds`: `re` finite, `re > 0`, `re <= 1e5`.
2. Check the sphericity: finite, greater than 0, at most 1 (`InvalidInput`), and at least 0.1 (`OutOfRange`).
3. Compute K1, K2 and r.
4. Return the formula through `value`.
**Valid range and errors.** `re` must be finite and greater than 0 (`InvalidInput` named `re`). `re` above 1e5 gives `OutOfRange` named `re`; the end of the range is a choice of this crate. A result that is not finite gives `NoValue`. The sphericity is checked as in the steps.
**Source.** The formula is the commonly quoted form. The cited work was not read, so this repository gives no locator (see docs/bibliography/functions.toml). Publication data: Ganser (1993).

## holzer_sommerfeld_drag_coefficient
**What it calculates.** The drag coefficient of a grain by the correlation of Holzer and Sommerfeld.
**Equation.**
```text
Cd = 8/(Re sqrt(pc)) + 16/(Re sqrt(p)) + 3/(sqrt(Re) p^0.75) + 0.42 * 10^(0.4 (-log10 p)^0.2) / pc
```
**Steps in the code.**
1. Check the input with `check_reynolds`: `re` finite, `re > 0`, `re <= 3e5`.
2. Check that `sphericity` p and `crosswise_sphericity` pc are finite, greater than 0 and at most 1 (`InvalidInput`).
3. Compute the shape factor 10^(0.4 (-log10 p)^0.2).
4. Add the four terms, through `value`.
**Valid range and errors.** `re` must be finite and greater than 0 (`InvalidInput` named `re`). `re` above 3e5 gives `OutOfRange` named `re`; the end of the range is a choice of this crate. A result that is not finite gives `NoValue`. Each sphericity is checked as in the steps.
**Source.** The formula is the commonly quoted form. The cited work was not read, so this repository gives no locator (see docs/bibliography/functions.toml). Publication data: Holzer and Sommerfeld (2008).

## tran_cong_drag_coefficient
**What it calculates.** The drag coefficient of a grain by the correlation of Tran-Cong and others.
**Equation.**
```text
x = r Re; Cd = 24 r / Re (1 + 0.15 x^0.687 / sqrt(c)) + 0.42 r^2 / (sqrt(c) (1 + 42500 x^-1.16))   (r = diameter_ratio, c = circularity)
```
**Steps in the code.**
1. Check the input with `check_reynolds`: `re` finite, `re > 0`, `re <= 1500`.
2. Check that `diameter_ratio` is finite and greater than 0, and `circularity` is finite, greater than 0 and at most 1 (`InvalidInput`).
3. Compute x, sqrt(c) and the two terms.
4. Return their sum through `value`.
**Valid range and errors.** `re` must be finite and greater than 0 (`InvalidInput` named `re`). `re` above 1500 gives `OutOfRange` named `re`; the end of the range is a choice of this crate. A result that is not finite gives `NoValue`. The other inputs are checked as in the steps.
**Source.** The formula is the commonly quoted form. The cited work was not read, so this repository gives no locator (see docs/bibliography/functions.toml). Publication data: Tran-Cong, Gay and Michaelides (2004).

