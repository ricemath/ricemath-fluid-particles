# Methods of `hindered`

Hindered settling of a suspension, the expansion of a fluidized bed and four wall factors. `re` is the Reynolds number of one particle at its terminal velocity; `wall_ratio` is the particle diameter over the vessel diameter.

## richardson_zaki_exponent
**What it calculates.** The exponent n of the Richardson-Zaki relation, with a wall term.
**Equation.**
```text
re < 0.2:   n = 4.65 + 19.5 w
re < 1:     n = (4.35 + 17.5 w) re^-0.03
re < 200:   n = (4.45 + 18 w) re^-0.1
re < 500:   n = 4.45 re^-0.1
else:       n = 2.39          (w = wall_ratio)
```
**Steps in the code.**
1. Check `re` >= 0 and `wall_ratio` >= 0 (`InvalidInput`), then `wall_ratio` < 1 (`InvalidInput`).
2. Compare `re` with the four bounds, each converted with `T::from_f64`, in the order above.
3. Evaluate the branch with `powf`; return it through `value`.
**Valid range and errors.** `re` finite and >= 0; `wall_ratio` in [0, 1). A result that is not finite gives `NoValue`. The branches do not join: the code does not smooth them.
**Source.** The coefficients are fitted constants; fitted constants cannot be derived. The cited work was not read, so this repository gives no locator (see docs/bibliography/functions.toml).

## garside_al_dibouni_exponent
**What it calculates.** The exponent n of the Garside and Al-Dibouni fit, without a wall term.
**Equation.**
```text
a = 0.1 re^0.9
n = (5.1 + 2.7 a) / (1 + a)        (the solution of (5.1 - n) / (n - 2.7) = 0.1 re^0.9)
```
**Steps in the code.**
1. Check `re` >= 0 (`InvalidInput`).
2. a = 0.1 * `powf(re, 0.9)`.
3. Return (5.1 + 2.7 a) / (1 + a) through `value`.
**Valid range and errors.** `re` finite and >= 0. At `re` = 0 the result is 5.1; for large `re` it goes to 2.7.
**Source.** The constants 5.1, 2.7, 0.1 and 0.9 are fitted constants; they cannot be derived. The cited work was not read, so this repository gives no locator (see docs/bibliography/functions.toml).

## rowe_exponent
**What it calculates.** The exponent n of the Rowe fit, without a wall term.
**Equation.**
```text
b = re^0.75
n = (4.7 + 0.41 b) / (1 + 0.175 b)
```
**Steps in the code.**
1. Check `re` >= 0 (`InvalidInput`).
2. b = `powf(re, 0.75)`.
3. Return (4.7 + 0.41 b) / (1 + 0.175 b) through `value`.
**Valid range and errors.** `re` finite and >= 0. At `re` = 0 the result is 4.7; for large `re` it goes to 0.41/0.175 (about 2.34).
**Source.** The constants are fitted constants; they cannot be derived. The cited work was not read, so this repository gives no locator (see docs/bibliography/functions.toml).

## hindered_settling_velocity
**What it calculates.** The settling velocity of a particle in a suspension, from its velocity alone in the fluid.
**Equation.**
```text
v = v_terminal * voidage^n
```
**Steps in the code.**
1. Check `v_terminal` is finite (its sign is kept), `voidage` > 0 and at most 1, and `n` >= 0 (`InvalidInput`, in this order).
2. Return `v_terminal * powf(voidage, n)` through `value`.
**Valid range and errors.** `voidage` is the fluid fraction, not the solids fraction. `voidage` = 1 or `n` = 0 gives `v_terminal`. A result that is not finite gives `NoValue`.
**Source.** The relation is the commonly quoted Richardson-Zaki form. The cited work was not read, so this repository gives no locator (see docs/bibliography/functions.toml).

## expanded_bed_voidage
**What it calculates.** The voidage at which a bed of particles is held at a given fluid velocity.
**Equation.**
```text
voidage = (velocity / v_terminal)^(1/n)
```
**Steps in the code.**
1. Check `velocity` >= 0, `v_terminal` > 0 and `n` > 0 (`InvalidInput`).
2. If `velocity` > `v_terminal`, return `NoValue` (the particles are carried out).
3. Return `powf(velocity / v_terminal, 1/n)` through `value`.
**Valid range and errors.** As in the steps. The result is in [0, 1].
**Derivation.** Start from one stated equation: the hindered velocity relation v = v_terminal e^n, where e is the voidage and n > 0 (see `hindered_settling_velocity`). Divide by v_terminal: e^n = v / v_terminal. Both sides are >= 0 and the map e -> e^n is strictly increasing on [0, inf) for n > 0, so it has one inverse: e = (v / v_terminal)^(1/n). The condition v <= v_terminal is the condition e <= 1.
**Source.** Derived in this repository; see the derivation.

## francis_wall_factor
**What it calculates.** The factor by which the vessel wall slows a settling sphere (the Francis form).
**Equation.**
```text
f = ((1 - w) / (1 - 0.475 w))^4
```
**Steps in the code.**
1. Check `wall_ratio` >= 0 and < 1 (`InvalidInput`).
2. base = (1 - w) / (1 - 0.475 w); square it twice.
3. Return the result through `value`.
**Valid range and errors.** `wall_ratio` in [0, 1). At 0 the result is 1.
**Source.** The formula is the commonly quoted form; no work is in the register for it and no source text was read. The constant 0.475 is a fitted constant.

## haberman_sayre_wall_factor
**What it calculates.** The wall factor of the Haberman and Sayre form.
**Equation.**
```text
f = (1 - 2.105 w + 2.0865 w^3 - 1.7068 w^5 + 0.72603 w^6) / (1 - 0.75857 w^5)
```
**Steps in the code.**
1. Check `wall_ratio` in [0, 1) (`InvalidInput`).
2. Build the numerator by Horner steps in `w`.
3. Divide by 1 - 0.75857 w^5; return through `value`.
**Valid range and errors.** `wall_ratio` in [0, 1). At 0 the result is 1.
**Source.** The formula is the commonly quoted form; no work is in the register for it and no source text was read. The coefficients are fitted or tabulated constants.

## munroe_wall_factor
**What it calculates.** The wall factor of the Munroe form.
**Equation.**
```text
f = 1 - w^1.5
```
**Steps in the code.**
1. Check `wall_ratio` in [0, 1) (`InvalidInput`).
2. Return 1 - `powf(w, 1.5)` through `value`.
**Valid range and errors.** `wall_ratio` in [0, 1).
**Source.** The formula is the commonly quoted form; no work is in the register for it and no source text was read.

## di_felice_wall_factor
**What it calculates.** The wall factor of the Di Felice form, which depends on the Reynolds number.
**Equation.**
```text
x = (3.3 + 0.085 re) / (1 + 0.1 re)
f = ((1 - w) / (1 - 0.33 w))^x
```
**Steps in the code.**
1. Check `re` >= 0, then `wall_ratio` in [0, 1) (`InvalidInput`).
2. Compute x and the base; return `powf(base, x)` through `value`.
**Valid range and errors.** As in the steps. At `wall_ratio` 0 the result is 1.
**Source.** The formula is the commonly quoted form; no work is in the register for it and no source text was read.
