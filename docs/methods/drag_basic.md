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

**Source.** No work of the register is named for this function yet. No source text was read.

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

