# Methods of `law`

The choice of a drag law by name. `DragLaw` is an enum; each case calls a function of the drag modules (see the other method files).

## DragLaw::re_max
**What it calculates.** The upper end of the Reynolds number range that the chosen drag law states.
**Equation.**
```text
re_max = the constant of the chosen law (for example STOKES_RE_MAX for Stokes)
```
**Steps in the code.**
1. `match` on the case of the enum.
2. Take the `*_RE_MAX` constant of the module of that law (`drag_basic`, `drag_curve`, `drag_simple` or `drag_shape`).
3. Convert to `T` with `T::from_f64`.
**Valid range and errors.** No input and no error. The values are those of the constants; their source is given where each law is described.
**Definition.** `DragLaw::re_max` is defined as the stated Reynolds range limit of the law that the value names; it adds no number of its own.

## drag_coefficient
**What it calculates.** The drag coefficient of the chosen law at a Reynolds number.
**Equation.**
```text
Cd = Cd_law(re)   (the law-specific parameters come from the enum case)
```
**Steps in the code.**
1. `match` on `law`.
2. Call the function of that law with `re` and the parameters in the case (sphericity, crosswise sphericity, diameter ratio, circularity).
3. Return its result unchanged, errors included.
**Valid range and errors.** Those of the called law.
**Definition.** `drag_coefficient` is defined as the call of the named law; the equation and source of each law are in its own section.

## settling_velocity
**What it calculates.** The terminal velocity of a sphere in a fluid for the chosen drag law.
**Equation.**
```text
Cd(re) re^2 = 4 Ar / 3 ,  v = re mu / (rho_fluid d)     (see terminal_velocity)
```
**Steps in the code.**
1. Call `terminal::terminal_velocity` with the physical inputs, `law.re_max()` as the upper bracket and the closure `|re| drag_coefficient(law, re)`.
2. Return its result.
**Valid range and errors.** Those of `terminal_velocity` and of the law; a Reynolds number above `re_max` gives `OutOfRange`.
**Definition.** `settling_velocity` is defined as the terminal velocity under the chosen law; the derivation of the balance is in the section of `terminal_velocity`.

## drag_coefficient_u
Calls the existing analytic uncertainty form for the selected law. The variant
is an exact setting; all real fields carry `Measured<T>`. The nominal value and
uncertainty policy are inherited unchanged from that form.

## settling_velocity_u
The nominal value is the unchanged plain call in `T`. Physical inputs and real
shape fields are independent measurements. Central differences of the f64 plain
solver give each partial derivative; left and right estimates and two widths
must agree. The variance is `sum((partial_i * std_dev_i)^2)`. Exact inputs are
not varied. A domain edge uses a converged one-sided estimate. A missing finite
slope returns unavailable; a two-standard-deviation domain crossing warns.
