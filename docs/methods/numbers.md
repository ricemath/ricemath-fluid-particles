# Methods of `numbers`

Dimensionless groups. Products and roots go through a private helper `scaled(numerator, denominator, degree)` that returns (product of the numerator factors / product of the denominator factors)^(1/degree), using binary exponents so that the result stays representable. Inputs are SI (m, kg/m^3, Pa s, m/s, m/s^2).

## particle_reynolds_number
**What it calculates.** The Reynolds number of a particle in a fluid.
**Equation.**
```text
Re = rho_fluid |v| d / mu
```
**Steps in the code.**
1. Check `velocity` finite; `diameter`, `rho_fluid`, `mu` > 0 (`InvalidInput`).
2. Return (rho_fluid |v|) * (d / mu) through `value`.
**Valid range and errors.** As in the steps; the sign of `velocity` is dropped. `NoValue` for a result that is not finite.
**Definition.** The particle Reynolds number is defined as rho |v| d / mu.

## packed_bed_reynolds_number
**What it calculates.** The Reynolds number of a packed bed, based on the superficial velocity and 1 - voidage.
**Equation.**
```text
Re = rho_fluid |v| d / (mu (1 - voidage))
```
**Steps in the code.**
1. Check `velocity` finite; `diameter`, `rho_fluid`, `mu` > 0; `voidage` in (0, 1) (`InvalidInput`).
2. Return (rho_fluid |v|) * (d / mu) / (1 - voidage) through `value`.
**Valid range and errors.** As in the steps.
**Definition.** The packed-bed Reynolds number is defined as rho |v| d / (mu (1 - eps)).

## archimedes_number
**What it calculates.** The Archimedes number of a particle.
**Equation.**
```text
Ar = g d^3 rho_fluid |rho_particle - rho_fluid| / mu^2
```
**Steps in the code.**
1. Check `diameter`, `rho_particle`, `rho_fluid`, `mu`, `g` > 0 (`InvalidInput`).
2. q = d / mu; return g d rho_fluid |drho| q q through `value`.
**Valid range and errors.** As in the steps. Equal densities give 0.
**Definition.** The Archimedes number is defined as g d^3 rho_fluid |rho_particle - rho_fluid| / mu^2.

## dimensionless_diameter
**What it calculates.** The dimensionless particle diameter d*.
**Equation.**
```text
d* = ( g rho_fluid |drho| d^3 / mu^2 )^(1/3)  (= Ar^(1/3))
```
**Steps in the code.**
1. Check the five inputs are > 0 (`InvalidInput`).
2. Call `scaled([d, d, d, g, rho_fluid, |drho|], [mu, mu], 3)`; return through `value`.
**Valid range and errors.** As in the steps.
**Definition.** The dimensionless diameter is defined as the cube root of the Archimedes number.

## dimensionless_velocity
**What it calculates.** The dimensionless velocity v*.
**Equation.**
```text
v* = ( rho_fluid^2 |v|^3 / (g mu |drho|) )^(1/3)
```
**Steps in the code.**
1. Check `velocity` finite and the four other inputs > 0 (`InvalidInput`).
2. If the densities are equal, return `NoValue`.
3. Call `scaled([v, v, v, rho_fluid, rho_fluid], [g, mu, |drho|], 3)`; return through `value`.
**Valid range and errors.** As in the steps.
**Definition.** The dimensionless velocity is defined as (rho_fluid^2 v^3 / (g mu drho))^(1/3).

## stokes_number
**What it calculates.** The Stokes number of a particle for a flow length.
**Equation.**
```text
St = rho_particle d^2 |v| / (18 mu L)
```
**Steps in the code.**
1. Check `velocity` finite; `diameter`, `rho_particle`, `mu`, `length` > 0 (`InvalidInput`).
2. Call `scaled([rho_particle, d, d, |v|], [18, mu, L], 1)`; return through `value`.
**Valid range and errors.** As in the steps.
**Definition.** The Stokes number is defined as the ratio of the Stokes relaxation time rho_particle d^2 / (18 mu) to the flow time L / |v|.

## ferguson_church_dimensionless_velocity
**What it calculates.** The dimensionless settling velocity W* from d*, with the constants c1 and c2 of the Ferguson and Church form.
**Equation.**
```text
W* = d*^2 / (c1 + sqrt(0.75 c2 d*^3))
```
**Steps in the code.**
1. Check `d_star` >= 0 and `c1`, `c2` > 0 (`InvalidInput`); `d_star` = 0 returns 0.
2. viscous = d*^2 / c1; inertial = sqrt(d* / (0.75 c2)), both through `scaled`.
3. Return small / (1 + small / large), the same as 1 / (1/viscous + 1/inertial). If a part is not finite, return 1 / (c1 / d*^2 + sqrt(0.75 c2 / d*)) from the resistances.
**Valid range and errors.** As in the steps. The constants `FERGUSON_CHURCH_C1` = 18 and `C2_SMOOTH` 0.4, `C2_NATURAL` 1.0, `C2_ANGULAR` 1.2 are exported.
**Source.** The form is the commonly quoted one and the constants are fitted constants. No source text was read and no work is in the register.
