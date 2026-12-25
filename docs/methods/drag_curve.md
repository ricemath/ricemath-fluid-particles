# Methods of `drag_curve`

Fits of the drag curve of a sphere. All use `s = 24 / Re` and `^` is `Float::powf`.

## clift_gauvin_drag_coefficient

**What it calculates.** The drag coefficient of a sphere over a wide range of Re, by a fit.

**Equation.**

```text
Cd = s (1 + 0.152 Re^0.677) + 0.417 / (1 + 5070 Re^-0.94)
```

**Steps in the code.**

1. Check the input with `check_reynolds`: `re` finite, `re > 0`, `re <= 3e5`.
2. Compute `s`, the viscous factor `1 + 0.152 Re^0.677` and the wake term.
3. Return `s * viscous + wake` through `value`.

**Valid range and errors.** `re` must be finite and greater than 0 (`InvalidInput` named `re`). `re` above 3e5 gives `OutOfRange` named `re`; the end of the range is a choice of this crate. A result that is not finite gives `NoValue`.

**Source.** No work of the register is named for this function yet. No source text was read.

## haider_levenspiel_drag_coefficient

**What it calculates.** The drag coefficient of a sphere by the sphere form of the fit of Haider and Levenspiel.

**Equation.**

```text
Cd = s (1 + 0.1806 Re^0.6459) + 0.4251 Re / (Re + 6880.95)
```

**Steps in the code.**

1. Check the input with `check_reynolds`: `re` finite, `re > 0`, `re <= 2.6e5`.
2. Compute `s`, `1 + 0.1806 Re^0.6459`, and `0.4251 re / (re + 6880.95)` (the form `0.4251 / (1 + 6880.95 / Re)` overflows in `f32` for a small `Re`).
3. Return `s * viscous + wake` through `value`.

**Valid range and errors.** `re` must be finite and greater than 0 (`InvalidInput` named `re`). `re` above 2.6e5 gives `OutOfRange` named `re`; the end of the range is a choice of this crate. A result that is not finite gives `NoValue`.

**Source.** The formula is the commonly quoted form. The cited work was not read, so this repository gives no locator (see docs/bibliography/functions.toml). Publication data of the work: Haider and Levenspiel (1989), see works.toml.

## morrison_drag_coefficient

**What it calculates.** The drag coefficient of a sphere by the fit of Morrison.

**Equation.**

```text
Cd = 24/Re + 2.6 (Re/5) / (1 + (Re/5)^1.52) + 0.411 x^0.06 / (1 + x^8) + Re^0.8 / 461000,   x = Re / 263000
```

**Steps in the code.**

1. Check the input with `check_reynolds`: `re` finite, `re > 0`, `re <= 1e6`.
2. Compute `s`, `a = Re / 5`, `x = Re / 263000`.
3. Compute the three further terms.
4. Add them in the order ((s + second) + third) + fourth, then `value`.

**Valid range and errors.** `re` must be finite and greater than 0 (`InvalidInput` named `re`). `re` above 1e6 gives `OutOfRange` named `re`; the end of the range is a choice of this crate. A result that is not finite gives `NoValue`.

**Source.** The formula is the commonly quoted form. The cited work was not read, so this repository gives no locator (see docs/bibliography/functions.toml). The published term 0.411 x^-7.94 / (1 + x^-8) is written as 0.411 x^0.06 / (1 + x^8) for the same value without overflow.

## almedeij_drag_coefficient

**What it calculates.** The drag coefficient of a sphere by a fit with blended branches (power-sum with exponent 10).

**Equation.**

```text
m = max(a, b, c, d) with a = 24/Re, b = 21 Re^-0.67, c = 4 Re^-0.33, d = 0.4
Cd = m * (1 / (1/s1 + 1/s3) + p4/m^10)^0.1; s1, s3 and p4 are in the steps
```

**Steps in the code.**

1. Check the input with `check_reynolds`: `re` finite, `re > 0`, `re <= 1e6`.
2. Find `m`, the largest of a, b, c and d (it keeps the powers of 10 in range).
3. p1 = sum of (x/m)^10 for x in a, b, c, d; p2 = 1 / ((0.148 Re^0.11)^-10 + 0.5^-10); s1 = p1 + p2 / m^10.
4. s3 = (1.57e8 Re^-1.625 / m)^10; p4 = 1 / ((6e-17 Re^2.63)^-10 + 0.2^-10).
5. sum = 1 / (1/s1 + 1/s3) + p4 / m^10; the result is m * sum^0.1, through `value`.

**Valid range and errors.** `re` must be finite and greater than 0 (`InvalidInput` named `re`). `re` above 1e6 gives `OutOfRange` named `re`; the end of the range is a choice of this crate. A result that is not finite gives `NoValue`.

**Source.** No work of the register is named for this function yet. No source text was read.

## ceylan_drag_coefficient

**What it calculates.** The drag coefficient of a sphere by a fit with five terms.

**Equation.**

```text
Cd = (1 - 0.5 e^0.182) + 10.11 Re^(-2/3) e^(0.952 Re^-0.25) - 0.03859 Re^(-4/3) e^(1.30 Re^-0.5) + 0.037e-4 Re e^(-0.125e-4 Re) - 0.116e-10 Re^2 e^(-0.444e-5 Re)
```

**Steps in the code.**

1. Check the input with `check_reynolds`: `re` finite, `re > 0`, `re <= 1e6`. Then reject `re < 0.1`.
2. Compute the five terms.
3. Add and subtract in the order ((first + second) - third) + fourth) - fifth, then `value`.

**Valid range and errors.** `re` must be finite and greater than 0 (`InvalidInput` named `re`). `re` above 1e6 gives `OutOfRange` named `re`; the end of the range is a choice of this crate. A result that is not finite gives `NoValue`. `re` below 0.1 gives `OutOfRange` named `re`.

**Source.** No work of the register is named for this function yet. No source text was read.

