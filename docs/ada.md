# Ada package

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-particles/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-particles/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-particles/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-particles/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-particles/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-particles/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-particles/blob/main/cobol/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-particles/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-particles/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library calculates how small particles move through a fluid. A fluid is a gas or a liquid. For example, you can ask how fast a grain of sand sinks in a river, or how much drag a drop feels. This page tells you how to call the library from Ada 2022. The Alire index shows the same text for `ricemath_fluid_particles`.

The Ada package is a native port. It has no C code and no other library. It gives the same results as the Rust crate, up to rounding.

## Install

The crate is not in the Alire index yet. Make a copy of this repository, then add the crate from the copy:

```sh
alr with ricemath_fluid_particles --use=<path of the copy>/ada
```

Or, from a copy of the repository, add the project file to your own project file and build with `gprbuild`:

```ada
with "ada/ricemath_fluid_particles.gpr";
```

Use GNAT with Ada 2022 and Alire 2 or newer. The version of the crate is `0.1.1`.

## How to call it

Each package is generic. Give it a floating point type and an instance of `Ricemath_Fluid_Particles.Numerics`. Use `Float` or `Long_Float`. Both types work.

```ada
package N is new Ricemath_Fluid_Particles.Numerics (Long_Float);
package Basic is new Drag_Basic (Long_Float, N);
```

Every function returns `N.Result`. It is a record. When `R.Success` is true, `R.Value` holds the answer. If not, `R.Problem` holds the error. The library raises no exception for bad input.

Use SI units in each call: metre, kilogram, second, pascal. A velocity is in m/s. A density is in kg/m^3. A viscosity is in Pa s. A gravity is in m/s^2.

## Errors

An error has one of four kinds. `Display` gives the same text as the Rust crate.

| Kind | Meaning | Text |
|---|---|---|
| `Invalid_Input` | An input is not allowed | `invalid input NAME: REASON` |
| `Out_Of_Range` | The input is outside the range of the correlation | `out of range NAME: REASON` |
| `No_Value` | The result is not a finite number | `no value: REASON` |
| `No_Convergence` | The solver did not finish | `no convergence: REASON` |

Inputs are checked in argument order. The first bad input gives the name and the reason.

## Dimensionless numbers

Generic package `Numbers`. Instantiate it with `Real` and `N`, as in the first example.

### Particle_Reynolds_Number

**In plain words:** Tells you if the flow around a moving particle is smooth or turbulent. You need it before you pick a drag law.

**Inputs:**
- `velocity`: speed of the particle against the fluid, in m/s. It must be finite.
- `diameter`: particle diameter, in m. It must be more than 0.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The Reynolds number `Re` (no unit).

**It fails when:**
- An input is not finite, or a positive input is 0 or less (`InvalidInput`).
- The result is too large for the number type (`NoValue`).

**Ada call** (package `Numbers`):

```ada
function Particle_Reynolds_Number (Velocity, Diameter, Rho_Fluid, Mu : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Num.Particle_Reynolds_Number (Velocity => Velocity, Diameter => Diameter, Rho_Fluid => Rho_Fluid, Mu => Mu);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Packed_Bed_Reynolds_Number

**In plain words:** Tells you if the flow between the grains of a packed bed is smooth or turbulent. Use it for a bed of particles, not for one particle.

**Inputs:**
- `velocity`: speed of the fluid if the bed were empty, in m/s. It must be finite.
- `diameter`: grain diameter, in m. It must be more than 0.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `voidage`: the part of the bed volume that is empty (no unit). It must be more than 0 and less than 1.

**Result:** The bed Reynolds number `Re'` (no unit).

**It fails when:**
- An input is not finite, or a positive input is 0 or less (`InvalidInput`).
- `voidage` is 0 or less, or 1 or more (`InvalidInput`).
- The result is too large for the number type (`NoValue`).

**Ada call** (package `Numbers`):

```ada
function Packed_Bed_Reynolds_Number (Velocity, Diameter, Rho_Fluid, Mu, Voidage : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Num.Packed_Bed_Reynolds_Number (Velocity => Velocity, Diameter => Diameter, Rho_Fluid => Rho_Fluid, Mu => Mu, Voidage => Voidage);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Archimedes_Number

**In plain words:** Tells you how strongly gravity drives a particle through a fluid, compared with the drag of the fluid. You need it to find the terminal speed.

**Inputs:**
- `diameter`: particle diameter, in m. It must be more than 0.
- `rho_particle`: particle density, in kg/m^3. It must be more than 0.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `g`: gravity, in m/s^2. It must be more than 0.

**Result:** The Archimedes number `Ar` (no unit).

**It fails when:**
- An input is not finite, or is 0 or less (`InvalidInput`).
- The result is too large for the number type (`NoValue`).

**Ada call** (package `Numbers`):

```ada
function Archimedes_Number (Diameter, Rho_Particle, Rho_Fluid, Mu, G : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Num.Archimedes_Number (Diameter => Diameter, Rho_Particle => Rho_Particle, Rho_Fluid => Rho_Fluid, Mu => Mu, G => G);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Dimensionless_Diameter

**In plain words:** Turns a particle diameter into the dimensionless diameter `d*` that settling laws use.

**Inputs:**
- `diameter`: particle diameter, in m. It must be more than 0.
- `rho_particle`: particle density, in kg/m^3. It must be more than 0.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `g`: gravity, in m/s^2. It must be more than 0.

**Result:** The dimensionless diameter (no unit).

**It fails when:**
- An input is not finite, or is 0 or less (`InvalidInput`).
- The result is too large for the number type (`NoValue`).

**Ada call** (package `Numbers`):

```ada
function Dimensionless_Diameter (Diameter, Rho_Particle, Rho_Fluid, Mu, G : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Num.Dimensionless_Diameter (Diameter => Diameter, Rho_Particle => Rho_Particle, Rho_Fluid => Rho_Fluid, Mu => Mu, G => G);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

With a diameter of 1e-4 m, a sand grain of 2650 kg/m^3 in water (1000 kg/m^3, 1e-3 Pa s) and g of 9.81 m/s^2, the call gives `2.52959494002135E+00`. A wrong input gives a `Problem` that names the argument.

### Dimensionless_Velocity

**In plain words:** Turns a particle speed into the dimensionless velocity `v*` that settling laws use. The sign of the speed does not matter.

**Inputs:**
- `velocity`: particle speed, in m/s. It must be finite; the sign is ignored.
- `rho_particle`: particle density, in kg/m^3. It must be more than 0.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `g`: gravity, in m/s^2. It must be more than 0.

**Result:** The dimensionless velocity (no unit).

**It fails when:**
- An input is not finite, or the density, viscosity or gravity is 0 or less (`InvalidInput`).
- The two densities are equal, or the result is too large (`NoValue`).

**Ada call** (package `Numbers`):

```ada
function Dimensionless_Velocity (Velocity, Rho_Particle, Rho_Fluid, Mu, G : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Num.Dimensionless_Velocity (Velocity => Velocity, Rho_Particle => Rho_Particle, Rho_Fluid => Rho_Fluid, Mu => Mu, G => G);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

With a speed of 0.01 m/s and the same sand and water, the call gives `3.95320208851920E-01`. A wrong input gives a `Problem` that names the argument.

### Ferguson_Church_Dimensionless_Velocity

**In plain words:** Gives the dimensionless settling velocity of a grain from its dimensionless diameter, with the law of Ferguson and Church.

**Inputs:**
- `d_star`: the dimensionless diameter (no unit). It must be finite and 0 or more.
- `c1`: the viscous constant (no unit). It must be more than 0. Use `Ferguson_Church_C1` (18).
- `c2`: the shape constant (no unit). It must be more than 0. Use `Ferguson_Church_C2_Smooth`, `_Natural` or `_Angular`.

**Result:** The dimensionless velocity `w*` (no unit). It is 0 for `d_star` 0.

**It fails when:**
- An input is not finite, or `c1` or `c2` is 0 or less, or `d_star` is below 0 (`InvalidInput`).
- The result is not finite (`NoValue`).

**Ada call** (package `Numbers`):

```ada
function Ferguson_Church_Dimensionless_Velocity (D_Star, C1, C2 : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Num.Ferguson_Church_Dimensionless_Velocity (D_Star => D_Star, C1 => C1, C2 => C2);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

With `d_star` 2.5, `c1` 18 and `c2` 0.4, the call gives `3.09941994334291E-01`. A wrong input gives a `Problem` that names the argument.

### Stokes_Number

**In plain words:** Tells you how well a particle follows the flow: the ratio of its stopping time to a flow time.

**Inputs:**
- `velocity`: flow speed, in m/s. It must be finite; the sign is ignored.
- `diameter`: particle diameter, in m. It must be more than 0.
- `rho_particle`: particle density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `length`: length of the flow, in m. It must be more than 0.

**Result:** The Stokes number (no unit): `rho_particle * diameter^2 * |velocity| / (18 * mu * length)`.

**It fails when:**
- An input is outside its range or not finite (`InvalidInput`).
- The result is not finite (`NoValue`).

**Ada call** (package `Numbers`):

```ada
function Stokes_Number (Velocity, Diameter, Rho_Particle, Mu, Length : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Num.Stokes_Number (Velocity => Velocity, Diameter => Diameter, Rho_Particle => Rho_Particle, Mu => Mu, Length => Length);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

With a velocity of 0.1 m/s, a diameter of 1.0E-5 m, a density of 2650 kg/m^3, a viscosity of 1.0E-3 Pa s and a length of 0.01 m, the call gives `1.47222222222222E-04`. A wrong input gives a `Problem` that names the argument.

## Drag of a sphere: basic laws

Generic package `Drag_Basic`. Instantiate it with `Real` and `N`, as in the first example.

### Stokes_Drag_Coefficient

**In plain words:** Gives the drag on a sphere when the flow is very slow and smooth. Use it for tiny particles in a thick fluid.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Ada call** (package `Drag_Basic`):

```ada
function Stokes_Drag_Coefficient (Re : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Basic.Stokes_Drag_Coefficient (Re => Re);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Oseen_Drag_Coefficient

**In plain words:** Gives the drag on a sphere for slow flow, a little more exact than the Stokes value.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Ada call** (package `Drag_Basic`):

```ada
function Oseen_Drag_Coefficient (Re : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Basic.Oseen_Drag_Coefficient (Re => Re);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Schiller_Naumann_Drag_Coefficient

**In plain words:** Gives the drag on a sphere for flow from slow up to fast but not yet chaotic. It is a good default for many sand and droplet jobs.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1000.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1000 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Ada call** (package `Drag_Basic`):

```ada
function Schiller_Naumann_Drag_Coefficient (Re : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Basic.Schiller_Naumann_Drag_Coefficient (Re => Re);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

## Drag of a sphere: curve fits

Generic package `Drag_Curve`. Instantiate it with `Real` and `N`, as in the first example.

### Clift_Gauvin_Drag_Coefficient

**In plain words:** Gives the drag on a sphere over a very wide range of flow speed. Use it when the flow can be fast.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 3e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 3e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Ada call** (package `Drag_Curve`):

```ada
function Clift_Gauvin_Drag_Coefficient (Re : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Curve.Clift_Gauvin_Drag_Coefficient (Re => Re);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Haider_Levenspiel_Drag_Coefficient

**In plain words:** Gives the drag on a sphere with the sphere form of the Haider and Levenspiel fit.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 2.6e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 2.6e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Ada call** (package `Drag_Curve`):

```ada
function Haider_Levenspiel_Drag_Coefficient (Re : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Curve.Haider_Levenspiel_Drag_Coefficient (Re => Re);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Morrison_Drag_Coefficient

**In plain words:** Gives the drag on a sphere for the widest range of the sphere fits of this library.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1e6.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1e6 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Ada call** (package `Drag_Curve`):

```ada
function Morrison_Drag_Coefficient (Re : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Curve.Morrison_Drag_Coefficient (Re => Re);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Almedeij_Drag_Coefficient

**In plain words:** Gives the highest Reynolds number for which the chosen drag law holds. You can use it before you ask for a drag coefficient.

**Inputs:**
- `Item`: the drag law, of type `Drag_Law`. No input is checked.

**Result:** The upper Reynolds limit (no unit), of type `Real`, not a `Result`.

**It fails when:**
- It does not fail.

**Ada call** (package `Drag_Curve`):

```ada
function Almedeij_Drag_Coefficient (Re : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Curve.Almedeij_Drag_Coefficient (Re => Re);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Ceylan_Drag_Coefficient

**In plain words:** Gives the highest Reynolds number for which the chosen drag law holds. You can use it before you ask for a drag coefficient.

**Inputs:**
- `Item`: the drag law, of type `Drag_Law`. No input is checked.

**Result:** The upper Reynolds limit (no unit), of type `Real`, not a `Result`.

**It fails when:**
- It does not fail.

**Ada call** (package `Drag_Curve`):

```ada
function Ceylan_Drag_Coefficient (Re : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Curve.Ceylan_Drag_Coefficient (Re => Re);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

## Drag of a sphere: explicit fits

Generic package `Drag_Simple`. Instantiate it with `Real` and `N`, as in the first example.

### Cheng_Drag_Coefficient

**In plain words:** Gives the drag on a sphere with a short formula by Cheng. Use it when you want a simple explicit formula.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 2e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 2e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Ada call** (package `Drag_Simple`):

```ada
function Cheng_Drag_Coefficient (Re : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Simple.Cheng_Drag_Coefficient (Re => Re);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Khan_Richardson_Drag_Coefficient

**In plain words:** Gives the drag on a sphere with a short formula by Khan and Richardson.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Ada call** (package `Drag_Simple`):

```ada
function Khan_Richardson_Drag_Coefficient (Re : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Simple.Khan_Richardson_Drag_Coefficient (Re => Re);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Swamee_Ojha_Drag_Coefficient

**In plain words:** Gives the drag on a sphere with a short formula by Swamee and Ojha.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1.5e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1.5e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Ada call** (package `Drag_Simple`):

```ada
function Swamee_Ojha_Drag_Coefficient (Re : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Simple.Swamee_Ojha_Drag_Coefficient (Re => Re);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Rouse_Drag_Coefficient

**In plain words:** Gives the drag on a sphere with the simple formula that Rouse proposed.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 2e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 2e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Ada call** (package `Drag_Simple`):

```ada
function Rouse_Drag_Coefficient (Re : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Simple.Rouse_Drag_Coefficient (Re => Re);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Engelund_Hansen_Drag_Coefficient

**In plain words:** Gives the highest Reynolds number for which the chosen drag law holds. You can use it before you ask for a drag coefficient.

**Inputs:**
- `Item`: the drag law, of type `Drag_Law`. No input is checked.

**Result:** The upper Reynolds limit (no unit), of type `Real`, not a `Result`.

**It fails when:**
- It does not fail.

**Ada call** (package `Drag_Simple`):

```ada
function Engelund_Hansen_Drag_Coefficient (Re : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Simple.Engelund_Hansen_Drag_Coefficient (Re => Re);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Graf_Drag_Coefficient

**In plain words:** Gives the highest Reynolds number for which the chosen drag law holds. You can use it before you ask for a drag coefficient.

**Inputs:**
- `Item`: the drag law, of type `Drag_Law`. No input is checked.

**Result:** The upper Reynolds limit (no unit), of type `Real`, not a `Result`.

**It fails when:**
- It does not fail.

**Ada call** (package `Drag_Simple`):

```ada
function Graf_Drag_Coefficient (Re : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Simple.Graf_Drag_Coefficient (Re => Re);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Mikhailov_Freire_Drag_Coefficient

**In plain words:** Gives the highest Reynolds number for which the chosen drag law holds. You can use it before you ask for a drag coefficient.

**Inputs:**
- `Item`: the drag law, of type `Drag_Law`. No input is checked.

**Result:** The upper Reynolds limit (no unit), of type `Real`, not a `Result`.

**It fails when:**
- It does not fail.

**Ada call** (package `Drag_Simple`):

```ada
function Mikhailov_Freire_Drag_Coefficient (Re : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Simple.Mikhailov_Freire_Drag_Coefficient (Re => Re);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Hadamard_Rybczynski_Factor

**In plain words:** Tells how much a drop or bubble with a fluid inside drags less than a solid sphere of the same size.

**Inputs:**
- `viscosity_ratio`: inner viscosity divided by outer viscosity (no unit). It must be finite and 0 or more.

**Result:** The factor (no unit), from 2/3 for a bubble to 1 for a solid sphere.

**It fails when:**
- `viscosity_ratio` is not finite or is below 0 (`InvalidInput`).
- The result is not finite (`NoValue`).

**Ada call** (package `Drag_Simple`):

```ada
function Hadamard_Rybczynski_Factor (Viscosity_Ratio : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Simple.Hadamard_Rybczynski_Factor (Viscosity_Ratio => Viscosity_Ratio);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

With a ratio of 0.5, the call gives `7.77777777777778E-01`. A wrong input gives a `Problem` that names the argument.

### Hadamard_Rybczynski_Drag_Coefficient

**In plain words:** Gives the drag coefficient of a drop or bubble in slow flow.

**Inputs:**
- `re`: Reynolds number (no unit). It must be more than 0 and at most 1.
- `viscosity_ratio`: inner viscosity divided by outer viscosity (no unit). It must be finite and 0 or more.

**Result:** The drag coefficient (no unit): the factor of `Hadamard_Rybczynski_Factor` times `24 / re`.

**It fails when:**
- An input is not finite or outside its range (`InvalidInput`).
- `re` is above 1 (`OutOfRange`).
- The result is not finite (`NoValue`).

**Ada call** (package `Drag_Simple`):

```ada
function Hadamard_Rybczynski_Drag_Coefficient (Re, Viscosity_Ratio : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Simple.Hadamard_Rybczynski_Drag_Coefficient (Re => Re, Viscosity_Ratio => Viscosity_Ratio);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

With a Reynolds number of 0.1 and a ratio of 0.5, the call gives `1.86666666666667E+02`. A wrong input gives a `Problem` that names the argument.

### Hadamard_Rybczynski_Terminal_Velocity

**In plain words:** Tells you how fast a drop or bubble rises or falls at its steady speed in slow flow.

**Inputs:**
- `diameter`: diameter, in m. It must be more than 0.
- `rho_particle`: density of the drop, in kg/m^3. It must be more than 0.
- `rho_fluid`: density of the fluid, in kg/m^3. It must be more than 0.
- `mu`: viscosity of the fluid, in Pa s. It must be more than 0.
- `mu_particle`: viscosity inside the drop, in Pa s. It must be finite and 0 or more.
- `g`: gravity, in m/s^2. It must be more than 0.

**Result:** The speed, in m/s. It is a magnitude and is 0 for equal densities. A ratio `mu_particle / mu` that overflows gives the solid-sphere limit (factor 1).

**It fails when:**
- An input is not finite or outside its range (`InvalidInput`).
- The Reynolds number of the particle is above 1 (`OutOfRange`).
- The result is not finite (`NoValue`).

**Ada call** (package `Drag_Simple`):

```ada
function Hadamard_Rybczynski_Terminal_Velocity
  (Diameter, Rho_Particle, Rho_Fluid, Mu, Mu_Particle, G : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Simple.Hadamard_Rybczynski_Terminal_Velocity (Diameter => Diameter, Rho_Particle => Rho_Particle, Rho_Fluid => Rho_Fluid, Mu => Mu, Mu_Particle => Mu_Particle, G => G);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

With a diameter of 1.0E-4 m, densities of 1000.01 and 1000 kg/m^3, a viscosity of 1.0E-3 Pa s, an inner viscosity of 1.0E-6 Pa s and gravity of 9.81 m/s^2, the call gives `8.17091862205947E-08`. A wrong input gives a `Problem` that names the argument.

### Haider_Levenspiel_Shape_Drag_Coefficient

**In plain words:** Gives the drag on a grain that is not round, when you know its sphericity.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 260000.
- `sphericity`: how close the particle is to a sphere (no unit). It must be finite, at least 0.026, and at most 1.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- An input is not finite, or is outside the range given under **Inputs** (`InvalidInput`).
- `re` is above 260000, or `sphericity` is below 0.026 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Ada call** (package `Drag_Simple`):

```ada
function Haider_Levenspiel_Shape_Drag_Coefficient
  (Re, Sphericity : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Simple.Haider_Levenspiel_Shape_Drag_Coefficient (Re => Re, Sphericity => Sphericity);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Ganser_Drag_Coefficient

**In plain words:** Gives the drag on a grain of about equal size in all directions (such as a cube or a rounded stone), when you know its sphericity.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 100000.
- `sphericity`: how close the particle is to a sphere (no unit). It must be finite, at least 0.1, and at most 1.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- An input is not finite, or is outside the range given under **Inputs** (`InvalidInput`).
- `re` is above 100000, or `sphericity` is below 0.1 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Ada call** (package `Drag_Simple`):

```ada
function Ganser_Drag_Coefficient
  (Re, Sphericity : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Simple.Ganser_Drag_Coefficient (Re => Re, Sphericity => Sphericity);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Holzer_Sommerfeld_Drag_Coefficient

**In plain words:** Gives the drag on a sphere-like body with the Holzer and Sommerfeld fit for a particle that is not a sphere.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 300000.
- `sphericity`: how close the particle is to a sphere (no unit). It must be finite, more than 0, and at most 1.
- `crosswise_sphericity`: the sphericity seen across the flow (no unit). It must be finite, more than 0, and at most 1.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- An input is not finite, or is outside the range given under **Inputs** (`InvalidInput`).
- `re` is above 300000 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Ada call** (package `Drag_Simple`):

```ada
function Holzer_Sommerfeld_Drag_Coefficient
  (Re, Sphericity, Crosswise_Sphericity : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Simple.Holzer_Sommerfeld_Drag_Coefficient (Re => Re, Sphericity => Sphericity, Crosswise_Sphericity => Crosswise_Sphericity);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Tran_Cong_Drag_Coefficient

**In plain words:** Gives the drag on a sphere-like body with the Tran-Cong fit for a thin disc or a rod.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1500.
- `diameter_ratio`: the ratio of the two diameters of the particle (no unit). It must be finite and more than 0.
- `circularity`: the circularity of the particle (no unit). It must be finite, more than 0, and at most 1.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- An input is not finite, or is outside the range given under **Inputs** (`InvalidInput`).
- `re` is above 1500 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Ada call** (package `Drag_Simple`):

```ada
function Tran_Cong_Drag_Coefficient
  (Re, Diameter_Ratio, Circularity : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Simple.Tran_Cong_Drag_Coefficient (Re => Re, Diameter_Ratio => Diameter_Ratio, Circularity => Circularity);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

## Hindered settling and wall factors

Generic package `Hindered`. Instantiate it with `Real` and `N`, as in the first example.

### Richardson_Zaki_Exponent

**In plain words:** Gives the exponent that tells how strongly a crowd of particles slows the settling. It also counts the effect of the tube wall.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite and 0 or more.
- `wall_ratio`: particle diameter divided by tube diameter (no unit). It must be 0 or more and less than 1.

**Result:** The exponent `n` (no unit).

**It fails when:**
- `re` or `wall_ratio` is not finite or is out of its limits (`InvalidInput`).

**Ada call** (package `Hindered`):

```ada
function Richardson_Zaki_Exponent (Re, Wall_Ratio : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Hind.Richardson_Zaki_Exponent (Re => Re, Wall_Ratio => Wall_Ratio);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Garside_Al_Dibouni_Exponent

**In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Garside and Al-Dibouni.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite and 0 or more.

**Result:** The exponent `n` (no unit).

**It fails when:**
- `re` is not finite or is negative (`InvalidInput`).

**Ada call** (package `Hindered`):

```ada
function Garside_Al_Dibouni_Exponent (Re : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Hind.Garside_Al_Dibouni_Exponent (Re => Re);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Rowe_Exponent

**In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Rowe.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite and 0 or more.

**Result:** The exponent `n` (no unit).

**It fails when:**
- `re` is not finite or is negative (`InvalidInput`).

**Ada call** (package `Hindered`):

```ada
function Rowe_Exponent (Re : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Hind.Rowe_Exponent (Re => Re);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Hindered_Settling_Velocity

**In plain words:** Tells you how fast a particle settles in a crowd, when you know how fast it settles alone.

**Inputs:**
- `v_terminal`: the speed of one particle alone, in m/s. It must be finite.
- `voidage`: the part of the volume that is fluid (no unit). It must be more than 0 and at most 1.
- `n`: the exponent from one of the exponent functions (no unit). It must be 0 or more.

**Result:** The hindered speed, in m/s.

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).

**Ada call** (package `Hindered`):

```ada
function Hindered_Settling_Velocity (V_Terminal, Voidage, Exponent : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Hind.Hindered_Settling_Velocity (V_Terminal => V_Terminal, Voidage => Voidage, Exponent => Exponent);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Expanded_Bed_Voidage

**In plain words:** Tells you how open a bed of particles becomes when fluid flows up through it at a given speed.

**Inputs:**
- `velocity`: the upward fluid speed, in m/s. It must be finite and 0 or more.
- `v_terminal`: the speed of one particle alone, in m/s. It must be more than 0.
- `n`: the exponent (no unit). It must be more than 0.

**Result:** The voidage (no unit).

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).
- `velocity` is above `v_terminal` (`NoValue`).

**Ada call** (package `Hindered`):

```ada
function Expanded_Bed_Voidage (Velocity, V_Terminal, Exponent : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Hind.Expanded_Bed_Voidage (Velocity => Velocity, V_Terminal => V_Terminal, Exponent => Exponent);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Francis_Wall_Factor

**In plain words:** Gives the highest Reynolds number for which the chosen drag law holds. You can use it before you ask for a drag coefficient.

**Inputs:**
- `Item`: the drag law, of type `Drag_Law`. No input is checked.

**Result:** The upper Reynolds limit (no unit), of type `Real`, not a `Result`.

**It fails when:**
- It does not fail.

**Ada call** (package `Hindered`):

```ada
function Francis_Wall_Factor (Wall_Ratio : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Hind.Francis_Wall_Factor (Wall_Ratio => Wall_Ratio);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Haberman_Sayre_Wall_Factor

**In plain words:** Gives the highest Reynolds number for which the chosen drag law holds. You can use it before you ask for a drag coefficient.

**Inputs:**
- `Item`: the drag law, of type `Drag_Law`. No input is checked.

**Result:** The upper Reynolds limit (no unit), of type `Real`, not a `Result`.

**It fails when:**
- It does not fail.

**Ada call** (package `Hindered`):

```ada
function Haberman_Sayre_Wall_Factor (Wall_Ratio : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Hind.Haberman_Sayre_Wall_Factor (Wall_Ratio => Wall_Ratio);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Munroe_Wall_Factor

**In plain words:** Gives the highest Reynolds number for which the chosen drag law holds. You can use it before you ask for a drag coefficient.

**Inputs:**
- `Item`: the drag law, of type `Drag_Law`. No input is checked.

**Result:** The upper Reynolds limit (no unit), of type `Real`, not a `Result`.

**It fails when:**
- It does not fail.

**Ada call** (package `Hindered`):

```ada
function Munroe_Wall_Factor (Wall_Ratio : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Hind.Munroe_Wall_Factor (Wall_Ratio => Wall_Ratio);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Di_Felice_Wall_Factor

**In plain words:** Gives the highest Reynolds number for which the chosen drag law holds. You can use it before you ask for a drag coefficient.

**Inputs:**
- `Item`: the drag law, of type `Drag_Law`. No input is checked.

**Result:** The upper Reynolds limit (no unit), of type `Real`, not a `Result`.

**It fails when:**
- It does not fail.

**Ada call** (package `Hindered`):

```ada
function Di_Felice_Wall_Factor (Re, Wall_Ratio : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Hind.Di_Felice_Wall_Factor (Re => Re, Wall_Ratio => Wall_Ratio);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

## Fluidized beds

Generic package `Fluidization`. Instantiate it with `Real` and `N`, as in the first example.

### Wen_Yu_Voidage_Inertial

**In plain words:** Gives the highest Reynolds number for which the chosen drag law holds. You can use it before you ask for a drag coefficient.

**Inputs:**
- `Item`: the drag law, of type `Drag_Law`. No input is checked.

**Result:** The upper Reynolds limit (no unit), of type `Real`, not a `Result`.

**It fails when:**
- It does not fail.

**Ada call** (package `Fluidization`):

```ada
function Wen_Yu_Voidage_Inertial (Sphericity : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Fluid.Wen_Yu_Voidage_Inertial (Sphericity => Sphericity);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Wen_Yu_Voidage_Viscous

**In plain words:** Gives the highest Reynolds number for which the chosen drag law holds. You can use it before you ask for a drag coefficient.

**Inputs:**
- `Item`: the drag law, of type `Drag_Law`. No input is checked.

**Result:** The upper Reynolds limit (no unit), of type `Real`, not a `Result`.

**It fails when:**
- It does not fail.

**Ada call** (package `Fluidization`):

```ada
function Wen_Yu_Voidage_Viscous (Sphericity : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Fluid.Wen_Yu_Voidage_Viscous (Sphericity => Sphericity);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Fluidized_Bed_Pressure_Drop

**In plain words:** Gives the highest Reynolds number for which the chosen drag law holds. You can use it before you ask for a drag coefficient.

**Inputs:**
- `Item`: the drag law, of type `Drag_Law`. No input is checked.

**Result:** The upper Reynolds limit (no unit), of type `Real`, not a `Result`.

**It fails when:**
- It does not fail.

**Ada call** (package `Fluidization`):

```ada
function Fluidized_Bed_Pressure_Drop (Height, Voidage, Rho_Particle, Rho_Fluid, G : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Fluid.Fluidized_Bed_Pressure_Drop (Height => Height, Voidage => Voidage, Rho_Particle => Rho_Particle, Rho_Fluid => Rho_Fluid, G => G);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Bed_Height_At_Voidage

**In plain words:** Gives the highest Reynolds number for which the chosen drag law holds. You can use it before you ask for a drag coefficient.

**Inputs:**
- `Item`: the drag law, of type `Drag_Law`. No input is checked.

**Result:** The upper Reynolds limit (no unit), of type `Real`, not a `Result`.

**It fails when:**
- It does not fail.

**Ada call** (package `Fluidization`):

```ada
function Bed_Height_At_Voidage (Height0, Voidage0, Voidage : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Fluid.Bed_Height_At_Voidage (Height0 => Height0, Voidage0 => Voidage0, Voidage => Voidage);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Ergun_Minimum_Fluidization_Reynolds

**In plain words:** Tells you at which flow the bed starts to float, when you know the grain shape and the bed voidage.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.
- `voidage`: the empty part of the bed at that point (no unit). It must be more than 0 and less than 1.
- `sphericity`: how close the grain is to a sphere (no unit). It must be more than 0 and at most 1.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).

**Ada call** (package `Fluidization`):

```ada
function Ergun_Minimum_Fluidization_Reynolds (Ar, Voidage, Sphericity : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Fluid.Ergun_Minimum_Fluidization_Reynolds (Ar => Ar, Voidage => Voidage, Sphericity => Sphericity);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Wen_Yu_Minimum_Fluidization_Reynolds

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Wen and Yu. You only need the Archimedes number.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- `ar` is not finite or is negative (`InvalidInput`).

**Ada call** (package `Fluidization`):

```ada
function Wen_Yu_Minimum_Fluidization_Reynolds (Ar : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Fluid.Wen_Yu_Minimum_Fluidization_Reynolds (Ar => Ar);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Chitester_Minimum_Fluidization_Reynolds

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Chitester and others. You only need the Archimedes number.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- `ar` is not finite or is negative (`InvalidInput`).

**Ada call** (package `Fluidization`):

```ada
function Chitester_Minimum_Fluidization_Reynolds (Ar : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Fluid.Chitester_Minimum_Fluidization_Reynolds (Ar => Ar);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Grace_Minimum_Fluidization_Reynolds

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Grace. You only need the Archimedes number.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- `ar` is not finite or is negative (`InvalidInput`).

**Ada call** (package `Fluidization`):

```ada
function Grace_Minimum_Fluidization_Reynolds (Ar : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Fluid.Grace_Minimum_Fluidization_Reynolds (Ar => Ar);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Richardson_Minimum_Fluidization_Reynolds

**In plain words:** Gives the highest Reynolds number for which the chosen drag law holds. You can use it before you ask for a drag coefficient.

**Inputs:**
- `Item`: the drag law, of type `Drag_Law`. No input is checked.

**Result:** The upper Reynolds limit (no unit), of type `Real`, not a `Result`.

**It fails when:**
- It does not fail.

**Ada call** (package `Fluidization`):

```ada
function Richardson_Minimum_Fluidization_Reynolds (Ar : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Fluid.Richardson_Minimum_Fluidization_Reynolds (Ar => Ar);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Saxena_Vogel_Minimum_Fluidization_Reynolds

**In plain words:** Gives the highest Reynolds number for which the chosen drag law holds. You can use it before you ask for a drag coefficient.

**Inputs:**
- `Item`: the drag law, of type `Drag_Law`. No input is checked.

**Result:** The upper Reynolds limit (no unit), of type `Real`, not a `Result`.

**It fails when:**
- It does not fail.

**Ada call** (package `Fluidization`):

```ada
function Saxena_Vogel_Minimum_Fluidization_Reynolds (Ar : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Fluid.Saxena_Vogel_Minimum_Fluidization_Reynolds (Ar => Ar);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Babu_Minimum_Fluidization_Reynolds

**In plain words:** Gives the highest Reynolds number for which the chosen drag law holds. You can use it before you ask for a drag coefficient.

**Inputs:**
- `Item`: the drag law, of type `Drag_Law`. No input is checked.

**Result:** The upper Reynolds limit (no unit), of type `Real`, not a `Result`.

**It fails when:**
- It does not fail.

**Ada call** (package `Fluidization`):

```ada
function Babu_Minimum_Fluidization_Reynolds (Ar : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Fluid.Babu_Minimum_Fluidization_Reynolds (Ar => Ar);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Thonglimp_Minimum_Fluidization_Reynolds

**In plain words:** Gives the highest Reynolds number for which the chosen drag law holds. You can use it before you ask for a drag coefficient.

**Inputs:**
- `Item`: the drag law, of type `Drag_Law`. No input is checked.

**Result:** The upper Reynolds limit (no unit), of type `Real`, not a `Result`.

**It fails when:**
- It does not fail.

**Ada call** (package `Fluidization`):

```ada
function Thonglimp_Minimum_Fluidization_Reynolds (Ar : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Fluid.Thonglimp_Minimum_Fluidization_Reynolds (Ar => Ar);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Ergun_Superficial_Velocity

**In plain words:** Tells you how fast the fluid can flow through a packed bed for a pressure loss that you allow.

**Inputs:**
- `diameter`: particle diameter, in m. It must be more than 0.
- `voidage`: the void fraction of the bed (no unit). It must be more than 0 and less than 1.
- `gradient`: pressure drop per metre of bed, in Pa/m. It must be finite and 0 or more.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The superficial velocity, in m/s. It is 0 for a gradient of 0.

**It fails when:**
- An input is outside its range or not finite (`InvalidInput`).
- The velocity is not finite (`NoValue`).

**Ada call** (package `Fluidization`):

```ada
function Ergun_Superficial_Velocity (Diameter, Voidage, Gradient, Rho_Fluid, Mu : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Fluid.Ergun_Superficial_Velocity (Diameter => Diameter, Voidage => Voidage, Gradient => Gradient, Rho_Fluid => Rho_Fluid, Mu => Mu);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

With a diameter of 1/512 m, a voidage of 0.5, a gradient of 2096 Pa/m, a density of 1024 kg/m^3 and a viscosity of 1/1024 Pa s, the call gives `1.56250000000000E-02`. A wrong input gives a `Problem` that names the argument.

### Ergun_Pressure_Gradient

**In plain words:** Tells you how much pressure you lose for each metre of a packed bed. Use it to size a pump or a column.

**Inputs:**
- `diameter`: particle diameter, in m. It must be more than 0.
- `voidage`: the void fraction of the bed (no unit). It must be more than 0 and less than 1.
- `velocity`: superficial velocity, in m/s. It must be finite and 0 or more.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The pressure drop for each metre of bed, in Pa/m. It is 0 for a velocity of 0.

**It fails when:**
- An input is outside its range or not finite (`InvalidInput`).
- The result is not finite (`NoValue`).

**Ada call** (package `Fluidization`):

```ada
function Ergun_Pressure_Gradient (Diameter, Voidage, Velocity, Rho_Fluid, Mu : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Fluid.Ergun_Pressure_Gradient (Diameter => Diameter, Voidage => Voidage, Velocity => Velocity, Rho_Fluid => Rho_Fluid, Mu => Mu);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

With a diameter of 0.003 m, a voidage of 0.4, a velocity of 0.05 m/s, a density of 1.2 kg/m^3 and a viscosity of 1.8E-5 Pa s, the call gives `1.00781250000000E+02`. A wrong input gives a `Problem` that names the argument.

### Kta_Pressure_Gradient

**In plain words:** Tells you the pressure loss for each metre of a packed bed, with the KTA rule. Use it for beds with a voidage in a narrow band.

**Inputs:**
- `diameter`: particle diameter, in m. It must be more than 0.
- `voidage`: the void fraction of the bed (no unit). It must be more than 0 and less than 1.
- `velocity`: superficial velocity, in m/s. It must be finite and 0 or more.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The pressure drop for each metre of bed, in Pa/m.

**It fails when:**
- An input is outside its range or not finite (`InvalidInput`).
- The voidage is outside 0.36 to 0.42, or the packed-bed Reynolds number is outside 1 to 1E5 (`OutOfRange`, named `voidage` or `velocity`).
- The result is not finite (`NoValue`).

**Ada call** (package `Fluidization`):

```ada
function Kta_Pressure_Gradient (Diameter, Voidage, Velocity, Rho_Fluid, Mu : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Fluid.Kta_Pressure_Gradient (Diameter => Diameter, Voidage => Voidage, Velocity => Velocity, Rho_Fluid => Rho_Fluid, Mu => Mu);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

With a diameter of 0.06 m, a voidage of 0.39, a velocity of 0.5 m/s, a density of 10 kg/m^3 and a viscosity of 3.0E-5 Pa s, the call gives `4.91238035493658E+02`. With a voidage of 0.5 the call gives `out of range voidage: outside the stated range of the KTA correlation`. A wrong input gives a `Problem` that names the argument.

### Kozeny_Carman_Pressure_Gradient

**In plain words:** Tells you the pressure loss for each metre of a packed bed when the flow is slow.

**Inputs:**
- `diameter`: particle diameter, in m. It must be more than 0.
- `voidage`: the void fraction of the bed (no unit). It must be more than 0 and less than 1.
- `velocity`: superficial velocity, in m/s. It must be finite and 0 or more.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The pressure drop for each metre of bed, in Pa/m. It is 0 for a velocity of 0.

**It fails when:**
- An input is outside its range or not finite (`InvalidInput`).
- The packed-bed Reynolds number is above 10 (`OutOfRange`, named `velocity`).
- The result is not finite (`NoValue`).

**Ada call** (package `Fluidization`):

```ada
function Kozeny_Carman_Pressure_Gradient (Diameter, Voidage, Velocity, Rho_Fluid, Mu : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Fluid.Kozeny_Carman_Pressure_Gradient (Diameter => Diameter, Voidage => Voidage, Velocity => Velocity, Rho_Fluid => Rho_Fluid, Mu => Mu);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

With a diameter of 0.001 m, a voidage of 0.4, a velocity of 0.001 m/s, a density of 1000 kg/m^3 and a viscosity of 1.0E-3 Pa s, the call gives `1.01250000000000E+03`. A wrong input gives a `Problem` that names the argument.

## Terminal velocity

Generic package `Terminal`. Instantiate it with `Real` and `N`, as in the first example.

### Terminal_Reynolds_Number

**In plain words:** Finds the Reynolds number of a particle that falls at its steady speed. Use it when you pick the drag law yourself.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.
- `re_max`: the largest Reynolds number that your drag law accepts (no unit). It must be finite and more than 0.
- `drag`: your drag function. It takes `Re` and gives `Cd`, or an error.

**Result:** The Reynolds number at the steady speed (no unit).

**It fails when:**
- `ar` or `re_max` is not valid (`InvalidInput`).
- The answer is above `re_max` (`OutOfRange`).
- Your drag function gives an error. The function passes that error on.

**Ada call** (package `Terminal`):

```ada
function Terminal_Reynolds_Number (Ar, Re_Max : Real; Drag : not null access function (Re : Real) return Result) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Term.Terminal_Reynolds_Number (Ar => Ar, Re_Max => Re_Max, Drag => Drag, Re => Re);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Terminal_Velocity

**In plain words:** Tells you how fast a particle falls at a steady speed in a fluid, with the drag law that you give. Use it for sand in water, dust in air and similar jobs.

**Inputs:**
- `diameter`: particle diameter, in m. It must be more than 0.
- `rho_particle`: particle density, in kg/m^3. It must be more than 0.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `g`: gravity, in m/s^2. It must be more than 0.
- `re_max`: the largest Reynolds number that your drag law accepts (no unit). It must be more than 0.
- `drag`: your drag function. It takes `Re` and gives `Cd`, or an error.

**Result:** The steady speed, in m/s.

**It fails when:**
- An input is not finite, or is 0 or less (`InvalidInput`).
- The answer is above `re_max` (`OutOfRange`).
- Your drag function gives an error. The function passes that error on.

**Ada call** (package `Terminal`):

```ada
function Terminal_Velocity (Diameter, Rho_Particle, Rho_Fluid, Mu, G, Re_Max : Real; Drag : not null access function (Re : Real) return Result) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Term.Terminal_Velocity (Diameter => Diameter, Rho_Particle => Rho_Particle, Rho_Fluid => Rho_Fluid, Mu => Mu, G => G, Re_Max => Re_Max, Drag => Drag, Re => Re);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Stokes_Terminal_Velocity

**In plain words:** Tells you how fast a small particle falls in a thick fluid. It is the quick closed formula for slow flow.

**Inputs:**
- `diameter`: particle diameter, in m. It must be more than 0.
- `rho_particle`: particle density, in kg/m^3. It must be more than 0.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `g`: gravity, in m/s^2. It must be more than 0.

**Result:** The steady speed, in m/s.

**It fails when:**
- An input is not finite, or is 0 or less (`InvalidInput`).
- The particle Reynolds number of the answer is above 1 (`OutOfRange`, named `diameter`).

**Ada call** (package `Terminal`):

```ada
function Stokes_Terminal_Velocity (Diameter, Rho_Particle, Rho_Fluid, Mu, G : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Term.Stokes_Terminal_Velocity (Diameter => Diameter, Rho_Particle => Rho_Particle, Rho_Fluid => Rho_Fluid, Mu => Mu, G => G);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

## Drag law dispatch

Generic package `Law`. Instantiate it with `Real` and `N`, as in the first example.

### Re_Max

**In plain words:** Gives the highest Reynolds number for which the chosen drag law holds. You can use it before you ask for a drag coefficient.

**Inputs:**
- `Item`: the drag law, of type `Drag_Law`. No input is checked.

**Result:** The upper Reynolds limit (no unit), of type `Real`, not a `Result`.

**It fails when:**
- It does not fail.

**Ada call** (package `Law`):

```ada
function Re_Max (Item : Drag_Law) return Real;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
Limit : constant Long_Float := Laws.Re_Max (Item);
```

### Drag_Coefficient

**In plain words:** Gives the drag coefficient with the law that you choose. Use it when the law is a setting of your program.

**Inputs:**
- `law`: the drag law (`DragLaw`). Some laws carry a sphericity or other shape values.
- `re`: the particle Reynolds number (no unit). It must be more than 0 and in the range of the law.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- An input is not valid for the law (`InvalidInput`).
- An input is outside the range of the law (`OutOfRange`).

**Ada call** (package `Law`):

```ada
function Drag_Coefficient (Item : Drag_Law; Re : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Laws.Drag_Coefficient (Item => Item, Re => Re);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Settling_Velocity

**In plain words:** Tells you how fast a particle falls at a steady speed, with the drag law that you choose.

**Inputs:**
- `law`: the drag law (`DragLaw`). Some laws carry a sphericity or other shape values. The type lists the laws that this function accepts.
- `diameter`: particle diameter, in m. It must be more than 0.
- `rho_particle`: particle density, in kg/m^3. It must be more than 0.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `g`: gravity, in m/s^2. It must be more than 0.

**Result:** The steady speed, in m/s.

**It fails when:**
- An input is not valid (`InvalidInput`).
- The answer is outside the range of the law (`OutOfRange`).

**Ada call** (package `Law`):

```ada
function Settling_Velocity (Item : Drag_Law; Diameter, Rho_Particle, Rho_Fluid, Mu, G : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Laws.Settling_Velocity (Item => Item, Diameter => Diameter, Rho_Particle => Rho_Particle, Rho_Fluid => Rho_Fluid, Mu => Mu, G => G);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

## Transient Stokes settling

Generic package `Transient`. Instantiate it with `Real` and `N`, as in the first example.

### Stokes_Relaxation_Time

**In plain words:** Tells you how long a particle needs to adjust to a new fluid speed. A short time means that it follows the fluid fast.

**Inputs:**
- `diameter`: particle diameter, in m. It must be more than 0.
- `rho_particle`: particle density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The relaxation time `tau`, in s.

**It fails when:**
- An input is not finite, or is 0 or less (`InvalidInput`).

**Ada call** (package `Transient`):

```ada
function Stokes_Relaxation_Time (Diameter, Rho_Particle, Mu : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Trans.Stokes_Relaxation_Time (Diameter => Diameter, Rho_Particle => Rho_Particle, Mu => Mu);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Stokes_Transient_Velocity

**In plain words:** Tells you how fast a particle moves some time after it starts to fall or to slow down.

**Inputs:**
- `time`: time since the start, in s. It must be 0 or more.
- `tau`: the relaxation time, in s. It must be more than 0.
- `v0`: the speed at the start, in m/s. It must be finite.
- `v_terminal`: the steady speed, in m/s. It must be finite.

**Result:** The speed at `time`, in m/s.

**It fails when:**
- An input is not finite, `time` is negative, or `tau` is 0 or less (`InvalidInput`).

**Ada call** (package `Transient`):

```ada
function Stokes_Transient_Velocity (Time, Tau, V0, V_Terminal : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Trans.Stokes_Transient_Velocity (Time => Time, Tau => Tau, V0 => V0, V_Terminal => V_Terminal);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

### Stokes_Transient_Distance

**In plain words:** Tells you how far a particle has moved some time after it starts to fall or to slow down.

**Inputs:**
- `time`: time since the start, in s. It must be 0 or more.
- `tau`: the relaxation time, in s. It must be more than 0.
- `v0`: the speed at the start, in m/s. It must be finite.
- `v_terminal`: the steady speed, in m/s. It must be finite.

**Result:** The distance moved, in m.

**It fails when:**
- An input is not finite, `time` is negative, or `tau` is 0 or less (`InvalidInput`).

**Ada call** (package `Transient`):

```ada
function Stokes_Transient_Distance (Time, Tau, V0, V_Terminal : Real) return Result;
```

**Units:** all `Real` arguments use SI units, as listed under **Inputs**. A result with no unit is a pure number.

**Example:**

```ada
R : constant N.Result := Trans.Stokes_Transient_Distance (Time => Time, Tau => Tau, V0 => V0, V_Terminal => V_Terminal);
if R.Success then
   Use_Value (R.Value);
else
   Report (Ricemath_Fluid_Particles.Display (R.Problem));
end if;
```

## Particle motion

Package `Particle_Motion`. `Basset_History_Force (Relative_Velocity, Dt, Diameter, Rho_Fluid, Mu)` gives the history force in N from samples of relative velocity, oldest first. `Particle_Trajectory_Step` moves a sphere one step; the state is `[x, y, vx, vy]` and the caller gives the drag law. Bad input gives `Invalid_Input`. The tests replay `tests/data/x34.tsv`.

## Example

The program below is in [ada/examples/doc_example.adb](../ada/examples/doc_example.adb). The program `ada/examples/example.adb` prints its output. A test keeps this page and the files equal. Build the example with `gprbuild` and the project file of the library.

<!-- source of ada/examples/doc_example.adb -->
```ada
with Ada.Characters.Latin_1;
with Drag_Basic;
with Numbers;
with Ricemath_Fluid_Particles;
with Terminal;
with Transient;

package body Doc_Example is
   package N is new Ricemath_Fluid_Particles.Numerics (Long_Float);
   package Basic is new Drag_Basic (Long_Float, N);
   package Num is new Numbers (Long_Float, N);
   package Term is new Terminal (Long_Float, N);
   package Trans is new Transient (Long_Float, N);

   function Show (Name : String; Item : N.Result) return String
   is (Name
       & ": "
       & (if Item.Success
          then Long_Float'Image (Item.Value)
          else Ricemath_Fluid_Particles.Display (Item.Problem))
       & Ada.Characters.Latin_1.LF);

   function Output return String
   is (Show ("Stokes Cd", Basic.Stokes_Drag_Coefficient (0.5))
       & Show
           ("Reynolds number",
            Num.Particle_Reynolds_Number (0.01, 1.0E-4, 1000.0, 1.0E-3))
       & Show
           ("Terminal velocity",
            Term.Stokes_Terminal_Velocity
              (1.0E-4, 2650.0, 1000.0, 1.0E-3, 9.81))
       & Show
           ("Relaxation time",
            Trans.Stokes_Relaxation_Time (1.0E-4, 2650.0, 1.0E-3))
       & Show
           ("Error case",
            Num.Particle_Reynolds_Number (N.Nan, 1.0E-4, 1000.0, 1.0E-3)));
end Doc_Example;
```

<!-- expected output of ada/examples/doc_example.adb -->
```text
Stokes Cd:  4.80000000000000E+01
Reynolds number:  1.00000000000000E+00
Terminal velocity:  8.99250000000000E-03
Relaxation time:  1.47222222222222E-03
Error case: invalid input velocity: must be finite
```

The last line is the error case. The velocity is not a number, so the call returns `Invalid_Input`.

## Numbers with a standard deviation

This section is optional. A plain call, as shown above, does not change. It keeps its signature, its errors, its result and its speed.

A measured call takes a `Measured` value: a number and its standard deviation, in the unit of the input. A standard deviation of 0 marks an exact input. The measured call has the same name as the plain call. Every function that has an uncertainty form in the C library has it. The table at the end of this section lists them. Make the instance `package U is new Uncertain (Long_Float, N);`, or use `Basic.U`.

| | Plain call | Measured call |
| --- | --- | --- |
| Input | `Re : Real` | `Re : U.Measured` |
| Result | `N.Result` | `U.Measured_Result` |
| Answer | `R.Value` | `R.Output`, read with `U.Value` and `U.Std_Dev` |

```ada
R : constant U.Measured_Result :=
  Basic.Stokes_Drag_Coefficient ((Value => 0.5, Std_Dev => 0.01));
```

Read the notes. `U.Note_Text (R.Output)` is empty when there is nothing to say. It reads `near_limit: re` when the two standard deviation interval of `re` leaves the range of the law. The result is still full. `U.Image (R.Output)` writes the value, the deviation and the note on one line. Reading the value of an unavailable output raises `U.Unavailable_Value`. A negative, infinite or NaN standard deviation returns `Invalid_Input` with the name `std_dev`. Plain calls do not change.

### Functions with a measured call

Each row gives one plain call and one call with an uncertainty. In the measured call, each `X_M` is a `U.Measured` value `(Value => X, Std_Dev => S)`. The result is a `U.Measured_Result`. Read `U.Value`, `U.Std_Dev` and `U.Note_Text` of `R.Output`; the gradient is in `R.Output.Gradient`.

<!-- ada-uncertain:start (tools/gen_ada_uncertain_docs.py) -->

| Function | Package | Plain call | Call with an uncertainty |
|---|---|---|---|
| `Oseen_Drag_Coefficient` | `Drag_Basic` | `Oseen_Drag_Coefficient (Re => Re)` | `Oseen_Drag_Coefficient (Re => Re_M)` |
| `Schiller_Naumann_Drag_Coefficient` | `Drag_Basic` | `Schiller_Naumann_Drag_Coefficient (Re => Re)` | `Schiller_Naumann_Drag_Coefficient (Re => Re_M)` |
| `Stokes_Drag_Coefficient` | `Drag_Basic` | `Stokes_Drag_Coefficient (Re => Re)` | `Stokes_Drag_Coefficient (Re => Re_M)` |
| `Almedeij_Drag_Coefficient` | `Drag_Curve` | `Almedeij_Drag_Coefficient (Re => Re)` | `Almedeij_Drag_Coefficient (Re => Re_M)` |
| `Ceylan_Drag_Coefficient` | `Drag_Curve` | `Ceylan_Drag_Coefficient (Re => Re)` | `Ceylan_Drag_Coefficient (Re => Re_M)` |
| `Clift_Gauvin_Drag_Coefficient` | `Drag_Curve` | `Clift_Gauvin_Drag_Coefficient (Re => Re)` | `Clift_Gauvin_Drag_Coefficient (Re => Re_M)` |
| `Haider_Levenspiel_Drag_Coefficient` | `Drag_Curve` | `Haider_Levenspiel_Drag_Coefficient (Re => Re)` | `Haider_Levenspiel_Drag_Coefficient (Re => Re_M)` |
| `Morrison_Drag_Coefficient` | `Drag_Curve` | `Morrison_Drag_Coefficient (Re => Re)` | `Morrison_Drag_Coefficient (Re => Re_M)` |
| `Cheng_Drag_Coefficient` | `Drag_Simple` | `Cheng_Drag_Coefficient (Re => Re)` | `Cheng_Drag_Coefficient (Re => Re_M)` |
| `Engelund_Hansen_Drag_Coefficient` | `Drag_Simple` | `Engelund_Hansen_Drag_Coefficient (Re => Re)` | `Engelund_Hansen_Drag_Coefficient (Re => Re_M)` |
| `Ganser_Drag_Coefficient` | `Drag_Simple` | `Ganser_Drag_Coefficient (Re => Re, Sphericity => Sphericity)` | `Ganser_Drag_Coefficient (Re => Re_M, Sphericity => Sphericity_M)` |
| `Graf_Drag_Coefficient` | `Drag_Simple` | `Graf_Drag_Coefficient (Re => Re)` | `Graf_Drag_Coefficient (Re => Re_M)` |
| `Hadamard_Rybczynski_Drag_Coefficient` | `Drag_Simple` | `Hadamard_Rybczynski_Drag_Coefficient (Re => Re, Viscosity_Ratio => Viscosity_Ratio)` | `Hadamard_Rybczynski_Drag_Coefficient (Re => Re_M, Viscosity_Ratio => Viscosity_Ratio_M)` |
| `Hadamard_Rybczynski_Factor` | `Drag_Simple` | `Hadamard_Rybczynski_Factor (Viscosity_Ratio => Viscosity_Ratio)` | `Hadamard_Rybczynski_Factor (Viscosity_Ratio => Viscosity_Ratio_M)` |
| `Hadamard_Rybczynski_Terminal_Velocity` | `Drag_Simple` | `Hadamard_Rybczynski_Terminal_Velocity (Diameter => Diameter, Rho_Particle => Rho_Particle, Rho_Fluid => Rho_Fluid, Mu => Mu, Mu_Particle => Mu_Particle, G => G)` | `Hadamard_Rybczynski_Terminal_Velocity (Diameter => Diameter_M, Rho_Particle => Rho_Particle_M, Rho_Fluid => Rho_Fluid_M, Mu => Mu_M, Mu_Particle => Mu_Particle_M, G => G_M)` |
| `Haider_Levenspiel_Shape_Drag_Coefficient` | `Drag_Simple` | `Haider_Levenspiel_Shape_Drag_Coefficient (Re => Re, Sphericity => Sphericity)` | `Haider_Levenspiel_Shape_Drag_Coefficient (Re => Re_M, Sphericity => Sphericity_M)` |
| `Holzer_Sommerfeld_Drag_Coefficient` | `Drag_Simple` | `Holzer_Sommerfeld_Drag_Coefficient (Re => Re, Sphericity => Sphericity, Crosswise_Sphericity => Crosswise_Sphericity)` | `Holzer_Sommerfeld_Drag_Coefficient (Re => Re_M, Sphericity => Sphericity_M, Crosswise_Sphericity => Crosswise_Sphericity_M)` |
| `Khan_Richardson_Drag_Coefficient` | `Drag_Simple` | `Khan_Richardson_Drag_Coefficient (Re => Re)` | `Khan_Richardson_Drag_Coefficient (Re => Re_M)` |
| `Mikhailov_Freire_Drag_Coefficient` | `Drag_Simple` | `Mikhailov_Freire_Drag_Coefficient (Re => Re)` | `Mikhailov_Freire_Drag_Coefficient (Re => Re_M)` |
| `Rouse_Drag_Coefficient` | `Drag_Simple` | `Rouse_Drag_Coefficient (Re => Re)` | `Rouse_Drag_Coefficient (Re => Re_M)` |
| `Swamee_Ojha_Drag_Coefficient` | `Drag_Simple` | `Swamee_Ojha_Drag_Coefficient (Re => Re)` | `Swamee_Ojha_Drag_Coefficient (Re => Re_M)` |
| `Tran_Cong_Drag_Coefficient` | `Drag_Simple` | `Tran_Cong_Drag_Coefficient (Re => Re, Diameter_Ratio => Diameter_Ratio, Circularity => Circularity)` | `Tran_Cong_Drag_Coefficient (Re => Re_M, Diameter_Ratio => Diameter_Ratio_M, Circularity => Circularity_M)` |
| `Bubble_Drag_Coefficient_Tomiyama_Clean` | `Fluid_Particle` | `Bubble_Drag_Coefficient_Tomiyama_Clean (Re => Re, Eotvos => Eotvos)` | `Bubble_Drag_Coefficient_Tomiyama_Clean (Re => Re_M, Eotvos => Eotvos_M)` |
| `Bubble_Drag_Coefficient_Tomiyama_Contaminated` | `Fluid_Particle` | `Bubble_Drag_Coefficient_Tomiyama_Contaminated (Re => Re, Eotvos => Eotvos)` | `Bubble_Drag_Coefficient_Tomiyama_Contaminated (Re => Re_M, Eotvos => Eotvos_M)` |
| `Davies_Taylor_Bubble_Velocity` | `Fluid_Particle` | `Davies_Taylor_Bubble_Velocity (Curvature_Radius => Curvature_Radius, G => G)` | `Davies_Taylor_Bubble_Velocity (Curvature_Radius => Curvature_Radius_M, G => G_M)` |
| `Distorted_Drag_Coefficient_Ishii_Zuber` | `Fluid_Particle` | `Distorted_Drag_Coefficient_Ishii_Zuber (Eotvos => Eotvos)` | `Distorted_Drag_Coefficient_Ishii_Zuber (Eotvos => Eotvos_M)` |
| `Eotvos_Number` | `Fluid_Particle` | `Eotvos_Number (Diameter => Diameter, Rho_Particle => Rho_Particle, Rho_Fluid => Rho_Fluid, Surface_Tension => Surface_Tension, G => G)` | `Eotvos_Number (Diameter => Diameter_M, Rho_Particle => Rho_Particle_M, Rho_Fluid => Rho_Fluid_M, Surface_Tension => Surface_Tension_M, G => G_M)` |
| `Grace_Terminal_Velocity` | `Fluid_Particle` | `Grace_Terminal_Velocity (Diameter => Diameter, Rho_Particle => Rho_Particle, Rho_Fluid => Rho_Fluid, Mu => Mu, Surface_Tension => Surface_Tension, G => G)` | `Grace_Terminal_Velocity (Diameter => Diameter_M, Rho_Particle => Rho_Particle_M, Rho_Fluid => Rho_Fluid_M, Mu => Mu_M, Surface_Tension => Surface_Tension_M, G => G_M)` |
| `Mendelson_Bubble_Velocity` | `Fluid_Particle` | `Mendelson_Bubble_Velocity (Diameter => Diameter, Rho_Fluid => Rho_Fluid, Surface_Tension => Surface_Tension, G => G)` | `Mendelson_Bubble_Velocity (Diameter => Diameter_M, Rho_Fluid => Rho_Fluid_M, Surface_Tension => Surface_Tension_M, G => G_M)` |
| `Morton_Number` | `Fluid_Particle` | `Morton_Number (Rho_Particle => Rho_Particle, Rho_Fluid => Rho_Fluid, Mu => Mu, Surface_Tension => Surface_Tension, G => G)` | `Morton_Number (Rho_Particle => Rho_Particle_M, Rho_Fluid => Rho_Fluid_M, Mu => Mu_M, Surface_Tension => Surface_Tension_M, G => G_M)` |
| `Babu_Minimum_Fluidization_Reynolds` | `Fluidization` | `Babu_Minimum_Fluidization_Reynolds (Ar => Ar)` | `Babu_Minimum_Fluidization_Reynolds (Ar => Ar_M)` |
| `Bed_Height_At_Voidage` | `Fluidization` | `Bed_Height_At_Voidage (Height0 => Height0, Voidage0 => Voidage0, Voidage => Voidage)` | `Bed_Height_At_Voidage (Height0 => Height0_M, Voidage0 => Voidage0_M, Voidage => Voidage_M)` |
| `Chitester_Minimum_Fluidization_Reynolds` | `Fluidization` | `Chitester_Minimum_Fluidization_Reynolds (Ar => Ar)` | `Chitester_Minimum_Fluidization_Reynolds (Ar => Ar_M)` |
| `Ergun_Minimum_Fluidization_Reynolds` | `Fluidization` | `Ergun_Minimum_Fluidization_Reynolds (Ar => Ar, Voidage => Voidage, Sphericity => Sphericity)` | `Ergun_Minimum_Fluidization_Reynolds (Ar => Ar_M, Voidage => Voidage_M, Sphericity => Sphericity_M)` |
| `Ergun_Pressure_Gradient` | `Fluidization` | `Ergun_Pressure_Gradient (Diameter => Diameter, Voidage => Voidage, Velocity => Velocity, Rho_Fluid => Rho_Fluid, Mu => Mu)` | `Ergun_Pressure_Gradient (Diameter => Diameter_M, Voidage => Voidage_M, Velocity => Velocity_M, Rho_Fluid => Rho_Fluid_M, Mu => Mu_M)` |
| `Ergun_Superficial_Velocity` | `Fluidization` | `Ergun_Superficial_Velocity (Diameter => Diameter, Voidage => Voidage, Gradient => Gradient, Rho_Fluid => Rho_Fluid, Mu => Mu)` | `Ergun_Superficial_Velocity (Diameter => Diameter_M, Voidage => Voidage_M, Gradient => Gradient_M, Rho_Fluid => Rho_Fluid_M, Mu => Mu_M)` |
| `Fluidized_Bed_Pressure_Drop` | `Fluidization` | `Fluidized_Bed_Pressure_Drop (Height => Height, Voidage => Voidage, Rho_Particle => Rho_Particle, Rho_Fluid => Rho_Fluid, G => G)` | `Fluidized_Bed_Pressure_Drop (Height => Height_M, Voidage => Voidage_M, Rho_Particle => Rho_Particle_M, Rho_Fluid => Rho_Fluid_M, G => G_M)` |
| `Grace_Minimum_Fluidization_Reynolds` | `Fluidization` | `Grace_Minimum_Fluidization_Reynolds (Ar => Ar)` | `Grace_Minimum_Fluidization_Reynolds (Ar => Ar_M)` |
| `Kozeny_Carman_Pressure_Gradient` | `Fluidization` | `Kozeny_Carman_Pressure_Gradient (Diameter => Diameter, Voidage => Voidage, Velocity => Velocity, Rho_Fluid => Rho_Fluid, Mu => Mu)` | `Kozeny_Carman_Pressure_Gradient (Diameter => Diameter_M, Voidage => Voidage_M, Velocity => Velocity_M, Rho_Fluid => Rho_Fluid_M, Mu => Mu_M)` |
| `Kta_Pressure_Gradient` | `Fluidization` | `Kta_Pressure_Gradient (Diameter => Diameter, Voidage => Voidage, Velocity => Velocity, Rho_Fluid => Rho_Fluid, Mu => Mu)` | `Kta_Pressure_Gradient (Diameter => Diameter_M, Voidage => Voidage_M, Velocity => Velocity_M, Rho_Fluid => Rho_Fluid_M, Mu => Mu_M)` |
| `Richardson_Minimum_Fluidization_Reynolds` | `Fluidization` | `Richardson_Minimum_Fluidization_Reynolds (Ar => Ar)` | `Richardson_Minimum_Fluidization_Reynolds (Ar => Ar_M)` |
| `Saxena_Vogel_Minimum_Fluidization_Reynolds` | `Fluidization` | `Saxena_Vogel_Minimum_Fluidization_Reynolds (Ar => Ar)` | `Saxena_Vogel_Minimum_Fluidization_Reynolds (Ar => Ar_M)` |
| `Thonglimp_Minimum_Fluidization_Reynolds` | `Fluidization` | `Thonglimp_Minimum_Fluidization_Reynolds (Ar => Ar)` | `Thonglimp_Minimum_Fluidization_Reynolds (Ar => Ar_M)` |
| `Wen_Yu_Minimum_Fluidization_Reynolds` | `Fluidization` | `Wen_Yu_Minimum_Fluidization_Reynolds (Ar => Ar)` | `Wen_Yu_Minimum_Fluidization_Reynolds (Ar => Ar_M)` |
| `Wen_Yu_Voidage_Inertial` | `Fluidization` | `Wen_Yu_Voidage_Inertial (Sphericity => Sphericity)` | `Wen_Yu_Voidage_Inertial (Sphericity => Sphericity_M)` |
| `Wen_Yu_Voidage_Viscous` | `Fluidization` | `Wen_Yu_Voidage_Viscous (Sphericity => Sphericity)` | `Wen_Yu_Voidage_Viscous (Sphericity => Sphericity_M)` |
| `Di_Felice_Wall_Factor` | `Hindered` | `Di_Felice_Wall_Factor (Re => Re, Wall_Ratio => Wall_Ratio)` | `Di_Felice_Wall_Factor (Re => Re_M, Wall_Ratio => Wall_Ratio_M)` |
| `Expanded_Bed_Voidage` | `Hindered` | `Expanded_Bed_Voidage (Velocity => Velocity, V_Terminal => V_Terminal, Exponent => Exponent)` | `Expanded_Bed_Voidage (Velocity => Velocity_M, V_Terminal => V_Terminal_M, Exponent => Exponent_M)` |
| `Francis_Wall_Factor` | `Hindered` | `Francis_Wall_Factor (Wall_Ratio => Wall_Ratio)` | `Francis_Wall_Factor (Wall_Ratio => Wall_Ratio_M)` |
| `Garside_Al_Dibouni_Exponent` | `Hindered` | `Garside_Al_Dibouni_Exponent (Re => Re)` | `Garside_Al_Dibouni_Exponent (Re => Re_M)` |
| `Haberman_Sayre_Wall_Factor` | `Hindered` | `Haberman_Sayre_Wall_Factor (Wall_Ratio => Wall_Ratio)` | `Haberman_Sayre_Wall_Factor (Wall_Ratio => Wall_Ratio_M)` |
| `Hindered_Settling_Velocity` | `Hindered` | `Hindered_Settling_Velocity (V_Terminal => V_Terminal, Voidage => Voidage, Exponent => Exponent)` | `Hindered_Settling_Velocity (V_Terminal => V_Terminal_M, Voidage => Voidage_M, Exponent => Exponent_M)` |
| `Munroe_Wall_Factor` | `Hindered` | `Munroe_Wall_Factor (Wall_Ratio => Wall_Ratio)` | `Munroe_Wall_Factor (Wall_Ratio => Wall_Ratio_M)` |
| `Richardson_Zaki_Exponent` | `Hindered` | `Richardson_Zaki_Exponent (Re => Re, Wall_Ratio => Wall_Ratio)` | `Richardson_Zaki_Exponent (Re => Re_M, Wall_Ratio => Wall_Ratio_M)` |
| `Rowe_Exponent` | `Hindered` | `Rowe_Exponent (Re => Re)` | `Rowe_Exponent (Re => Re_M)` |
| `Gravity_Yield_Number` | `Non_Newtonian` | `Gravity_Yield_Number (Yield_Stress => Yield_Stress, Diameter => Diameter, Rho_Particle => Rho_Particle, Rho_Fluid => Rho_Fluid, G => G)` | `Gravity_Yield_Number (Yield_Stress => Yield_Stress_M, Diameter => Diameter_M, Rho_Particle => Rho_Particle_M, Rho_Fluid => Rho_Fluid_M, G => G_M)` |
| `Power_Law_Drag_Coefficient_Amu` | `Non_Newtonian` | `Power_Law_Drag_Coefficient_Amu (Re => Re, Flow_Index => Flow_Index)` | `Power_Law_Drag_Coefficient_Amu (Re => Re_M, Flow_Index => Flow_Index_M)` |
| `Power_Law_Drag_Coefficient_Kmy` | `Non_Newtonian` | `Power_Law_Drag_Coefficient_Kmy (Re => Re, Flow_Index => Flow_Index)` | `Power_Law_Drag_Coefficient_Kmy (Re => Re_M, Flow_Index => Flow_Index_M)` |
| `Power_Law_Particle_Reynolds_Number` | `Non_Newtonian` | `Power_Law_Particle_Reynolds_Number (Velocity => Velocity, Diameter => Diameter, Rho_Fluid => Rho_Fluid, Consistency => Consistency, Flow_Index => Flow_Index)` | `Power_Law_Particle_Reynolds_Number (Velocity => Velocity_M, Diameter => Diameter_M, Rho_Fluid => Rho_Fluid_M, Consistency => Consistency_M, Flow_Index => Flow_Index_M)` |
| `Power_Law_Terminal_Velocity_Amu` | `Non_Newtonian` | `Power_Law_Terminal_Velocity_Amu (Diameter => Diameter, Rho_Particle => Rho_Particle, Rho_Fluid => Rho_Fluid, Consistency => Consistency, Flow_Index => Flow_Index, G => G)` | `Power_Law_Terminal_Velocity_Amu (Diameter => Diameter_M, Rho_Particle => Rho_Particle_M, Rho_Fluid => Rho_Fluid_M, Consistency => Consistency_M, Flow_Index => Flow_Index_M, G => G_M)` |
| `Power_Law_Terminal_Velocity_Kmy` | `Non_Newtonian` | `Power_Law_Terminal_Velocity_Kmy (Diameter => Diameter, Rho_Particle => Rho_Particle, Rho_Fluid => Rho_Fluid, Consistency => Consistency, Flow_Index => Flow_Index, G => G)` | `Power_Law_Terminal_Velocity_Kmy (Diameter => Diameter_M, Rho_Particle => Rho_Particle_M, Rho_Fluid => Rho_Fluid_M, Consistency => Consistency_M, Flow_Index => Flow_Index_M, G => G_M)` |
| `Archimedes_Number` | `Numbers` | `Archimedes_Number (Diameter => Diameter, Rho_Particle => Rho_Particle, Rho_Fluid => Rho_Fluid, Mu => Mu, G => G)` | `Archimedes_Number (Diameter => Diameter_M, Rho_Particle => Rho_Particle_M, Rho_Fluid => Rho_Fluid_M, Mu => Mu_M, G => G_M)` |
| `Dimensionless_Diameter` | `Numbers` | `Dimensionless_Diameter (Diameter => Diameter, Rho_Particle => Rho_Particle, Rho_Fluid => Rho_Fluid, Mu => Mu, G => G)` | `Dimensionless_Diameter (Diameter => Diameter_M, Rho_Particle => Rho_Particle_M, Rho_Fluid => Rho_Fluid_M, Mu => Mu_M, G => G_M)` |
| `Dimensionless_Velocity` | `Numbers` | `Dimensionless_Velocity (Velocity => Velocity, Rho_Particle => Rho_Particle, Rho_Fluid => Rho_Fluid, Mu => Mu, G => G)` | `Dimensionless_Velocity (Velocity => Velocity_M, Rho_Particle => Rho_Particle_M, Rho_Fluid => Rho_Fluid_M, Mu => Mu_M, G => G_M)` |
| `Ferguson_Church_Dimensionless_Velocity` | `Numbers` | `Ferguson_Church_Dimensionless_Velocity (D_Star => D_Star, C1 => C1, C2 => C2)` | `Ferguson_Church_Dimensionless_Velocity (D_Star => D_Star_M, C1 => C1_M, C2 => C2_M)` |
| `Packed_Bed_Reynolds_Number` | `Numbers` | `Packed_Bed_Reynolds_Number (Velocity => Velocity, Diameter => Diameter, Rho_Fluid => Rho_Fluid, Mu => Mu, Voidage => Voidage)` | `Packed_Bed_Reynolds_Number (Velocity => Velocity_M, Diameter => Diameter_M, Rho_Fluid => Rho_Fluid_M, Mu => Mu_M, Voidage => Voidage_M)` |
| `Particle_Reynolds_Number` | `Numbers` | `Particle_Reynolds_Number (Velocity => Velocity, Diameter => Diameter, Rho_Fluid => Rho_Fluid, Mu => Mu)` | `Particle_Reynolds_Number (Velocity => Velocity_M, Diameter => Diameter_M, Rho_Fluid => Rho_Fluid_M, Mu => Mu_M)` |
| `Stokes_Number` | `Numbers` | `Stokes_Number (Velocity => Velocity, Diameter => Diameter, Rho_Particle => Rho_Particle, Mu => Mu, Length => Length)` | `Stokes_Number (Velocity => Velocity_M, Diameter => Diameter_M, Rho_Particle => Rho_Particle_M, Mu => Mu_M, Length => Length_M)` |
| `Random_Bed_Voidage_Dixon` | `Random_Bed` | `Random_Bed_Voidage_Dixon (Diameter_Ratio => Diameter_Ratio)` | `Random_Bed_Voidage_Dixon (Diameter_Ratio => Diameter_Ratio_M)` |
| `Random_Bed_Voidage_Jeschar` | `Random_Bed` | `Random_Bed_Voidage_Jeschar (Diameter_Ratio => Diameter_Ratio)` | `Random_Bed_Voidage_Jeschar (Diameter_Ratio => Diameter_Ratio_M)` |
| `Stokes_Terminal_Velocity` | `Terminal` | `Stokes_Terminal_Velocity (Diameter => Diameter, Rho_Particle => Rho_Particle, Rho_Fluid => Rho_Fluid, Mu => Mu, G => G)` | `Stokes_Terminal_Velocity (Diameter => Diameter_M, Rho_Particle => Rho_Particle_M, Rho_Fluid => Rho_Fluid_M, Mu => Mu_M, G => G_M)` |
| `Stokes_Relaxation_Time` | `Transient` | `Stokes_Relaxation_Time (Diameter => Diameter, Rho_Particle => Rho_Particle, Mu => Mu)` | `Stokes_Relaxation_Time (Diameter => Diameter_M, Rho_Particle => Rho_Particle_M, Mu => Mu_M)` |
| `Stokes_Transient_Distance` | `Transient` | `Stokes_Transient_Distance (Time => Time, Tau => Tau, V0 => V0, V_Terminal => V_Terminal)` | `Stokes_Transient_Distance (Time => Time_M, Tau => Tau_M, V0 => V0_M, V_Terminal => V_Terminal_M)` |
| `Stokes_Transient_Velocity` | `Transient` | `Stokes_Transient_Velocity (Time => Time, Tau => Tau, V0 => V0, V_Terminal => V_Terminal)` | `Stokes_Transient_Velocity (Time => Time_M, Tau => Tau_M, V0 => V0_M, V_Terminal => V_Terminal_M)` |

<!-- ada-uncertain:end -->

## Release notes

### 0.1.1

The first Ada release. It has 48 functions.

Not in this language: batch_kernel, oseen_drag_coefficient_batch, rouse_drag_coefficient_batch, stokes_drag_coefficient_batch

## Licence

MIT OR Apache-2.0, at your option.

## Under another name

The Ganser, Holzer-Sommerfeld, Haider-Levenspiel shape and Tran-Cong drag coefficients (`ganser_drag_coefficient`, `holzer_sommerfeld_drag_coefficient`, `haider_levenspiel_shape_drag_coefficient`, `tran_cong_drag_coefficient`) are the kinds of `Drag_Law` in package `Law`. They also have a subprogram of their own in package `Drag_Simple`.

## Technical notes

The gate checks the Ada package with AUnit tests, `gnatcheck` and `gnatprove`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Under another name

The Ganser, Holzer-Sommerfeld, Haider-Levenspiel shape and Tran-Cong drag coefficients (`ganser_drag_coefficient`, `holzer_sommerfeld_drag_coefficient`, `haider_levenspiel_shape_drag_coefficient`, `tran_cong_drag_coefficient`) are the kinds of `Drag_Law` in package `Law`. They also have a subprogram of their own in package `Drag_Simple`.
