# Methods of `fluid_particle`

Numbers and laws for bubbles, drops and fluid particles.

## eotvos_number
**What it calculates.** The Eotvos number: the weight of a particle of diameter d against its surface tension.
**Equation.**
```text
Eo = g |rho_particle - rho_fluid| d^2 / sigma
```
**Steps in the code.**
1. Check `diameter`, then the densities (positive; the difference is taken in absolute value), `surface_tension` and `g` (positive): `InvalidInput`.
2. Compute g * drho * d * (d / sigma) in `T`, through `value`.
**Valid range and errors.** Inputs that are not finite and positive give `InvalidInput`; a result that is not finite gives `NoValue`.
**Definition.** The Eotvos number is defined as the dimensionless group g (rho_particle - rho_fluid) d^2 / sigma (g in m/s^2, densities in kg/m^3, d in m, sigma in N/m).
**Source.** No source: Eo is defined by the formula above.

## morton_number
**What it calculates.** The Morton number of a particle and a fluid.
**Equation.**
```text
Mo = g |rho_particle - rho_fluid| mu^4 / (rho_fluid^2 sigma^3)
```
**Steps in the code.**
1. Check the densities, `mu`, `surface_tension` and `g` (positive).
2. a = mu / sigma; b = mu / rho_fluid.
3. Compute g * (drho / sigma) * a^2 * b^2, through `value`.
**Valid range and errors.** Inputs that are not finite and positive give `InvalidInput`; a result that is not finite gives `NoValue`.
**Definition.** The Morton number is defined as the dimensionless group g (rho_particle - rho_fluid) mu^4 / (rho_fluid^2 sigma^3); the code gives g (drho/sigma) (mu/sigma)^2 (mu/rho_fluid)^2, which is the same.
**Source.** No source: Mo is defined by the formula above.

## mendelson_bubble_velocity
**What it calculates.** The rise speed of a large bubble from the wave formula.
**Equation.**
```text
v = sqrt(2 sigma / (rho_fluid d) + g d / 2)
```
**Steps in the code.**
1. Check `diameter`, `rho_fluid`, `surface_tension`, `g` (positive).
2. Compute the square root of 2 sigma / rho / d + g d / 2, through `value`.
**Valid range and errors.** Inputs that are not finite and positive give `InvalidInput`; a result that is not finite gives `NoValue`.
**Derivation.** Start from the dispersion relation of a gravity and capillary wave on deep water of linear wave theory: w^2 = g q + sigma q^3 / rho_fluid, where q = 2 pi / L is the wave number and L the wave length (the density of the gas is neglected). The phase speed is c = w / q, so c^2 = g / q + sigma q / rho_fluid. Put q = 2 pi / L: c^2 = g L / (2 pi) + 2 pi sigma / (rho_fluid L). The model of the code is an assumption: the rise speed of a large bubble equals the wave speed with the wave length taken as the circumference of the bubble, L = pi d. This is an analogy, not a result of the theory. Then c^2 = g d / 2 + 2 sigma / (rho_fluid d), and v = c = sqrt(2 sigma / (rho_fluid d) + g d / 2), the formula of the code.

## davies_taylor_bubble_velocity
**What it calculates.** The rise speed of a spherical-cap bubble.
**Equation.**
```text
v = (2/3) sqrt(g R)   (R = the radius of curvature of the nose)
```
**Steps in the code.**
1. Check `curvature_radius` and `g` (positive).
2. Compute 2 sqrt(g R) / 3, through `value`.
**Valid range and errors.** Inputs that are not finite and positive give `InvalidInput`.
**Derivation.** Start from two stated equations. (1) Seen from the bubble, a fluid stream of speed U meets the nose; near the nose the flow is the potential flow round a sphere of radius R, whose speed on the surface is q = (3/2) U sin t (t is the angle from the stagnation point at the nose). (2) The pressure inside the bubble is constant, so on the free surface Bernoulli's equation gives (1/2) rho q^2 = rho g z, where z = R (1 - cos t) is the depth below the nose. Put (1) in (2): (9/8) U^2 sin^2 t = g R (1 - cos t), that is (9/4) U^2 sin^2 t = 2 g R (1 - cos t). For t -> 0 use sin^2 t = t^2 and 1 - cos t = t^2/2 (leading terms): (9/4) U^2 t^2 = g R t^2, so U^2 = 4 g R / 9 and U = (2/3) sqrt(g R), the formula of the code. The relation holds near the nose only; the code takes it as the rise speed of the cap.

## bubble_drag_coefficient_tomiyama_clean
**What it calculates.** The drag coefficient of a bubble in a pure system.
**Equation.**
```text
Cd = max( min(16/Re (1 + 0.15 Re^0.687), 48/Re), (8/3) Eo / (Eo + 4) )
```
**Steps in the code.**
1. Check `re` > 0 and `eotvos` >= 0 (`InvalidInput`).
2. viscous = 16/Re (1 + 0.15 Re^0.687); take the smaller of it and 48/Re.
3. Take the larger of that and 8/3 Eo/(Eo + 4), through `value`.
**Valid range and errors.** `re` not positive or `eotvos` negative or not finite gives `InvalidInput`; there is no upper end of Re.
**Source.** No work of the register is named for this function yet. No source text was read.

## bubble_drag_coefficient_tomiyama_contaminated
**What it calculates.** The drag coefficient of a bubble in a contaminated system.
**Equation.**
```text
Cd = max( 24/Re (1 + 0.15 Re^0.687), (8/3) Eo / (Eo + 4) )
```
**Steps in the code.**
1. Check `re` > 0 and `eotvos` >= 0 (`InvalidInput`).
2. viscous = 24/Re (1 + 0.15 Re^0.687) (no cap).
3. Take the larger of it and 8/3 Eo/(Eo + 4), through `value`.
**Valid range and errors.** As for the clean case.
**Source.** No work of the register is named for this function yet. No source text was read.

## distorted_drag_coefficient_ishii_zuber
**What it calculates.** The drag coefficient of a distorted bubble.
**Equation.**
```text
Cd = (2/3) sqrt(Eo)
```
**Steps in the code.**
1. Check `eotvos` > 0 (`InvalidInput`).
2. Compute 2 sqrt(Eo) / 3, through `value`.
**Valid range and errors.** `eotvos` not finite or not positive gives `InvalidInput`.
**Source.** No work of the register is named for this function yet. No source text was read.

## grace_terminal_velocity
**What it calculates.** The terminal speed of a bubble or drop by a correlation in Eo, Mo and a group H.
**Equation.**
```text
H = (4/3) Eo Mo^-0.149 (mu / 0.0009)^-0.14; J = 0.94 H^0.757 (H <= 59.3) or 3.42 H^0.441 (H > 59.3)
Re = Mo^-0.149 (J - 0.857); v = mu / (rho_fluid d) Re
```
**Steps in the code.**
1. Compute Eo (`eotvos_number`) and Mo (`morton_number`); their errors are returned.
2. Reject Mo <= 0 (`InvalidInput` named `rho_particle`) and Mo >= 1e-3 (`OutOfRange` named `mu`).
3. Compute H; reject Eo >= 40 or H <= 2 (`OutOfRange` named `diameter`).
4. Choose J by H (59.3 is the switch).
5. Compute Re; reject Re <= 0.1 (`OutOfRange` named `diameter`).
6. Return mu / rho_fluid / d * Re through `value`.
**Valid range and errors.** The ranges are Mo below 1e-3, Eo below 40, H above 2 and Re above 0.1; see the steps for the errors.
**Source.** No work of the register is named for this function yet. No source text was read.

