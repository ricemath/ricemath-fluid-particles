# Methods of `drag_simple`

Simple fits of the drag coefficient of a sphere. `^` is `Float::powf`.

## cheng_drag_coefficient

**What it calculates.** The drag coefficient of a sphere by the fit of Cheng.

**Equation.**

```text
Cd = 24/Re (1 + 0.27 Re)^0.43 - 0.47 (1 - exp(-0.04 Re^0.38))
```

**Steps in the code.**

1. Check the input with `check_reynolds`: `re` finite, `re > 0`, `re <= 2e5`.
2. y = 0.04 Re^0.38.
3. Compute 24/Re (1 + 0.27 Re)^0.43 - 0.47 (-y).exp_m1() (`exp_m1` keeps the small values exact), through `value`.

**Valid range and errors.** `re` must be finite and greater than 0 (`InvalidInput` named `re`). `re` above 2e5 gives `OutOfRange` named `re`; the end of the range is a choice of this crate. A result that is not finite gives `NoValue`.

**Source.** The formula is the commonly quoted form. The cited work was not read, so this repository gives no locator (see docs/bibliography/functions.toml). Publication data: Cheng (2009).

## khan_richardson_drag_coefficient

**What it calculates.** The drag coefficient of a sphere by the fit of Khan and Richardson.

**Equation.**

```text
Cd = (2.49 Re^-0.328 + 0.34 Re^0.067)^3.18
```

**Steps in the code.**

1. Check the input with `check_reynolds`: `re` finite, `re > 0`, `re <= 1e5`.
2. Compute the sum of the two powers, raise it to 3.18, through `value`.

**Valid range and errors.** `re` must be finite and greater than 0 (`InvalidInput` named `re`). `re` above 1e5 gives `OutOfRange` named `re`; the end of the range is a choice of this crate. A result that is not finite gives `NoValue`.

**Source.** The formula is the commonly quoted form. The cited work was not read, so this repository gives no locator (see docs/bibliography/functions.toml). Publication data: Khan and Richardson (1987).

## swamee_ojha_drag_coefficient

**What it calculates.** The drag coefficient of a sphere by the fit of Swamee and Ojha.

**Equation.**

```text
u = 24/Re; R = (130/Re)^0.72 (Re/24)^1.6; B = ((40000/Re)^2 + 1)^-0.25; Q = B (Re/24)^4 / (16 (1+R)^2.5)
Cd = u (1+R)^0.625 (1+Q)^0.25
```

**Steps in the code.**

1. Check the input with `check_reynolds`: `re` finite, `re > 0`, `re <= 1.5e5`.
2. Compute u, R, B and Q.
3. Return u (1+R)^0.625 (1+Q)^0.25 through `value`.

**Valid range and errors.** `re` must be finite and greater than 0 (`InvalidInput` named `re`). `re` above 1.5e5 gives `OutOfRange` named `re`; the end of the range is a choice of this crate. A result that is not finite gives `NoValue`.

**Source.** The formula is the commonly quoted form. The cited work was not read, so this repository gives no locator (see docs/bibliography/functions.toml). Publication data: Swamee and Ojha (1991).

## rouse_drag_coefficient

**What it calculates.** The drag coefficient of a sphere by the fit of Rouse.

**Equation.**

```text
Cd = 24/Re + 3/sqrt(Re) + 0.34
```

**Steps in the code.**

1. Check the input with `check_reynolds`: `re` finite, `re > 0`, `re <= 2e5`.
2. Add the three terms in `T`, through `value`.

**Valid range and errors.** `re` must be finite and greater than 0 (`InvalidInput` named `re`). `re` above 2e5 gives `OutOfRange` named `re`; the end of the range is a choice of this crate. A result that is not finite gives `NoValue`.

**Source.** The formula is the commonly quoted form. The cited work was not read, so this repository gives no locator (see docs/bibliography/functions.toml).

## engelund_hansen_drag_coefficient

**What it calculates.** The drag coefficient of a sphere by the fit of Engelund and Hansen.

**Equation.**

```text
Cd = 24/Re + 1.5
```

**Steps in the code.**

1. Check the input with `check_reynolds`: `re` finite, `re > 0`, `re <= 2e5`.
2. Add 24/`re` and 1.5, through `value`.

**Valid range and errors.** `re` must be finite and greater than 0 (`InvalidInput` named `re`). `re` above 2e5 gives `OutOfRange` named `re`; the end of the range is a choice of this crate. A result that is not finite gives `NoValue`.

**Source.** No work of the register is named for this function yet. No source text was read.

## graf_drag_coefficient

**What it calculates.** The drag coefficient of a sphere by the fit of Graf.

**Equation.**

```text
Cd = 24/Re + 7.3/(1 + sqrt(Re)) + 0.25
```

**Steps in the code.**

1. Check the input with `check_reynolds`: `re` finite, `re > 0`, `re <= 2e5`.
2. Add the three terms, through `value`.

**Valid range and errors.** `re` must be finite and greater than 0 (`InvalidInput` named `re`). `re` above 2e5 gives `OutOfRange` named `re`; the end of the range is a choice of this crate. A result that is not finite gives `NoValue`.

**Source.** No work of the register is named for this function yet. No source text was read.

## mikhailov_freire_drag_coefficient

**What it calculates.** The drag coefficient of a sphere by a rational fit.

**Equation.**

```text
Cd = (3808/681) A / (B Re),  A = 1617933/2030 + Re (178861/1063 + 1219/1084 Re),  B = 77531/422 + Re (13529/976 - Re/71154)
```

**Steps in the code.**

1. Check the input with `check_reynolds`: `re` finite, `re > 0`, `re <= 118300`.
2. Compute A and B by Horner's rule with the ratios of whole numbers converted to `T`.
3. Return 3808/681 * A / B / Re through `value`.

**Valid range and errors.** `re` must be finite and greater than 0 (`InvalidInput` named `re`). `re` above 118300 gives `OutOfRange` named `re`; the end of the range is a choice of this crate. A result that is not finite gives `NoValue`.

**Source.** No work of the register is named for this function yet. No source text was read.

