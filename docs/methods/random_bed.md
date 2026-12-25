# Methods of `random_bed`

Mean voidage of a random packed bed of equal spheres in a cylinder, as a function of the ratio d/D of the sphere diameter to the cylinder diameter. Both forms accept 0 < d/D <= 0.5; this is a limit of the crate, not a range read from a paper.

## random_bed_voidage_jeschar
**What it calculates.** The mean voidage by the Jeschar form.
**Equation.**
```text
eps = 0.375 + 0.34 d/D
```
**Steps in the code.**
1. Check `diameter_ratio` > 0 (`InvalidInput`) and <= 0.5 (`OutOfRange`).
2. Return 0.375 + 0.34 * ratio.
**Valid range and errors.** As in the steps; the result is a plain sum with no `NoValue` check.
**Source.** The formula is the commonly quoted form (the module text names Jeschar, 1964); no source text was read and no work is in the register. The constants are fitted constants.

## random_bed_voidage_dixon
**What it calculates.** The mean voidage by the Dixon form.
**Equation.**
```text
eps = 0.4 + 0.05 (d/D) + 0.412 (d/D)^2
```
**Steps in the code.**
1. Check the ratio as for the Jeschar form.
2. linear = 0.05 + 0.412 ratio; return 0.4 + linear * ratio.
**Valid range and errors.** As for the Jeschar form.
**Source.** The formula is the commonly quoted form (the module text names Dixon, 1988); no source text was read and no work is in the register. The constants are fitted constants.
