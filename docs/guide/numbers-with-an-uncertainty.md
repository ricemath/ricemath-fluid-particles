# Numbers with an uncertainty

Use this page when you measured an input and want to know how much the result can differ. You get the result and one standard deviation (`std_dev`) for it. If you do not need this, skip the page: the plain calls of the other guides are all you need.

## Without uncertainty nothing changes

The plain call keeps its name, its argument list, its type and its speed. It takes no new argument. You install nothing more. The error messages and the result bits are the same as before.

A measured call is a second, separate call. You choose it only when you want it.

## One type for all ricemath libraries

The measured-value types (`Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable`, `Field`) are the shared types of the ricemath libraries (`ricemath_core::measured`, alias `num_core`), so a measured value can move from one ricemath library to another.

## When to use it

Use a measured call when an input comes from a measurement, for example a Reynolds number read from an instrument. Each input is one pair: the value and its `std_dev`, in the order of the plain function.

`std_dev` is one standard deviation of the input, in the unit of the input. For a temperature it is a difference. A `std_dev` of 0 means the input is exact. If all inputs are exact, the result `std_dev` is 0. A `std_dev` that is negative, infinite or NaN is an error that names `std_dev`.

## Plain call and measured call side by side

The example uses `stokes_drag_coefficient`. It has one input, so you can check it by hand: `Cd = 24 / Re`, and the slope is `-24 / Re^2`.

| Plain | Measured |
|---|---|
| `stokes_drag_coefficient(0.5)` | `stokes_drag_coefficient_u(Measured::new(0.5, 0.01)?)` |

In Rust, the plain call first:

```rust
use ricemath_fluid_particles::stokes_drag_coefficient;

let cd = stokes_drag_coefficient(0.5_f64).unwrap();
println!("{cd}");
```

```text
48
```

The measured call has the same name with the suffix `_u`. The value is the same number, with the same bits.

```rust
use ricemath_fluid_particles::drag_basic::stokes_drag_coefficient_u;
use ricemath_fluid_particles::uncertain::Measured;

let re = Measured::new(0.5_f64, 0.01).unwrap(); // value, std_dev
let cd = stokes_drag_coefficient_u(re).unwrap();
println!("{cd}");
```

```text
48 +/- 0.96
```

Other languages use the same idea. In Perl, `stokes_drag_coefficient( { value => 0.5, std_dev => 0.01 } )`. In C, `rm_measured re = { 0.5, 0.01 };` and `rm_fluidparticles_stokes_drag_coefficient_u`. In Go, the name ends in `U`. In C#, the name is the same and each real argument is `new Measured(0.5, 0.01)`. In Excel, the name ends in `_U`. See the page of your language: [Go](../go.md), [Python](../../python/README.md), [JavaScript](../../wasm/js/README.md), [R](../../r/README.md), [Java](../../java/README.md), [C# and .NET](../../csharp/README.md), [Perl](../perl.md), [MATLAB](../matlab.md), [Ada](../ada.md), [Fortran](../../fortran/README.md), [COBOL](../../cobol/README.md), [C](../c-api.md), [Excel](../excel.md).

For JavaScript, Perl and MATLAB, the inputs count as independent. These languages take no correlation between two inputs.

## A warning

If the value plus or minus two standard deviations leaves the range of the method, you still get the full result. It comes with a warning that names the input. A warning is not a failure, and it is never silent.

```rust
use ricemath_fluid_particles::drag_basic::stokes_drag_coefficient_u;
use ricemath_fluid_particles::uncertain::Measured;

let re = Measured::new(0.99_f64, 0.01).unwrap(); // the range ends at 1
let cd = stokes_drag_coefficient_u(re).unwrap();
println!("{cd}");
```

```text
24.242424242424242 +/- 0.24487297214569942 (warning: near_limit: re)
```

A nominal value outside the range is an error, as in the plain call.

Some functions change their formula at a corner. If two standard deviations reach a corner, you get the result with the same warning. The `std_dev` is then the larger of the values that the two sides of the corner give, plus the step of the value across the corner.

## An output that is unavailable

At a jump, where the value changes by more than the uncertainty can describe, the uncertainty of that output is unavailable. The call says why. Other outputs of the same call are normal. If a function has one output, or no output is left, the call is an error. The page never gives a wrong `+/-`.

What to do: move the input away from the jump, make its `std_dev` smaller, or use the plain call to read the value on each side.

## Correlated inputs

By default the inputs are independent. If two inputs are linked, give a correlation matrix to the `_propagate` form of the function. The matrix is square, symmetric, with 1 on the diagonal. The variance of the output is the sum over i and j of `g[i] g[j] u[i] u[j] r[i][j]`. Here `g` are the partial derivatives, `u` the standard deviations and `r` the correlation matrix. Without a matrix, `r` is the identity.

## The method is first order

The result uses the slope of the function at the nominal point. It is a good guide when the `std_dev` is small against the scale on which the function bends. For a large `std_dev` or a strong curve, the real spread can differ.

## Related

[Guide index](index.md), [function list](../pages/functions.md), [scope of the uncertain forms](../uncertainty-scope.md).
