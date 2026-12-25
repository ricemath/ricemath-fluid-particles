# Methods of `uncertain`

The `Measured<T>` type holds a value and its standard deviation; the uncertain forms of the other modules take it. The propagation helpers are not public functions and have no section here.

## Measured::new
**What it calculates.** Makes a measured number from a value and a standard deviation.
**Equation.**
```text
Measured { value, std_dev }
```
**Steps in the code.**
1. If `std_dev` is not finite or is below 0, return `UncertainError::BadStdDev` (its `input` name is empty).
2. Else store both numbers unchanged. `value` is not checked here.
**Valid range and errors.** `std_dev` finite and >= 0.
**Definition.** `Measured::new` is defined as the pair (value, std_dev) with std_dev a finite number that is not negative; it is a data constructor with no formula.

## Measured::exact
**What it calculates.** Makes a measured number with no uncertainty.
**Equation.**
```text
Measured { value, std_dev = 0 }
```
**Steps in the code.** Store `value` and set `std_dev` to 0. No check, no error.
**Valid range and errors.** None.
**Definition.** `Measured::exact` is defined as `Measured::new(value, 0)`, without the check that is not needed for 0.

## Measured::value
**What it calculates.** Returns the stored value.
**Equation.**
```text
value
```
**Steps in the code.** Copy the field `value`.
**Valid range and errors.** None.
**Definition.** `Measured::value` is defined as the field `value` of the pair.

## Measured::std_dev
**What it calculates.** Returns the stored standard deviation.
**Equation.**
```text
std_dev
```
**Steps in the code.** Copy the field `std_dev`.
**Valid range and errors.** None.
**Definition.** `Measured::std_dev` is defined as the field `std_dev` of the pair.
