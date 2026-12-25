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

**Source.** The formula is the commonly quoted form. The cited work was not read, so this repository gives no locator (see docs/bibliography/functions.toml).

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

**Source.** The formula is the commonly quoted form. The cited work was not read, so this repository gives no locator (see docs/bibliography/functions.toml).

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

**Source.** The formula is the commonly quoted form. The cited work was not read, so this repository gives no locator (see docs/bibliography/functions.toml).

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

