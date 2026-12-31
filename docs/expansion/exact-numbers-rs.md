# Exact numbers in the Rust source

An exact number has no measurement in it: an integer, a fraction of two integers in a formula, a number that a standard defines, a mathematical constant. It is rounded to the float type one time only.

## The rule

- a. A fraction is two integers and one division in the float type (`1.0 / 3.0`), never `0.3333333333333333`.
- b. Combine exact factors before the rounding: (2/3) * (9/4) is the one fraction 3/2.
- c. Fewest roundings: for 1/q divide by the integer (`x / 3.0`); else multiply by one constant.
- d. An integer exponent is a product or `powi`; 1/2 is `sqrt`, 1/3 is `cbrt`; another fixed p/q is `pow` with the one constant.
- e. A mathematical constant comes from `core::f64::consts`, or it is one constant with 17 significant digits and its exact formula in a comment. A number that a standard defines has all its digits.
- f. A power of ten is `1eN` with N of 0 or more; never a negative power of ten: divide (`x / 1e7`).
- g. A measured, fitted or chosen number is not exact: it is written as the source prints it, with the mark `cited`.

## The marks

`// cited: SOURCE` on the line, or `// cited-begin: SOURCE` to `// cited-end` (rule g); `// exact-ok: REASON` for a tolerance or limit of an algorithm; `// exact-ok-begin: REASON` to `// exact-ok-end` for a table of constants of rule e. A mark with no text stops the check.

## The scope

`tools/exact_scope.txt` has 12 files. This check adds no correction to the other files. They are not in the scope; each has this number of refused literals (for a later task):

| File | Refused literals |
| --- | --- |
| src/uncertain.rs | 67 |
| src/hindered.rs | 52 |
| src/fluid_particle.rs | 35 |
| src/fluidization.rs | 33 |
| src/drag_curve.rs | 32 |
| src/drag_shape.rs | 27 |
| src/drag_shape/uncertain_part.rs | 25 |
| src/drag_simple.rs | 14 |
| src/random_bed.rs | 8 |
| src/packed_bed.rs | 6 |
| src/non_newtonian.rs | 5 |
| src/drag_basic.rs | 2 |
| src/numbers.rs | 2 |
| src/simd/aarch64.rs | 1 |
| src/simd/x86_64.rs | 1 |
