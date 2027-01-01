# ricemath-fluid-particles

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-particles/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-particles/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-particles/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-particles/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-particles/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-particles/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-particles/blob/main/cobol/README.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-particles/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-particles/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-particles/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-particles/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-particles/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-particles/blob/main/vb/README.md)

## In plain words

This library tells you how small solid particles move through a [fluid](https://en.wikipedia.org/wiki/Fluid), such as a sand grain that sinks in water. It also tells you how a fluid flows through a tube that is full of grains.

![A particle falls at a steady speed when the pull of gravity equals the push of buoyancy and drag together.](../images/forces-on-a-falling-particle.svg)

**What you can do with it:**
- Find how fast a sand grain sinks in water: [`stokes_terminal_velocity`](#stokes_terminal_velocity) for slow flow, or [`terminal_velocity`](#terminal_velocity) with any drag law.
- Check if the flow around a particle is smooth or turbulent: [`particle_reynolds_number`](#particle_reynolds_number).
- Get the drag on a sphere or on a grain that is not round: [`schiller_naumann_drag_coefficient`](#schiller_naumann_drag_coefficient) and [`ganser_drag_coefficient`](#ganser_drag_coefficient).
- Follow the speed and the distance of a particle after it starts to fall: [`stokes_transient_velocity`](#stokes_transient_velocity) and [`stokes_transient_distance`](#stokes_transient_distance).
- Find how much slower a crowd of particles settles: [`hindered_settling_velocity`](#hindered_settling_velocity).
- Find the pressure that a fluid loses in a packed bed: [`ergun_pressure_gradient`](#ergun_pressure_gradient).
- Find the flow at which a bed of grains starts to float: [`wen_yu_minimum_fluidization_reynolds`](#wen_yu_minimum_fluidization_reynolds).
- Pick the drag law with a setting of your program: [`drag_coefficient`](#drag_coefficient).

**Who uses it:**
- Chemical engineers size packed columns and fluidized bed reactors, and the pumps for them.
- Water-treatment engineers design settling tanks and sand filters.
- River and coastal engineers estimate how fast sand and silt settle in water.
- Students check the hand calculations of a fluid-mechanics course.

**Main topics:**
- [Reynolds number](https://en.wikipedia.org/wiki/Reynolds_number) and [Archimedes number](https://en.wikipedia.org/wiki/Archimedes_number): two numbers with no unit that tell the type of flow and the strength of gravity against viscosity.
- [Drag coefficient](https://en.wikipedia.org/wiki/Drag_coefficient): how hard the fluid pushes against a moving sphere or a grain that is not round.
- [Terminal velocity](https://en.wikipedia.org/wiki/Terminal_velocity): the steady speed of a falling particle.
- [Stokes' law](https://en.wikipedia.org/wiki/Stokes%27_law): the classical formulas for slow, smooth flow, and how a particle changes its speed with time.
- [Sedimentation](https://en.wikipedia.org/wiki/Sedimentation): why a crowd of particles settles slower than one particle.
- [Pressure drop](https://en.wikipedia.org/wiki/Pressure_drop) in a [packed bed](https://en.wikipedia.org/wiki/Packed_bed): the pressure that the fluid loses between the grains (the [Ergun equation](https://en.wikipedia.org/wiki/Ergun_equation)).
- [Fluidization](https://en.wikipedia.org/wiki/Fluidization): the flow at which a bed of grains starts to float like a liquid.

**A small example.** A sand grain of 0.1 mm diameter (2650 kg/m^3) sinks in water (1000 kg/m^3, viscosity 1e-3 Pa s). The [Archimedes number](https://en.wikipedia.org/wiki/Archimedes_number) of this grain is 16.18 (this value is in the doc test of [`archimedes_number`](#archimedes_number)). The Reynolds number of its fall is below 1 (about 0.9), so the [Stokes' law](https://en.wikipedia.org/wiki/Stokes%27_law) applies:

```rust
use ricemath_fluid_particles::stokes_terminal_velocity;
let speed = stokes_terminal_velocity(1e-4_f64, 2650.0, 1000.0, 1e-3, 9.80665)?;
// speed = 0.008989... m/s, about 9 mm each second
```

You give SI units (metres, kilograms, seconds). You get a number back, or an error that says what is wrong with your input. The library never guesses outside the range where a published method is valid.

## Words to know

Hover over a word with a dotted line to see its meaning.

- **[Fluid](https://en.wikipedia.org/wiki/Fluid):** A gas or a liquid, such as air or water.
- **Particle:** A small solid piece in a fluid, such as a grain of sand.
- **[Drag](https://en.wikipedia.org/wiki/Drag_%28physics%29):** The force of the fluid that pushes against a moving particle.
- **[Drag coefficient](https://en.wikipedia.org/wiki/Drag_coefficient) (`Cd`):** A number that tells how strong the drag is for a given shape and speed.
- **[Reynolds number](https://en.wikipedia.org/wiki/Reynolds_number) (`Re`):** A number with no unit that tells if a flow is smooth (small number) or turbulent (big number).
- **[Archimedes number](https://en.wikipedia.org/wiki/Archimedes_number) (`Ar`):** A number with no unit that compares the pull of gravity with the effect of the fluid viscosity.
- **[Dimensionless number](https://en.wikipedia.org/wiki/Dimensionless_quantity):** A number that has no unit, such as `Re`, `Ar` and `Cd`.
- **[Viscosity](https://en.wikipedia.org/wiki/Viscosity) (`mu`):** How thick a fluid is. Honey has a high viscosity and air has a low one. This library uses the [dynamic viscosity](https://en.wikipedia.org/wiki/Dynamic_viscosity) in Pa s.
- **[Density](https://en.wikipedia.org/wiki/Density) (`rho`):** The mass of a material in each cubic metre, in kg/m^3.
- **[Terminal velocity](https://en.wikipedia.org/wiki/Terminal_velocity):** The steady speed that a falling particle reaches when gravity and drag are equal.
- **Relaxation time:** The time that a particle needs to adjust to a change of the fluid speed. <abbr title="After one relaxation time, the speed has moved about 63 % of the way to its new value.">(what it means)</abbr>
- **[Sphericity](https://en.wikipedia.org/wiki/Sphericity):** A number from 0 to 1 that tells how close a particle is to a sphere. 1 is a perfect sphere.
- **[Voidage](https://en.wikipedia.org/wiki/Porosity):** The part of a volume that is empty, or full of fluid, between the particles.
- **[Packed bed](https://en.wikipedia.org/wiki/Packed_bed):** A tube or a tank that is full of grains, with fluid that flows between them.
- **[Superficial velocity](https://en.wikipedia.org/wiki/Superficial_velocity):** The speed that the fluid would have if the bed were empty.
- **[Pressure gradient](https://en.wikipedia.org/wiki/Pressure_gradient):** The pressure that the fluid loses in each metre of bed, in Pa/m. The total loss over the bed is the [pressure drop](https://en.wikipedia.org/wiki/Pressure_drop).
- **[Fluidization](https://en.wikipedia.org/wiki/Fluidization):** The state of a bed of grains that floats like a liquid because fluid flows up through it fast enough.
- **<abbr title="The slower fall of a particle when many other particles are close to it.">Hindered settling</abbr>:** The slower settling of a particle when many other particles are close to it. See also [sedimentation](https://en.wikipedia.org/wiki/Sedimentation).
- **<abbr title="The particle diameter divided by the tube diameter. A small number means the wall has little effect.">Wall ratio</abbr>:** The particle diameter divided by the tube diameter.
- **[Closed formula](https://en.wikipedia.org/wiki/Closed-form_expression):** A formula that gives the answer in one step, with no repeated search.
- **[Correlation or curve fit](https://en.wikipedia.org/wiki/Curve_fitting):** A formula that was fitted to measured data. Each one holds only in a stated range.
- **<abbr title="The sphere that has the same volume as the particle. Its diameter replaces the diameter of an odd shape.">Equal-volume sphere</abbr>:** The sphere that has the same volume as the grain. It defines the sphericity.
- **<abbr title="The number n in v = v_terminal * voidage^n. It tells how strongly a crowd slows the settling.">Exponent `n`</abbr>:** The power in the rule for hindered settling.

## How the parts fit together

The usual order of calls goes from the properties of the fluid and the particle to a number that you need.

![A map of the function groups. The dimensionless numbers feed the drag laws and the solvers. The solvers give the speed of a falling particle. Packed bed and fluidization functions stand beside them.](../images/how-the-parts-fit-together.svg)

- **Start with the numbers.** [`particle_reynolds_number`](#particle_reynolds_number) needs a speed. [`archimedes_number`](#archimedes_number) needs no speed. [`packed_bed_reynolds_number`](#packed_bed_reynolds_number) is for grains in a bed.
- **Drag of a sphere.** The ten laws from [`stokes_drag_coefficient`](#stokes_drag_coefficient) to [`rouse_drag_coefficient`](#rouse_drag_coefficient) turn `Re` into `Cd`. Each law has its own range of `Re`. Use [`stokes_drag_coefficient`](#stokes_drag_coefficient) up to 1, [`oseen_drag_coefficient`](#oseen_drag_coefficient) up to 5, and [`schiller_naumann_drag_coefficient`](#schiller_naumann_drag_coefficient) up to 1000. For faster flow, use [`clift_gauvin_drag_coefficient`](#clift_gauvin_drag_coefficient) or [`morrison_drag_coefficient`](#morrison_drag_coefficient).
- **Grain that is not round.** [`haider_levenspiel_shape_drag_coefficient`](#haider_levenspiel_shape_drag_coefficient) and [`ganser_drag_coefficient`](#ganser_drag_coefficient) add the sphericity.
- **Speed of a falling particle.** [`stokes_terminal_velocity`](#stokes_terminal_velocity) is the quick formula for slow flow. Use [`terminal_velocity`](#terminal_velocity) with your own drag function, or [`settling_velocity`](#settling_velocity) with a `DragLaw`. Both call [`terminal_reynolds_number`](#terminal_reynolds_number) inside, which uses [`archimedes_number`](#archimedes_number).
- **Speed and distance with time.** [`stokes_relaxation_time`](#stokes_relaxation_time) gives `tau`. Then [`stokes_transient_velocity`](#stokes_transient_velocity) and [`stokes_transient_distance`](#stokes_transient_distance) follow the fall.
- **Crowd of particles.** Take `n` from [`richardson_zaki_exponent`](#richardson_zaki_exponent), [`garside_al_dibouni_exponent`](#garside_al_dibouni_exponent) or [`rowe_exponent`](#rowe_exponent). Then [`hindered_settling_velocity`](#hindered_settling_velocity) gives the speed, and [`expanded_bed_voidage`](#expanded_bed_voidage) gives the voidage of an expanding bed.
- **Flow through a packed bed.** [`ergun_pressure_gradient`](#ergun_pressure_gradient) (no range limit), [`kta_pressure_gradient`](#kta_pressure_gradient) and [`kozeny_carman_pressure_gradient`](#kozeny_carman_pressure_gradient) give the pressure loss. [`ergun_superficial_velocity`](#ergun_superficial_velocity) reverses the Ergun result.
- **Start of fluidization.** [`ergun_minimum_fluidization_reynolds`](#ergun_minimum_fluidization_reynolds) needs the voidage and the sphericity. [`wen_yu_minimum_fluidization_reynolds`](#wen_yu_minimum_fluidization_reynolds), [`chitester_minimum_fluidization_reynolds`](#chitester_minimum_fluidization_reynolds) and [`grace_minimum_fluidization_reynolds`](#grace_minimum_fluidization_reynolds) need only `Ar`.
- **Choose a law by a setting.** [`drag_coefficient`](#drag_coefficient) and [`settling_velocity`](#settling_velocity) take a `DragLaw` value.
- **Many values.** The batch functions ([`stokes_drag_coefficient_batch`](#stokes_drag_coefficient_batch), [`oseen_drag_coefficient_batch`](#oseen_drag_coefficient_batch), [`rouse_drag_coefficient_batch`](#rouse_drag_coefficient_batch)) work on slices of `Re`.

![The three states of a bed of grains as the upward flow grows: a fixed bed, the start of fluidization, and an expanded bed.](../images/bed-states.svg)

## Dimensionless numbers

The plain `name` form takes `f64`; `name_f32` takes `f32` and rounds once. `name_u` takes measured numbers. `name_ratio` takes integers and exact ratios. An exact ratio result stays exact; other ratio results round once. A 64-bit integer that `f64` cannot hold returns an error instead of rounding. The full list is in `docs/number-forms.tsv`. For example, `stokes_drag_coefficient(0.5_f64)` gives `Ok(48.0)`, `stokes_drag_coefficient_f32(0.5_f32)` gives `Ok(48.0)`, `stokes_drag_coefficient_u(Measured::new(0.5_f64, 0.001))` gives a measured result near `48.0`, and `stokes_drag_coefficient_ratio((1, 2))` gives `48/1`.

A dimensionless number has no unit. These three numbers help you judge the flow around a particle.

### `particle_reynolds_number`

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

**Method:** It multiplies density, speed and diameter, and divides by the viscosity.

**Sources:** written out in docs/methods/numbers.md#particle_reynolds_number (definition in this repository).

**More detail:** The [Reynolds number](https://en.wikipedia.org/wiki/Reynolds_number) compares the push of the fluid's own motion with the drag from its viscosity. A value below about 1 means slow, smooth flow around the particle. A big value means turbulent flow. The formula is `rho_fluid * |velocity| * diameter / mu`, with the [dynamic viscosity](https://en.wikipedia.org/wiki/Dynamic_viscosity) `mu` in Pa s (not the kinematic viscosity). The function ignores the sign of `velocity`, and a speed of 0 gives 0.

**How it fits:** Give the result to a drag function such as [`stokes_drag_coefficient`](#stokes_drag_coefficient) or [`schiller_naumann_drag_coefficient`](#schiller_naumann_drag_coefficient). For a bed of grains, use [`packed_bed_reynolds_number`](#packed_bed_reynolds_number) instead.

### `packed_bed_reynolds_number`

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

**Method:** It takes the particle Reynolds number and divides it by one minus the voidage.

**Sources:** written out in docs/methods/numbers.md#packed_bed_reynolds_number (definition in this repository).

**More detail:** This is the [Reynolds number](https://en.wikipedia.org/wiki/Reynolds_number) of the flow between the grains of a [packed bed](https://en.wikipedia.org/wiki/Packed_bed). It is the particle Reynolds number divided by one minus the [voidage](https://en.wikipedia.org/wiki/Porosity): `rho_fluid * |velocity| * diameter / (mu * (1 - voidage))`. Use the [superficial velocity](https://en.wikipedia.org/wiki/Superficial_velocity), that is the speed in the empty tube, and not the faster speed in the gaps between grains. The function ignores the sign of `velocity`. A `voidage` of 1 is not valid.

**How it fits:** The pressure-drop functions [`kta_pressure_gradient`](#kta_pressure_gradient) and [`kozeny_carman_pressure_gradient`](#kozeny_carman_pressure_gradient) use this number to check their ranges. For one single particle, use [`particle_reynolds_number`](#particle_reynolds_number).

### `archimedes_number`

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

**Method:** It combines the density difference, gravity, diameter and viscosity in one number.

**Sources:** written out in docs/methods/numbers.md#archimedes_number (definition in this repository).

**More detail:** The [Archimedes number](https://en.wikipedia.org/wiki/Archimedes_number) compares the pull of gravity (less buoyancy) with the viscous force. The formula is `g * diameter^3 * rho_fluid * |rho_particle - rho_fluid| / mu^2`. It uses the absolute density difference, so a rising bubble and a sinking grain with the same difference give the same number. It needs no speed, so it is the usual start of a settling or fluidization calculation. The code never forms `diameter^3` or `mu^2` by themselves, so the single-precision type does not overflow or underflow too early. Example: a 0.1 mm sand grain (2650 kg/m^3) in water gives 16.18.

**How it fits:** Give the result to [`terminal_reynolds_number`](#terminal_reynolds_number) or to the minimum fluidization functions, for example [`wen_yu_minimum_fluidization_reynolds`](#wen_yu_minimum_fluidization_reynolds). If you already know the speed, use [`particle_reynolds_number`](#particle_reynolds_number) instead.

### `stokes_number`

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

**Example:** With `velocity` 0.1, `diameter` 1e-5, `rho_particle` 2650, `mu` 1e-3 and `length` 0.01, the result is `1.47222222222222e-4`.

**How it fits:** Use it with [`stokes_relaxation_time`](#stokes_relaxation_time) to judge if a particle follows the flow.

### `dimensionless_diameter`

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

**Method:** It computes `diameter * (g * rho_fluid * |rho_particle - rho_fluid| / mu^2)^(1/3)`.

**Sources:** written out in docs/methods/numbers.md#dimensionless_diameter (definition in this repository).

**More detail:** The result is the cube root of the Archimedes number. The code scales the factors by powers of 2 before the root, so large and small inputs do not overflow.

**How it fits:** Give the result to [`ferguson_church_dimensionless_velocity`](#ferguson_church_dimensionless_velocity). [`archimedes_number`](#archimedes_number) is the cube of this number.

### `dimensionless_velocity`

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

**Method:** It computes `|velocity| * (rho_fluid^2 / (g * mu * |rho_particle - rho_fluid|))^(1/3)`.

**Sources:** written out in docs/methods/numbers.md#dimensionless_velocity (definition in this repository).

**More detail:** The result is 0 for a speed of 0. Equal densities give no buoyant weight, so the number is not defined and the function returns `NoValue`.

**How it fits:** It is the speed counterpart of [`dimensionless_diameter`](#dimensionless_diameter); compare it with the result of [`ferguson_church_dimensionless_velocity`](#ferguson_church_dimensionless_velocity).

### `ferguson_church_dimensionless_velocity`

**In plain words:** Gives the dimensionless settling velocity of a grain from its dimensionless diameter, with the law of Ferguson and Church.

**Inputs:**
- `d_star`: the dimensionless diameter (no unit). It must be finite and 0 or more.
- `c1`: the viscous constant (no unit). It must be more than 0. The usual value is 18.
- `c2`: the shape constant (no unit). It must be more than 0. The usual values are 0.4 (smooth spheres), 1.0 (natural grains) and 1.2 (angular grains).

**Result:** The dimensionless velocity `w*` (no unit). It is 0 for `d_star` 0.

**It fails when:**
- An input is not finite, `c1` or `c2` is 0 or less, or `d_star` is below 0 (`InvalidInput`).
- The result is not finite (`NoValue`).

**Method:** It computes `d_star^2 / (c1 + sqrt(0.75 * c2 * d_star^3))` from the two scaled terms of the viscous and the inertial regime.

**Sources:** no source is named yet. Gap: source not yet in the register; no source text was read. Method: docs/methods/numbers.md#ferguson_church_dimensionless_velocity.

**More detail:** For a small grain the viscous term decides and the result is `d_star^2 / c1`. For a large grain the inertial term decides. The code combines the smaller term with the larger one, so it does not overflow.

**How it fits:** Get `d_star` from [`dimensionless_diameter`](#dimensionless_diameter). Turn the result back into a speed with the definition in [`dimensionless_velocity`](#dimensionless_velocity).

## Drag of a sphere

The drag coefficient says how hard the fluid pushes against a particle that moves in it. These functions give it for a round sphere. Each one is a different published method with its own range.

![Ten horizontal bars on a logarithmic axis. Each bar ends at the largest Reynolds number that one sphere drag function accepts, from 1 for Stokes to 1e6 for Morrison.](../images/drag-law-ranges.svg)

### `stokes_drag_coefficient`

**In plain words:** Gives the drag on a sphere when the flow is very slow and smooth. Use it for tiny particles in a thick fluid.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Method:** It divides 24 by the Reynolds number.

**Sources:** written out in docs/methods/drag_basic.md#stokes_drag_coefficient (derived in this repository).

**More detail:** [Stokes' law](https://en.wikipedia.org/wiki/Stokes%27_law) gives the drag on a sphere in very slow, smooth flow: `Cd = 24 / Re`. The drag force is then `Cd * (pi * d^2 / 4) * (rho_fluid * v^2 / 2)`. The function accepts `Re` up to 1 (`STOKES_RE_MAX`) and gives `OutOfRange` above it. Example: `Re = 0.5` gives `Cd = 48`.

**How it fits:** For `Re` above 1, use [`oseen_drag_coefficient`](#oseen_drag_coefficient) (up to 5) or [`schiller_naumann_drag_coefficient`](#schiller_naumann_drag_coefficient) (up to 1000). [`stokes_terminal_velocity`](#stokes_terminal_velocity) is built on this law.

### `oseen_drag_coefficient`

**In plain words:** Gives the drag on a sphere for slow flow, a little more exact than the Stokes value.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Method:** It is the Stokes value with one correction term.

**Sources:** no source is named yet. Gap: source not yet in the register; no source text was read. Method: docs/methods/drag_basic.md#oseen_drag_coefficient.

**More detail:** Oseen added a first correction for the push of the fluid's inertia to the Stokes law. The result is `Cd = 24 / Re * (1 + 3 * Re / 16)`, which is the same as `24 / Re + 4.5`. The function accepts `Re` up to 5 (`OSEEN_RE_MAX`). Example: `Re = 4` gives `Cd = 10.5`.

**How it fits:** It is the next step after [`stokes_drag_coefficient`](#stokes_drag_coefficient). For a larger `Re`, use [`schiller_naumann_drag_coefficient`](#schiller_naumann_drag_coefficient).

### `schiller_naumann_drag_coefficient`

**In plain words:** Gives the drag on a sphere for flow from slow up to fast but not yet chaotic. It is a good default for many sand and droplet jobs.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1000.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1000 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Method:** It is the Stokes value with a correction for faster flow.

**Sources:** no source is named yet. Gap: source not yet in the register; no source text was read. Method: docs/methods/drag_basic.md#schiller_naumann_drag_coefficient.

**More detail:** This is a [curve fit](https://en.wikipedia.org/wiki/Curve_fitting) of measured drag on spheres: `Cd = 24 / Re * (1 + 0.15 * Re^0.687)`. For a very small `Re` the correction term vanishes and the value is the [Stokes' law](https://en.wikipedia.org/wiki/Stokes%27_law) value. The function accepts `Re` up to 1000 (`SCHILLER_NAUMANN_RE_MAX`). Example: `Re = 100` gives `Cd` of about 1.0917.

**How it fits:** It is the default pick when `Re` can be up to 1000. For slower flow, [`stokes_drag_coefficient`](#stokes_drag_coefficient) is simpler. For faster flow, use [`clift_gauvin_drag_coefficient`](#clift_gauvin_drag_coefficient) or [`morrison_drag_coefficient`](#morrison_drag_coefficient).

### `clift_gauvin_drag_coefficient`

**In plain words:** Gives the drag on a sphere over a very wide range of flow speed. Use it when the flow can be fast.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 3e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 3e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Method:** It uses a published curve fit of measured data.

**Sources:** no source is named yet. Gap: source not yet in the register; no source text was read. Method: docs/methods/drag_curve.md#clift_gauvin_drag_coefficient.

**More detail:** This is a [curve fit](https://en.wikipedia.org/wiki/Curve_fitting) of the whole standard drag curve of a sphere below the [drag crisis](https://en.wikipedia.org/wiki/Drag_crisis), the point where the drag falls fast. With `s = 24 / Re`, the formula is `Cd = s * (1 + 0.152 * Re^0.677) + 0.417 / (1 + 5070 * Re^-0.94)`. The function accepts `Re` up to 3e5 (`CLIFT_GAUVIN_RE_MAX`).

**How it fits:** Pick it when the flow can be fast. [`haider_levenspiel_drag_coefficient`](#haider_levenspiel_drag_coefficient) and [`morrison_drag_coefficient`](#morrison_drag_coefficient) cover the same curve with other fits. [`drag_coefficient`](#drag_coefficient) lets you choose among them with one setting.

### `haider_levenspiel_drag_coefficient`

**In plain words:** Gives the drag on a sphere with the sphere form of the Haider and Levenspiel fit.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 2.6e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 2.6e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Method:** It uses a published curve fit of measured data.

**Sources:** Haider, A.; Levenspiel, O. (1989), Drag coefficient and terminal velocity of spherical and nonspherical particles. Powder Technology 58(1), 63-70. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/drag_curve.md#haider_levenspiel_drag_coefficient.

**More detail:** This is the sphere form of a [curve fit](https://en.wikipedia.org/wiki/Curve_fitting) of the standard drag curve. With `s = 24 / Re`, the formula is `Cd = s * (1 + 0.1806 * Re^0.6459) + 0.4251 * Re / (Re + 6880.95)`. The function accepts `Re` up to 2.6e5 (`HAIDER_LEVENSPIEL_RE_MAX`). The code writes the last term in a form that does not overflow in single precision for a small `Re`.

**How it fits:** For a grain that is not round, use [`haider_levenspiel_shape_drag_coefficient`](#haider_levenspiel_shape_drag_coefficient), which has the same authors and takes the sphericity. For other fits of the sphere curve, see [`clift_gauvin_drag_coefficient`](#clift_gauvin_drag_coefficient) and [`morrison_drag_coefficient`](#morrison_drag_coefficient).

### `morrison_drag_coefficient`

**In plain words:** Gives the drag on a sphere for the widest range of the sphere fits of this library.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1e6.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1e6 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Method:** It uses a published curve fit of measured data.

**Sources:** Morrison, F. A. (2013), An Introduction to Fluid Mechanics. Cambridge University Press. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/drag_curve.md#morrison_drag_coefficient.

**More detail:** This is a [curve fit](https://en.wikipedia.org/wiki/Curve_fitting) with four terms, and it covers the widest range of the sphere fits of this library: `Re` up to 1e6 (`MORRISON_RE_MAX`). With `s = 24 / Re` and `x = Re / 263000`, the formula is `Cd = s + 2.6 * (Re / 5) / (1 + (Re / 5)^1.52) + 0.411 * x^0.06 / (1 + x^8) + Re^0.8 / 461000`. The four terms together follow the standard drag curve, also around the [drag crisis](https://en.wikipedia.org/wiki/Drag_crisis).

**How it fits:** Use it when `Re` is above the range of [`clift_gauvin_drag_coefficient`](#clift_gauvin_drag_coefficient) (3e5). [`drag_coefficient`](#drag_coefficient) can call it with `DragLaw::Morrison`.

### `cheng_drag_coefficient`

**In plain words:** Gives the drag on a sphere with a short formula by Cheng. Use it when you want a simple explicit formula.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 2e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 2e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Method:** It adds two simple terms that follow the Reynolds number.

**Sources:** Cheng, N. S. (2009), Comparison of formulas for drag coefficient and settling velocity of spherical particles. Powder Technology 189(3), 395-398. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/drag_simple.md#cheng_drag_coefficient.

**More detail:** This is a short explicit formula, so you can write it in one line of code: `Cd = 24 / Re * (1 + 0.27 * Re)^0.43 + 0.47 * (1 - exp(-0.04 * Re^0.38))`. The code uses `exp_m1` for the last term, which keeps the digits when `Re` is small. The function accepts `Re` up to 2e5 (`CHENG_RE_MAX`).

**How it fits:** It is one of the short formulas, with [`khan_richardson_drag_coefficient`](#khan_richardson_drag_coefficient), [`swamee_ojha_drag_coefficient`](#swamee_ojha_drag_coefficient) and [`rouse_drag_coefficient`](#rouse_drag_coefficient). Compare it with [`schiller_naumann_drag_coefficient`](#schiller_naumann_drag_coefficient) in the range where both hold.

### `khan_richardson_drag_coefficient`

**In plain words:** Gives the drag on a sphere with a short formula by Khan and Richardson.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Method:** It uses a published explicit curve fit.

**Sources:** Khan, A. R.; Richardson, J. F. (1987), The resistance to motion of a solid sphere in a fluid. Chemical Engineering Communications 62(1-6), 135-150. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/drag_simple.md#khan_richardson_drag_coefficient.

**More detail:** This is an explicit [curve fit](https://en.wikipedia.org/wiki/Curve_fitting) for a sphere: `Cd = (2.49 * Re^-0.328 + 0.34 * Re^0.067)^3.18`. It has no separate Stokes term. The function accepts `Re` up to 1e5 (`KHAN_RICHARDSON_RE_MAX`).

**How it fits:** It is one of the short formulas, with [`cheng_drag_coefficient`](#cheng_drag_coefficient), [`swamee_ojha_drag_coefficient`](#swamee_ojha_drag_coefficient) and [`rouse_drag_coefficient`](#rouse_drag_coefficient).

### `swamee_ojha_drag_coefficient`

**In plain words:** Gives the drag on a sphere with a short formula by Swamee and Ojha.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1.5e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1.5e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Method:** It uses a published explicit curve fit.

**Sources:** Swamee, P. K.; Ojha, C. S. P. (1991), Drag Coefficient and Fall Velocity of nonspherical particles. Journal of Hydraulic Engineering 117(5), 660-667. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/drag_simple.md#swamee_ojha_drag_coefficient.

**More detail:** This is an explicit [curve fit](https://en.wikipedia.org/wiki/Curve_fitting) for a sphere. The published form is `Cd = 0.5 * [16 * ((24/Re)^1.6 + (130/Re)^0.72)^2.5 + ((40000/Re)^2 + 1)^-0.25]^0.25`. The code computes the same value in a rearranged form, so that a tiny `Re` does not overflow in single precision. The function accepts `Re` up to 1.5e5 (`SWAMEE_OJHA_RE_MAX`).

**How it fits:** It is one of the short formulas, with [`cheng_drag_coefficient`](#cheng_drag_coefficient), [`khan_richardson_drag_coefficient`](#khan_richardson_drag_coefficient) and [`rouse_drag_coefficient`](#rouse_drag_coefficient).

### `rouse_drag_coefficient`

**In plain words:** Gives the drag on a sphere with the simple formula that Rouse proposed.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 2e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 2e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Method:** It uses a published explicit curve fit.

**Sources:** Rouse, H. (1938), Fluid Mechanics for Hydraulic Engineers. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/drag_simple.md#rouse_drag_coefficient.

**More detail:** This is a very short explicit formula: `Cd = 24 / Re + 3 / sqrt(Re) + 0.34`. The first term is the [Stokes' law](https://en.wikipedia.org/wiki/Stokes%27_law) term. The function accepts `Re` up to 2e5 (`ROUSE_RE_MAX`). A batch version exists for slices of values.

**How it fits:** Use [`rouse_drag_coefficient_batch`](#rouse_drag_coefficient_batch) for many values at once. For a more exact fit, see [`clift_gauvin_drag_coefficient`](#clift_gauvin_drag_coefficient) or [`morrison_drag_coefficient`](#morrison_drag_coefficient).

## Drag of a non-spherical particle

Real grains are not round. These functions use the sphericity, which tells how close the shape is to a sphere, to give the drag coefficient.

### `haider_levenspiel_shape_drag_coefficient`

**In plain words:** Gives the drag on a grain that is not round, when you know its sphericity.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 2.6e5.
- `sphericity`: how close the particle is to a sphere (no unit). 1 is a sphere. It must be at least 0.026 and at most 1.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` or `sphericity` is not finite, or is 0 or less, or `sphericity` is above 1 (`InvalidInput`).
- `re` is above 2.6e5 (`OutOfRange`).
- `sphericity` is below 0.026 (`OutOfRange`).
- The result is too large for the number type (`NoValue`).

**Method:** It uses a published curve fit that has the sphericity as a parameter.

**Sources:** Haider, A.; Levenspiel, O. (1989), Drag coefficient and terminal velocity of spherical and nonspherical particles. Powder Technology 58(1), 63-70. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/drag_shape.md#haider_levenspiel_shape_drag_coefficient.

**More detail:** The [sphericity](https://en.wikipedia.org/wiki/Sphericity) is the surface of the sphere of the same volume divided by the surface of the grain. It is 1 for a sphere and smaller for any other shape. Here `Re` uses the diameter of that equal-volume sphere. The formula is `Cd = 24 / Re * (1 + A * Re^B) + C * Re / (Re + D)`, where `A`, `B`, `C` and `D` are fixed functions of the sphericity. The function accepts `Re` up to 2.6e5 and a sphericity from 0.026 to 1.

**How it fits:** For a sphere (sphericity 1), compare [`haider_levenspiel_drag_coefficient`](#haider_levenspiel_drag_coefficient). For a grain with about equal size in all directions, [`ganser_drag_coefficient`](#ganser_drag_coefficient) is another choice. Use the result in [`terminal_velocity`](#terminal_velocity) through [`drag_coefficient`](#drag_coefficient).

### `ganser_drag_coefficient`

**In plain words:** Gives the drag on a grain of about equal size in all directions (such as a cube or a rounded stone), when you know its sphericity.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1e5.
- `sphericity`: how close the particle is to a sphere (no unit). 1 is a sphere. It must be at least 0.1 and at most 1.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` or `sphericity` is not finite, or is 0 or less, or `sphericity` is above 1 (`InvalidInput`).
- `re` is above 1e5 (`OutOfRange`).
- `sphericity` is below 0.1 (`OutOfRange`).
- The result is too large for the number type (`NoValue`).

**Method:** It uses a published curve fit for isometric particles.

**Sources:** Ganser, G. H. (1993), A rational approach to drag prediction of spherical and nonspherical particles. Powder Technology 77(2), 143-152. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/drag_shape.md#ganser_drag_coefficient.

**More detail:** The [sphericity](https://en.wikipedia.org/wiki/Sphericity) is the surface of the sphere of the same volume divided by the surface of the grain, and `Re` uses the diameter of that sphere. Ganser's fit is for isometric grains (about equal size in all directions). It scales `Re` and `Cd` with two shape factors, one for the slow-flow range and one for the fast-flow range. For a sphere (sphericity 1) both factors are 1. The function accepts `Re` up to 1e5 and a sphericity from 0.1 to 1.

**How it fits:** For another shape fit, see [`haider_levenspiel_shape_drag_coefficient`](#haider_levenspiel_shape_drag_coefficient). To use it inside [`settling_velocity`](#settling_velocity), choose `DragLaw::Ganser`.

### `hadamard_rybczynski_factor`

**In plain words:** Tells how much a drop or bubble with a fluid inside drags less than a solid sphere of the same size.

**Inputs:**
- `viscosity_ratio`: inner viscosity divided by outer viscosity (no unit). It must be finite and 0 or more.

**Result:** The factor (no unit), from 2/3 for a bubble to 1 for a solid sphere.

**It fails when:**
- `viscosity_ratio` is not finite or is below 0 (`InvalidInput`).
- The result is not finite (`NoValue`).

**Method:** It computes `(2/3 + k) / (1 + k)` for the viscosity ratio `k`.

**Sources:** written out in docs/methods/drag_shape.md#hadamard_rybczynski_factor (derived in this repository).

**More detail:** The Hadamard-Rybczynski factor multiplies the Stokes drag of a sphere. A large ratio gives 1: the drop acts like a solid sphere.

**How it fits:** Give the result to the Hadamard-Rybczynski drag coefficient. For a solid sphere, use [`stokes_drag_coefficient`](#stokes_drag_coefficient).

### `hadamard_rybczynski_drag_coefficient`

**In plain words:** Gives the drag coefficient of a drop or bubble in slow flow.

**Inputs:**
- `re`: Reynolds number (no unit). It must be more than 0 and at most 1.
- `viscosity_ratio`: inner viscosity divided by outer viscosity (no unit). It must be finite and 0 or more.

**Result:** The drag coefficient (no unit): the factor of `Hadamard_Rybczynski_Factor` times `24 / re`.

**It fails when:**
- An input is not finite or outside its range (`InvalidInput`).
- `re` is above 1 (`OutOfRange`).
- The result is not finite (`NoValue`).

**Example:** With `re` 0.1 and `viscosity_ratio` 0.5, the result is `186.666666666667`.

**How it fits:** It uses [`hadamard_rybczynski_factor`](#hadamard_rybczynski_factor) and [`stokes_drag_coefficient`](#stokes_drag_coefficient).

### `hadamard_rybczynski_terminal_velocity`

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

**Example:** With `diameter` 1e-4, `rho_particle` 1000.01, `rho_fluid` 1000, `mu` 1e-3, `mu_particle` 1e-6 and `g` 9.81, the result is `8.17091862205947e-8`.

**How it fits:** For a solid sphere, use [`stokes_terminal_velocity`](#stokes_terminal_velocity).

## Terminal velocity

The terminal velocity is the steady speed of a particle that falls through a fluid, when the pull of gravity and the drag are equal.

### `terminal_reynolds_number`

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

**Method:** It solves the balance of gravity and drag by bracketing and bisection.

**Sources:** written out in docs/methods/terminal.md#terminal_reynolds_number (derived in this repository).

**More detail:** A particle that falls at its [terminal velocity](https://en.wikipedia.org/wiki/Terminal_velocity) has a balance of forces: gravity (less buoyancy) equals drag. In dimensionless form, the balance is `Cd(Re) * Re^2 = 4 * Ar / 3`, with the [Archimedes number](https://en.wikipedia.org/wiki/Archimedes_number) `Ar`. The function finds the `Re` that solves this. It first brackets the root and then halves the bracket (the [bisection method](https://en.wikipedia.org/wiki/Bisection_method)), with at most 200 steps. A zero `Ar` gives `Re = 0` without a call of `drag`. The drag law must have `Cd >= 24 / Re` and an increasing `Cd * Re^2`, as the laws of this crate have.

**How it fits:** Compute `ar` with [`archimedes_number`](#archimedes_number). Give a drag function and its range limit, for example [`schiller_naumann_drag_coefficient`](#schiller_naumann_drag_coefficient) with 1000. Then [`terminal_velocity`](#terminal_velocity) turns the result into a speed.

### `terminal_velocity`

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

**Method:** It finds the Reynolds number from the force balance, then turns it into a speed.

**Sources:** written out in docs/methods/terminal.md#terminal_velocity (derived in this repository).

**More detail:** The [terminal velocity](https://en.wikipedia.org/wiki/Terminal_velocity) is the steady speed at which gravity (less buoyancy) and drag are equal. The function gets `Ar` from the physical inputs, solves for `Re` with [`terminal_reynolds_number`](#terminal_reynolds_number), and returns `Re * mu / (rho_fluid * diameter)`. The result is a magnitude: the particle moves down when it is heavier than the fluid and up when it is lighter, and equal densities give 0. Example: with the Stokes law, a `Re` of 0.25 gives 1/128 m/s.

**How it fits:** For slow flow, [`stokes_terminal_velocity`](#stokes_terminal_velocity) is a one-step formula. To pick a built-in law with a setting, use [`settling_velocity`](#settling_velocity). For the speed before the steady state, see [`stokes_transient_velocity`](#stokes_transient_velocity).

### `stokes_terminal_velocity`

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

**Method:** It uses the Stokes formula: gravity times diameter squared times the density difference, divided by 18 times the viscosity.

**Sources:** written out in docs/methods/terminal.md#stokes_terminal_velocity (derived in this repository).

**More detail:** This is the closed formula of the [Stokes' law](https://en.wikipedia.org/wiki/Stokes%27_law) for the [terminal velocity](https://en.wikipedia.org/wiki/Terminal_velocity): `v = g * diameter^2 * |rho_particle - rho_fluid| / (18 * mu)`. It holds for slow flow only. If the particle Reynolds number of the answer is above 1, the function gives `OutOfRange`. Example: the result 1/128 m/s has `Re = 0.25`. Example: a 0.1 mm sand grain in water falls at about 0.009 m/s.

**How it fits:** If `Re` can be above 1, use [`terminal_velocity`](#terminal_velocity) or [`settling_velocity`](#settling_velocity). [`stokes_relaxation_time`](#stokes_relaxation_time) tells how fast the particle reaches this speed.

## Settling over time

A particle that starts to fall does not reach its steady speed at once. These functions follow the speed and the distance with time, for slow flow.

### `stokes_relaxation_time`

**In plain words:** Tells you how long a particle needs to adjust to a new fluid speed. A short time means that it follows the fluid fast.

**Inputs:**
- `diameter`: particle diameter, in m. It must be more than 0.
- `rho_particle`: particle density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The relaxation time `tau`, in s.

**It fails when:**
- An input is not finite, or is 0 or less (`InvalidInput`).

**Method:** It uses the Stokes formula: density times diameter squared, divided by 18 times the viscosity.

**Sources:** written out in docs/methods/transient.md#stokes_relaxation_time (definition in this repository).

**More detail:** The relaxation time `tau` is the time scale of the change of speed of a sphere under the [Stokes' law](https://en.wikipedia.org/wiki/Stokes%27_law): `tau = rho_particle * diameter^2 / (18 * mu)`. After the time `tau`, the speed has moved 63 % of the way to its new value (see [exponential decay](https://en.wikipedia.org/wiki/Exponential_decay)). The model has no added-mass force and no history force. Example: a 0.1 mm sand grain (2650 kg/m^3) in water has `tau` of about 1.5 ms.

**How it fits:** Give `tau` to [`stokes_transient_velocity`](#stokes_transient_velocity) or [`stokes_transient_distance`](#stokes_transient_distance). For the final speed, use [`stokes_terminal_velocity`](#stokes_terminal_velocity).

### `stokes_transient_velocity`

**In plain words:** Tells you how fast a particle moves some time after it starts to fall or to slow down.

**Inputs:**
- `time`: time since the start, in s. It must be 0 or more.
- `tau`: the relaxation time, in s. It must be more than 0.
- `v0`: the speed at the start, in m/s. It must be finite.
- `v_terminal`: the steady speed, in m/s. It must be finite.

**Result:** The speed at `time`, in m/s.

**It fails when:**
- An input is not finite, `time` is negative, or `tau` is 0 or less (`InvalidInput`).

**Method:** The speed moves from `v0` to `v_terminal` with an exponential decay.

**Sources:** written out in docs/methods/transient.md#stokes_transient_velocity (derived in this repository).

**More detail:** The model is `dv/dt = (v_terminal - v) / tau`, with `v(0) = v0`. Its solution is [exponential decay](https://en.wikipedia.org/wiki/Exponential_decay) toward the steady speed: `v = v0 * exp(-time / tau) + v_terminal * (1 - exp(-time / tau))`. Velocities are signed, so use the same positive direction for `v0` and `v_terminal`. At `time = 0` the result is `v0`. `tau` must be more than 0, even at `time = 0`.

**How it fits:** Get `tau` from [`stokes_relaxation_time`](#stokes_relaxation_time) and `v_terminal` from [`stokes_terminal_velocity`](#stokes_terminal_velocity). For the distance covered, use [`stokes_transient_distance`](#stokes_transient_distance).

### `stokes_transient_distance`

**In plain words:** Tells you how far a particle has moved some time after it starts to fall or to slow down.

**Inputs:**
- `time`: time since the start, in s. It must be 0 or more.
- `tau`: the relaxation time, in s. It must be more than 0.
- `v0`: the speed at the start, in m/s. It must be finite.
- `v_terminal`: the steady speed, in m/s. It must be finite.

**Result:** The distance moved, in m.

**It fails when:**
- An input is not finite, `time` is negative, or `tau` is 0 or less (`InvalidInput`).

**Method:** It adds up the speed over time in closed form.

**Sources:** written out in docs/methods/transient.md#stokes_transient_distance (derived in this repository).

**More detail:** This is the sum (integral) of the speed of [`stokes_transient_velocity`](#stokes_transient_velocity) over time, in closed form: `x = v_terminal * time + (v0 - v_terminal) * tau * (1 - exp(-time / tau))`. It measures the signed displacement from the start, not the path length, so it can be negative. At `time = 0` the result is 0. The model has no added-mass force and no history force.

**How it fits:** Get `tau` from [`stokes_relaxation_time`](#stokes_relaxation_time) and `v_terminal` from [`stokes_terminal_velocity`](#stokes_terminal_velocity). For the speed at the same time, use [`stokes_transient_velocity`](#stokes_transient_velocity).

## Hindered settling and bed expansion

Many particles together settle slower than one particle alone. These functions give the slowdown and the way a bed of particles grows when fluid flows up through it.

### `richardson_zaki_exponent`

**In plain words:** Gives the exponent that tells how strongly a crowd of particles slows the settling. It also counts the effect of the tube wall.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite and 0 or more.
- `wall_ratio`: particle diameter divided by tube diameter (no unit). It must be 0 or more and less than 1.

**Result:** The exponent `n` (no unit).

**It fails when:**
- `re` or `wall_ratio` is not finite or is out of its limits (`InvalidInput`).

**Method:** It uses the published Richardson and Zaki fit.

**Sources:** Richardson, J. F.; Zaki, W. N. (1954), The sedimentation of a suspension of uniform spheres under conditions of viscous flow. Chemical Engineering Science 3(2), 65-73. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/hindered.md#richardson_zaki_exponent.

**More detail:** In a crowd, each particle settles slower than a single one: `v = v_terminal * voidage^n` (see [`hindered_settling_velocity`](#hindered_settling_velocity)). This function gives the exponent `n` from the <abbr title="Richardson and Zaki: two researchers who fitted the slowdown of settling particles to measured data.">Richardson and Zaki</abbr> fit. `re` is the Reynolds number of one particle at its terminal velocity, and `wall_ratio` is the particle diameter over the tube diameter. The fit has five pieces: for `re` below 0.2, `n = 4.65 + 19.5 * wall_ratio`; below 1, `(4.35 + 17.5 * wall_ratio) * re^-0.03`; below 200, `(4.45 + 18 * wall_ratio) * re^-0.1`; below 500, `4.45 * re^-0.1`; and at 500 or more, 2.39. For `re` of 200 or more the wall ratio has no effect.

**How it fits:** Use the result as `n` in [`hindered_settling_velocity`](#hindered_settling_velocity) or [`expanded_bed_voidage`](#expanded_bed_voidage). [`garside_al_dibouni_exponent`](#garside_al_dibouni_exponent) and [`rowe_exponent`](#rowe_exponent) are other fits, without a wall term.

### `garside_al_dibouni_exponent`

**In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Garside and Al-Dibouni.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite and 0 or more.

**Result:** The exponent `n` (no unit).

**It fails when:**
- `re` is not finite or is negative (`InvalidInput`).

**Method:** It uses the published Garside and Al-Dibouni fit.

**Sources:** Garside, J.; Al-Dibouni, M. R. (1977), Velocity-Voidage Relationships for Fluidization and Sedimentation in Solid-Liquid Systems. Industrial & Engineering Chemistry Process Design and Development 16(2), 206-214. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/hindered.md#garside_al_dibouni_exponent.

**More detail:** This is the <abbr title="Hindered settling: the slower fall of a particle when many other particles are close to it.">hindered settling</abbr> exponent `n` for `v = v_terminal * voidage^n`. With `a = 0.1 * re^0.9`, the formula is `n = (5.1 + 2.7 * a) / (1 + a)`. At `re = 0` it gives 5.1, and for a large `re` it falls toward 2.7. `re` is the Reynolds number of one particle at its terminal velocity.

**How it fits:** Use the result in [`hindered_settling_velocity`](#hindered_settling_velocity) or [`expanded_bed_voidage`](#expanded_bed_voidage). Compare with [`richardson_zaki_exponent`](#richardson_zaki_exponent) and [`rowe_exponent`](#rowe_exponent).

### `rowe_exponent`

**In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Rowe.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite and 0 or more.

**Result:** The exponent `n` (no unit).

**It fails when:**
- `re` is not finite or is negative (`InvalidInput`).

**Method:** It uses the published Rowe fit.

**Sources:** Rowe, P. N. (1987), A convenient empirical equation for estimation of the Richardson-Zaki exponent. Chemical Engineering Science 42(11), 2795-2796. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/hindered.md#rowe_exponent.

**More detail:** This is the <abbr title="Hindered settling: the slower fall of a particle when many other particles are close to it.">hindered settling</abbr> exponent `n` for `v = v_terminal * voidage^n`. With `b = re^0.75`, the formula is `n = (4.7 + 0.41 * b) / (1 + 0.175 * b)`. At `re = 0` it gives 4.7, and for a large `re` it moves toward 0.41 / 0.175, about 2.34. `re` is the Reynolds number of one particle at its terminal velocity.

**How it fits:** Use the result in [`hindered_settling_velocity`](#hindered_settling_velocity) or [`expanded_bed_voidage`](#expanded_bed_voidage). Compare with [`richardson_zaki_exponent`](#richardson_zaki_exponent) and [`garside_al_dibouni_exponent`](#garside_al_dibouni_exponent).

### `hindered_settling_velocity`

**In plain words:** Tells you how fast a particle settles in a crowd, when you know how fast it settles alone.

**Inputs:**
- `v_terminal`: the speed of one particle alone, in m/s. It must be finite.
- `voidage`: the part of the volume that is fluid (no unit). It must be more than 0 and at most 1.
- `n`: the exponent from one of the exponent functions (no unit). It must be 0 or more.

**Result:** The hindered speed, in m/s.

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).

**Method:** It multiplies the single-particle speed by the voidage to the power `n`.

**Sources:** Richardson, J. F.; Zaki, W. N. (1954), The sedimentation of a suspension of uniform spheres under conditions of viscous flow. Chemical Engineering Science 3(2), 65-73. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/hindered.md#hindered_settling_velocity.

**More detail:** A crowd of particles settles slower than one particle, because the fluid that is pushed aside must flow up between them. The rule is `v = v_terminal * voidage^n`, where the [voidage](https://en.wikipedia.org/wiki/Porosity) is the fluid part of the volume. At a voidage of 1 the result is `v_terminal`. The function keeps the sign of `v_terminal`. Example: `v_terminal = -2`, `voidage = 0.5` and `n = 2` give -0.5.

**How it fits:** Find `v_terminal` with [`stokes_terminal_velocity`](#stokes_terminal_velocity) or [`terminal_velocity`](#terminal_velocity), and `n` with [`richardson_zaki_exponent`](#richardson_zaki_exponent), [`garside_al_dibouni_exponent`](#garside_al_dibouni_exponent) or [`rowe_exponent`](#rowe_exponent). [`expanded_bed_voidage`](#expanded_bed_voidage) reverses this rule.

### `expanded_bed_voidage`

**In plain words:** Tells you how open a bed of particles becomes when fluid flows up through it at a given speed.

**Inputs:**
- `velocity`: the upward fluid speed, in m/s. It must be finite and 0 or more.
- `v_terminal`: the speed of one particle alone, in m/s. It must be more than 0.
- `n`: the exponent (no unit). It must be more than 0.

**Result:** The voidage (no unit).

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).
- `velocity` is above `v_terminal` (`NoValue`).

**Method:** It reverses the hindered settling formula: the voidage is the speed ratio to the power 1 over `n`.

**Sources:** written out in docs/methods/hindered.md#expanded_bed_voidage (derived in this repository).

**More detail:** When fluid flows up through a bed of particles, the bed expands until the upward speed equals the <abbr title="Hindered settling: the slower fall of a particle when many other particles are close to it.">hindered settling</abbr> speed. This function reverses `v = v_terminal * voidage^n`: `voidage = (velocity / v_terminal)^(1 / n)`. If `velocity` is above `v_terminal`, the particles leave with the fluid, and the function gives `NoValue`. Example: `velocity = 0.5`, `v_terminal = 2` and `n = 2` give a voidage of 0.5.

**How it fits:** Find `n` with one of the exponent functions, for example [`richardson_zaki_exponent`](#richardson_zaki_exponent). It is the reverse of [`hindered_settling_velocity`](#hindered_settling_velocity).

## Packed bed pressure drop

A packed bed is a tube that is full of grains. These functions tell how much pressure the fluid loses when it flows through.

### `ergun_pressure_gradient`

**In plain words:** Tells you how much pressure you lose for each metre of a packed bed. Use it to size a pump or a column.

**Inputs:**
- `diameter`: grain diameter, in m. It must be more than 0.
- `voidage`: the part of the bed volume that is empty (no unit). It must be more than 0 and less than 1.
- `velocity`: speed of the fluid if the bed were empty, in m/s. It must be 0 or more.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The pressure drop for each metre of bed, in Pa/m.

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).

**Method:** It adds a viscous term and an inertial term (the Ergun equation).

**Sources:** Ergun, S. (1952), Fluid flow through packed columns. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/packed_bed.md#ergun_pressure_gradient.

**More detail:** The [Ergun equation](https://en.wikipedia.org/wiki/Ergun_equation) gives the pressure lost for each metre of a [packed bed](https://en.wikipedia.org/wiki/Packed_bed). With `m = 1 - voidage`, the formula is `(m / voidage^3) * (velocity / diameter) * (150 * mu * m / diameter + 1.75 * rho_fluid * velocity)`. The first term is the viscous loss, which grows with the speed. The second is the inertial loss, which grows with the square of the speed. The equation has no range limit in this crate. For a grain that is not round, use the sphericity times the diameter of the sphere of the same volume as `diameter`.

**How it fits:** The inverse is [`ergun_superficial_velocity`](#ergun_superficial_velocity). For other correlations, see [`kta_pressure_gradient`](#kta_pressure_gradient) and [`kozeny_carman_pressure_gradient`](#kozeny_carman_pressure_gradient). The Reynolds number of the bed is in [`packed_bed_reynolds_number`](#packed_bed_reynolds_number).

### `kta_pressure_gradient`

**In plain words:** Tells you the pressure loss for each metre of a packed bed, with the KTA rule. Use it for beds with a voidage in a narrow band.

**Inputs:**
- `diameter`: grain diameter, in m. It must be more than 0.
- `voidage`: the part of the bed volume that is empty (no unit). It must be more than 0 and less than 1.
- `velocity`: speed of the fluid if the bed were empty, in m/s. It must be 0 or more.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The pressure drop for each metre of bed, in Pa/m.

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).
- `voidage` is below 0.36 or above 0.42 (`OutOfRange`).
- The bed Reynolds number is outside 1 to 1e5 (`OutOfRange`, named `velocity`).

**Method:** It uses the KTA correlation.

**Sources:** no source is named yet. Gap: source not yet in the register; no source text was read. Method: docs/methods/packed_bed.md#kta_pressure_gradient.

**More detail:** This is the pressure loss per metre of a [packed bed](https://en.wikipedia.org/wiki/Packed_bed) from the KTA correlation. First it computes the bed Reynolds number `Re'`. With `psi = 160 / Re' + 3 * Re'^-0.1`, the result is `psi * (m / voidage^3) * (rho_fluid * velocity) * (velocity / diameter)`, with `m = 1 - voidage`. The function accepts a [voidage](https://en.wikipedia.org/wiki/Porosity) from 0.36 to 0.42 and an `Re'` from 1 to 1e5, and gives `OutOfRange` outside them.

**How it fits:** Compare with [`ergun_pressure_gradient`](#ergun_pressure_gradient), which has no range limit, and [`kozeny_carman_pressure_gradient`](#kozeny_carman_pressure_gradient) for slow flow. It uses [`packed_bed_reynolds_number`](#packed_bed_reynolds_number) to check the range.

### `kozeny_carman_pressure_gradient`

**In plain words:** Tells you the pressure loss for each metre of a packed bed when the flow is slow.

**Inputs:**
- `diameter`: grain diameter, in m. It must be more than 0.
- `voidage`: the part of the bed volume that is empty (no unit). It must be more than 0 and less than 1.
- `velocity`: speed of the fluid if the bed were empty, in m/s. It must be 0 or more.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The pressure drop for each metre of bed, in Pa/m.

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).
- The bed Reynolds number is above 10 (`OutOfRange`, named `velocity`).

**Method:** It uses the Kozeny-Carman equation, which holds for slow flow.

**Sources:** no source is named yet. Gap: source not yet in the register; no source text was read. Method: docs/methods/packed_bed.md#kozeny_carman_pressure_gradient.

**More detail:** The [Kozeny-Carman equation](https://en.wikipedia.org/wiki/Kozeny%E2%80%93Carman_equation) gives the pressure loss per metre of a [packed bed](https://en.wikipedia.org/wiki/Packed_bed) in slow, smooth flow: `(m / voidage^3) * (velocity / diameter) * (180 * mu * m / diameter)`, with `m = 1 - voidage`. It has only the viscous term. The function accepts a bed Reynolds number up to 10 (`KOZENY_CARMAN_RE_MAX`) and gives `OutOfRange` above it. Example: for `Re' = 8` the doc test gives a gradient of 180.

**How it fits:** For faster flow, use [`ergun_pressure_gradient`](#ergun_pressure_gradient), which adds the inertial term. The range is checked with [`packed_bed_reynolds_number`](#packed_bed_reynolds_number).

### `ergun_superficial_velocity`

**In plain words:** Tells you how fast the fluid can flow through a packed bed for a pressure loss that you allow.

**Inputs:**
- `diameter`: grain diameter, in m. It must be more than 0.
- `voidage`: the part of the bed volume that is empty (no unit). It must be more than 0 and less than 1.
- `gradient`: the allowed pressure drop for each metre, in Pa/m. It must be 0 or more.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The speed of the fluid if the bed were empty, in m/s.

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).

**Method:** It solves the Ergun equation for the speed.

**Sources:** written out in docs/methods/packed_bed.md#ergun_superficial_velocity (derived in this repository).

**More detail:** This function reverses [`ergun_pressure_gradient`](#ergun_pressure_gradient): you give the pressure drop per metre that you allow, and it gives the [superficial velocity](https://en.wikipedia.org/wiki/Superficial_velocity). The [Ergun equation](https://en.wikipedia.org/wiki/Ergun_equation) is a quadratic equation in the speed (`a * v^2 + b * v = gradient`), and the function takes its positive root. The code takes `b` out of the root, so a small gradient does not lose digits. A gradient of 0 gives a speed of 0.

**How it fits:** It is the inverse of [`ergun_pressure_gradient`](#ergun_pressure_gradient). Use the result in [`packed_bed_reynolds_number`](#packed_bed_reynolds_number) to see the flow regime.

## Minimum fluidization

When fluid flows up through a bed of grains fast enough, the bed starts to float like a liquid. The minimum fluidization Reynolds number marks that point.

### `ergun_minimum_fluidization_reynolds`

**In plain words:** Tells you at which flow the bed starts to float, when you know the grain shape and the bed voidage.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.
- `voidage`: the empty part of the bed at that point (no unit). It must be more than 0 and less than 1.
- `sphericity`: how close the grain is to a sphere (no unit). It must be more than 0 and at most 1.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).

**Method:** It solves the Ergun balance between the weight of the bed and the pressure drop.

**Sources:** Ergun, S. (1952), Fluid flow through packed columns. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/fluidization.md#ergun_minimum_fluidization_reynolds.

**More detail:** At minimum [fluidization](https://en.wikipedia.org/wiki/Fluidization) the pressure drop of the bed equals the weight of the grains, per unit of area. With the [Ergun equation](https://en.wikipedia.org/wiki/Ergun_equation), this gives `Ar = 150 * (1 - e) / (p^2 * e^3) * Re + 1.75 / (p * e^3) * Re^2`, where `e` is the [voidage](https://en.wikipedia.org/wiki/Porosity) at that point and `p` is the [sphericity](https://en.wikipedia.org/wiki/Sphericity). The function solves this quadratic equation for `Re`. The result is `Re_mf = rho_fluid * U_mf * diameter / mu`, so the speed is `U_mf = Re_mf * mu / (rho_fluid * diameter)`. Example: `Ar = 614`, `voidage = 0.5` and `sphericity = 1` give `Re = 1`.

**How it fits:** Compute `ar` with [`archimedes_number`](#archimedes_number). If you do not know the voidage, use a fit that needs only `Ar`: [`wen_yu_minimum_fluidization_reynolds`](#wen_yu_minimum_fluidization_reynolds), [`chitester_minimum_fluidization_reynolds`](#chitester_minimum_fluidization_reynolds) or [`grace_minimum_fluidization_reynolds`](#grace_minimum_fluidization_reynolds).

### `wen_yu_minimum_fluidization_reynolds`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Wen and Yu. You only need the Archimedes number.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- `ar` is not finite or is negative (`InvalidInput`).

**Method:** It uses a published curve fit.

**Sources:** Wen, C. Y.; Yu, Y. H. (1966), A generalized method for predicting the minimum fluidization velocity. AIChE Journal 12(3), 610-612. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/fluidization.md#wen_yu_minimum_fluidization_reynolds.

**More detail:** This is a [curve fit](https://en.wikipedia.org/wiki/Curve_fitting) of the fit of Wen and Yu for the [fluidization](https://en.wikipedia.org/wiki/Fluidization) point of a bed, with the form `Re_mf = sqrt(c1^2 + c2 * Ar) - c1`, `c1 = 33.7` and `c2 = 0.0408`. The code writes the same value as `c2 * Ar / (sqrt(c1^2 + c2 * Ar) + c1)`, which does not lose digits when `Ar` is small. The result is `Re_mf = rho_fluid * U_mf * diameter / mu`, so the speed is `U_mf = Re_mf * mu / (rho_fluid * diameter)`.

**How it fits:** Compute `ar` with [`archimedes_number`](#archimedes_number). Other fits with the same input are [`chitester_minimum_fluidization_reynolds`](#chitester_minimum_fluidization_reynolds) and [`grace_minimum_fluidization_reynolds`](#grace_minimum_fluidization_reynolds). If you know the voidage and the sphericity, use [`ergun_minimum_fluidization_reynolds`](#ergun_minimum_fluidization_reynolds).

### `chitester_minimum_fluidization_reynolds`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Chitester and others. You only need the Archimedes number.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- `ar` is not finite or is negative (`InvalidInput`).

**Method:** It uses a published curve fit.

**Sources:** Chitester, D. C.; Kornosky, R. M.; Fan, L. S.; Danko, J. P. (1984), Characteristics of fluidization at high pressure. Chemical Engineering Science 39(2), 253-261. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/fluidization.md#chitester_minimum_fluidization_reynolds.

**More detail:** This is a [curve fit](https://en.wikipedia.org/wiki/Curve_fitting) of the fit of Chitester and others for the [fluidization](https://en.wikipedia.org/wiki/Fluidization) point of a bed, with the form `Re_mf = sqrt(c1^2 + c2 * Ar) - c1`, `c1 = 28.7` and `c2 = 0.0494`. The code writes the same value as `c2 * Ar / (sqrt(c1^2 + c2 * Ar) + c1)`, which does not lose digits when `Ar` is small. The result is `Re_mf = rho_fluid * U_mf * diameter / mu`, so the speed is `U_mf = Re_mf * mu / (rho_fluid * diameter)`.

**How it fits:** Compute `ar` with [`archimedes_number`](#archimedes_number). Other fits with the same input are [`wen_yu_minimum_fluidization_reynolds`](#wen_yu_minimum_fluidization_reynolds) and [`grace_minimum_fluidization_reynolds`](#grace_minimum_fluidization_reynolds). If you know the voidage and the sphericity, use [`ergun_minimum_fluidization_reynolds`](#ergun_minimum_fluidization_reynolds).

### `grace_minimum_fluidization_reynolds`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Grace. You only need the Archimedes number.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- `ar` is not finite or is negative (`InvalidInput`).

**Method:** It uses a published curve fit.

**Sources:** Grace, J. R. (1982), Handbook of Multiphase Systems. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/fluidization.md#grace_minimum_fluidization_reynolds.

**More detail:** This is a [curve fit](https://en.wikipedia.org/wiki/Curve_fitting) of the fit of Grace for the [fluidization](https://en.wikipedia.org/wiki/Fluidization) point of a bed, with the form `Re_mf = sqrt(c1^2 + c2 * Ar) - c1`, `c1 = 27.2` and `c2 = 0.0408`. The code writes the same value as `c2 * Ar / (sqrt(c1^2 + c2 * Ar) + c1)`, which does not lose digits when `Ar` is small. The result is `Re_mf = rho_fluid * U_mf * diameter / mu`, so the speed is `U_mf = Re_mf * mu / (rho_fluid * diameter)`.

**How it fits:** Compute `ar` with [`archimedes_number`](#archimedes_number). Other fits with the same input are [`wen_yu_minimum_fluidization_reynolds`](#wen_yu_minimum_fluidization_reynolds) and [`chitester_minimum_fluidization_reynolds`](#chitester_minimum_fluidization_reynolds). If you know the voidage and the sphericity, use [`ergun_minimum_fluidization_reynolds`](#ergun_minimum_fluidization_reynolds).

## Choose the drag law

These two functions let you pick the drag law with one value of the type `DragLaw`.

### `drag_coefficient`

**In plain words:** Gives the drag coefficient with the law that you choose. Use it when the law is a setting of your program.

**Inputs:**
- `law`: the drag law (`DragLaw`). Some laws carry a sphericity or other shape values.
- `re`: the particle Reynolds number (no unit). It must be more than 0 and in the range of the law.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- An input is not valid for the law (`InvalidInput`).
- An input is outside the range of the law (`OutOfRange`).

**Method:** It calls the function of the law that you choose.

**Sources:** written out in docs/methods/law.md#drag_coefficient (definition in this repository).

**More detail:** The type `DragLaw` has one value for each drag correlation of the library. Some values carry shape numbers, such as the [sphericity](https://en.wikipedia.org/wiki/Sphericity). The function calls the correlation that you choose, with the same arithmetic and the same errors, so you can keep the law as a setting of your program. Example: `DragLaw::Stokes` with `re = 0.5` gives 48. `DragLaw::re_max` gives the upper limit of a law. The type also holds laws that this page does not describe.

**How it fits:** Each law is one of the functions in the sections [Drag of a sphere](#drag-of-a-sphere) and [Drag of a non-spherical particle](#drag-of-a-non-spherical-particle). To get a speed, use [`settling_velocity`](#settling_velocity).

### `settling_velocity`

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
- An input is not valid (`InvalidInput`), for example a `diameter`, `rho_particle`, `rho_fluid`, `mu` or `g` that is not more than 0, or not finite, or a sphericity outside `(0, 1]` for a shape law.
- The answer is outside the range of the law (`OutOfRange`), for example when the terminal Reynolds number is above the limit of the law.

**Method:** It runs the terminal velocity solver with the drag function of the law.

**Sources:** written out in docs/methods/law.md#settling_velocity (definition in this repository).

**More detail:** This function finds the [terminal velocity](https://en.wikipedia.org/wiki/Terminal_velocity) of a particle with the drag law that you choose. It takes the `Ar` from the physical inputs and the upper limit `Re` from `DragLaw::re_max`. Then it runs [`terminal_reynolds_number`](#terminal_reynolds_number) with the drag function of the law and returns `Re * mu / (rho_fluid * diameter)`. The result is a magnitude. If the answer is above the range of the law, the function gives `OutOfRange`. Example: the Stokes law with a `Re` of 0.25 gives 1/128 m/s.

**How it fits:** It is [`terminal_velocity`](#terminal_velocity) with the drag law as a setting. For slow flow, [`stokes_terminal_velocity`](#stokes_terminal_velocity) is a closed formula. [`drag_coefficient`](#drag_coefficient) uses the same `DragLaw` values.

## Rust batch functions

### `stokes_drag_coefficient_batch`

- **In plain words:** Calculates Stokes drag for many Reynolds numbers in one call.
- **Call:** `stokes_drag_coefficient_batch(re, out)`.
- **Inputs:** Dimensionless Reynolds numbers in `(0, 1]` and an equally long output slice.
- **Result:** `Ok(())`; each lane holds its scalar result.
- **Errors:** `BatchError::LengthMismatch` writes nothing. Each lane can hold the scalar law's errors.
- **Example:** `let mut out = [Ok(0.0)]; stokes_drag_coefficient_batch(&[0.5_f64], &mut out)?;`.
- **Method:** Calls the scalar law in chunks of at most 64; bits and errors stay the same.

- **More detail:** This function does the same job as [`stokes_drag_coefficient`](#stokes_drag_coefficient), for a whole slice of `Re` values in one call. It works in chunks of at most 64 values, and it writes one `Result` into each output place. Each result has the same bits and the same errors as the single call. A bad value gives an error in its own place, and the other places are not affected. If the two slices differ in length, nothing is written and the function gives `BatchError::LengthMismatch`.
- **How it fits:** For one value, use [`stokes_drag_coefficient`](#stokes_drag_coefficient). [`batch_kernel`](#batch_kernel) tells which code runs.

### `oseen_drag_coefficient_batch`

- **In plain words:** Calculates Oseen drag for many Reynolds numbers in one call.
- **Call:** `oseen_drag_coefficient_batch(re, out)`.
- **Inputs:** Dimensionless Reynolds numbers in `(0, 5]` and an equally long output slice.
- **Result:** `Ok(())`; each lane holds its scalar result.
- **Errors:** `BatchError::LengthMismatch` writes nothing. Each lane can hold the scalar law's errors.
- **Example:** `let mut out = [Ok(0.0)]; oseen_drag_coefficient_batch(&[0.5_f64], &mut out)?;`.
- **Method:** Calls the scalar law in chunks of at most 64; bits and errors stay the same.

- **More detail:** This function does the same job as [`oseen_drag_coefficient`](#oseen_drag_coefficient), for a whole slice of `Re` values in one call. It works in chunks of at most 64 values, and each output place holds the same `Result` as the single call. Example: `Re = 4` gives 10.5. If the two slices differ in length, nothing is written and the function gives `BatchError::LengthMismatch`.
- **How it fits:** For one value, use [`oseen_drag_coefficient`](#oseen_drag_coefficient). [`batch_kernel`](#batch_kernel) tells which code runs.

### `rouse_drag_coefficient_batch`

- **In plain words:** Calculates Rouse drag for many Reynolds numbers in one call.
- **Call:** `rouse_drag_coefficient_batch(re, out)`.
- **Inputs:** Dimensionless Reynolds numbers in `(0, 200000]` and an equally long output slice.
- **Result:** `Ok(())`; each lane holds its scalar result.
- **Errors:** `BatchError::LengthMismatch` writes nothing. Each lane can hold the scalar law's errors.
- **Example:** `let mut out = [Ok(0.0)]; rouse_drag_coefficient_batch(&[0.5_f64], &mut out)?;`.
- **Method:** Calls the scalar law in chunks of at most 64; bits and errors stay the same.

- **More detail:** This function does the same job as [`rouse_drag_coefficient`](#rouse_drag_coefficient), for a whole slice of `Re` values in one call. It works in chunks of at most 64 values, and each output place holds the same `Result` as the single call. If the two slices differ in length, nothing is written and the function gives `BatchError::LengthMismatch`.
- **How it fits:** For one value, use [`rouse_drag_coefficient`](#rouse_drag_coefficient). [`batch_kernel`](#batch_kernel) tells which code runs.

### `batch_kernel`

- **In plain words:** Tells you which implementation the batch functions use.
- **Call:** `batch_kernel()`.
- **Inputs:** None.
- **Result:** `"scalar"` when the `simd` feature is off or no supported SIMD kernel is active; `"avx2"` with active SIMD on x86-64, or `"neon"` with active SIMD on AArch64.
- **Errors:** None.
- **Example:** `assert!(["scalar", "avx2", "neon"].contains(&batch_kernel()));`.
- **Method:** Returns `"scalar"` unless the optional `simd` feature selects an active kernel: `"avx2"` on x86-64 or `"neon"` on AArch64.

- **More detail:** The batch functions run on a kernel, that is the code that does the work. The default kernel is `"scalar"`. With the optional `simd` feature on a supported processor, the name can be `"avx2"` or `"neon"`. Every kernel gives the same bits and the same errors as the single-value functions, so the name changes only the speed.
- **How it fits:** It reports on [`stokes_drag_coefficient_batch`](#stokes_drag_coefficient_batch), [`oseen_drag_coefficient_batch`](#oseen_drag_coefficient_batch) and [`rouse_drag_coefficient_batch`](#rouse_drag_coefficient_batch).

## Optional uncertainty in Rust

Use the plain calls above for a value. The [guide on numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md) explains the method. To supply measurement uncertainty, use a
`Measured::new(value, std_dev)` argument for each real input, in the same order.
`Measured::exact(value)` supplies zero standard deviation. The result contains
`value`, `std_dev`, and an optional `warning`; its display includes any warning.
The `Measured` type is shared by the ricemath libraries (`ricemath_core::measured`), so a measured value from another ricemath library goes in with no conversion.
The nominal value has exactly the same bits as the plain call.

```rust
use ricemath_fluid_particles::{drag_basic::{stokes_drag_coefficient, stokes_drag_coefficient_u}, uncertain::Measured};
let plain = stokes_drag_coefficient(0.5_f64)?;
let measured = stokes_drag_coefficient_u(Measured::new(0.5_f64, 0.01)?)?;
assert_eq!(plain.to_bits(), measured.value.to_bits());
# Ok::<(), ricemath_fluid_particles::uncertain::UncertainError>(())
```

Each `_propagate` form takes arrays of nominal values and standard deviations plus
an optional correlation matrix, and returns the full gradient in plain-input order.
The matrix must be finite, symmetric, have unit diagonal and be positive semidefinite.
Standard deviations must be finite and nonnegative, in the same unit as their input.

| Plain call | Measured call (full-gradient form) | Limits and special cases |
| --- | --- | --- |
| `stokes_drag_coefficient` | `stokes_drag_coefficient_u` (`stokes_drag_coefficient_propagate`) | 0 < Re ≤ 1; near_limit for Re when its interval leaves this range; no corners or jumps. |
| `oseen_drag_coefficient` | `oseen_drag_coefficient_u` (`oseen_drag_coefficient_propagate`) | 0 < Re ≤ 5; near_limit for Re when its interval leaves this range; no corners or jumps. |
| `schiller_naumann_drag_coefficient` | `schiller_naumann_drag_coefficient_u` (`schiller_naumann_drag_coefficient_propagate`) | 0 < Re ≤ 1000; near_limit for Re when its interval leaves this range; no corners or jumps. |
| `clift_gauvin_drag_coefficient` | `clift_gauvin_drag_coefficient_u` (`clift_gauvin_drag_coefficient_propagate`) | 0 < Re ≤ 300000; near_limit for Re when its interval leaves this range; no corners or jumps. |
| `haider_levenspiel_drag_coefficient` | `haider_levenspiel_drag_coefficient_u` (`haider_levenspiel_drag_coefficient_propagate`) | 0 < Re ≤ 260000; near_limit for Re when its interval leaves this range; no corners or jumps. |
| `morrison_drag_coefficient` | `morrison_drag_coefficient_u` (`morrison_drag_coefficient_propagate`) | 0 < Re ≤ 1000000; near_limit for Re when its interval leaves this range; no corners or jumps. |
| `almedeij_drag_coefficient` | `almedeij_drag_coefficient_u` (`almedeij_drag_coefficient_propagate`) | 0 < Re ≤ 1000000; near_limit for Re when its interval leaves this range; no corners or jumps. |
| `ceylan_drag_coefficient` | `ceylan_drag_coefficient_u` (`ceylan_drag_coefficient_propagate`) | 0.1 ≤ Re ≤ 1000000; near_limit for Re when its interval leaves this range; no corners or jumps. |
| `cheng_drag_coefficient` | `cheng_drag_coefficient_u` (`cheng_drag_coefficient_propagate`) | 0 < Re ≤ 200000; near_limit for Re when its interval leaves this range; no corners or jumps. |
| `khan_richardson_drag_coefficient` | `khan_richardson_drag_coefficient_u` (`khan_richardson_drag_coefficient_propagate`) | 0 < Re ≤ 100000; near_limit for Re when its interval leaves this range; no corners or jumps. |
| `swamee_ojha_drag_coefficient` | `swamee_ojha_drag_coefficient_u` (`swamee_ojha_drag_coefficient_propagate`) | 0 < Re ≤ 150000; near_limit for Re when its interval leaves this range; no corners or jumps. |
| `rouse_drag_coefficient` | `rouse_drag_coefficient_u` (`rouse_drag_coefficient_propagate`) | 0 < Re ≤ 200000; near_limit for Re when its interval leaves this range; no corners or jumps. |
| `engelund_hansen_drag_coefficient` | `engelund_hansen_drag_coefficient_u` (`engelund_hansen_drag_coefficient_propagate`) | 0 < Re ≤ 200000; near_limit for Re when its interval leaves this range; no corners or jumps. |
| `graf_drag_coefficient` | `graf_drag_coefficient_u` (`graf_drag_coefficient_propagate`) | 0 < Re ≤ 200000; near_limit for Re when its interval leaves this range; no corners or jumps. |
| `mikhailov_freire_drag_coefficient` | `mikhailov_freire_drag_coefficient_u` (`mikhailov_freire_drag_coefficient_propagate`) | 0 < Re ≤ 118300; near_limit for Re when its interval leaves this range; no corners or jumps. |
| `eotvos_number` | `eotvos_number_u` (`eotvos_number_propagate`) | Each input is positive; near_limit names the first input whose interval reaches zero. An uncertain density difference within two standard deviations of zero is unavailable. |
| `power_law_terminal_velocity_kmy` | `power_law_terminal_velocity_kmy_u` (`power_law_terminal_velocity_kmy_propagate`) | 0.1 ≤ flow_index ≤ 1; rho_particle ≥ rho_fluid; near_limit for flow_index; no corners or jumps. |
| `gravity_yield_number` | `gravity_yield_number_u` (`gravity_yield_number_propagate`) | densities differ; a density difference of 0 or within 2 standard deviations of 0 has no single slope, so the output is unavailable. |
| `particle_reynolds_number` | `particle_reynolds_number_u` (`particle_reynolds_number_propagate`) | |velocity| has no single slope at 0: unavailable at velocity 0 or within 2 standard deviations of 0; near_limit for diameter, rho_fluid, mu at 0. |
| `packed_bed_reynolds_number` | `packed_bed_reynolds_number_u` (`packed_bed_reynolds_number_propagate`) | 0 < voidage < 1; |velocity| has no single slope at 0 (unavailable within 2 standard deviations); near_limit for voidage. |
| `archimedes_number` | `archimedes_number_u` (`archimedes_number_propagate`) | a density difference of 0 or within 2 standard deviations of 0 is unavailable; near_limit for positive inputs. |
| `dimensionless_diameter` | `dimensionless_diameter_u` (`dimensionless_diameter_propagate`) | a density difference of 0 or within 2 standard deviations of 0 is unavailable; near_limit for positive inputs. |
| `dimensionless_velocity` | `dimensionless_velocity_u` (`dimensionless_velocity_propagate`) | |velocity| at 0 and a density difference of 0 (or within 2 standard deviations) are unavailable; near_limit for positive inputs. |
| `stokes_number` | `stokes_number_u` (`stokes_number_propagate`) | |velocity| has no single slope at 0: unavailable within 2 standard deviations of 0; near_limit for positive inputs. |
| `ferguson_church_dimensionless_velocity` | `ferguson_church_dimensionless_velocity_u` (`ferguson_church_dimensionless_velocity_propagate`) | d_star ≥ 0; the slope at d_star = 0 is 0; near_limit for d_star at 0, c1 and c2. |
| `ergun_pressure_gradient` | `ergun_pressure_gradient_u` (`ergun_pressure_gradient_propagate`) | 0 < voidage < 1, velocity ≥ 0; near_limit for voidage and velocity at the edge; no corners or jumps. |
| `kta_pressure_gradient` | `kta_pressure_gradient_u` (`kta_pressure_gradient_propagate`) | 0.36 ≤ voidage ≤ 0.42 and 1 ≤ Re' ≤ 1e5; near_limit for voidage, and for velocity when Re' interval leaves its range; no corners or jumps. |
| `kozeny_carman_pressure_gradient` | `kozeny_carman_pressure_gradient_u` (`kozeny_carman_pressure_gradient_propagate`) | Re' ≤ 10; near_limit for velocity when the Re' interval passes 10; no corners or jumps. |
| `ergun_superficial_velocity` | `ergun_superficial_velocity_u` (`ergun_superficial_velocity_propagate`) | 0 < voidage < 1, gradient ≥ 0; the root has a finite slope at gradient 0; near_limit at the edges; no corners or jumps. |
| `random_bed_voidage_jeschar` | `random_bed_voidage_jeschar_u` (`random_bed_voidage_jeschar_propagate`) | 0 < diameter_ratio ≤ 0.5; near_limit for diameter_ratio; no corners or jumps. |
| `random_bed_voidage_dixon` | `random_bed_voidage_dixon_u` (`random_bed_voidage_dixon_propagate`) | 0 < diameter_ratio ≤ 0.5; near_limit for diameter_ratio; no corners or jumps. |
| `stokes_terminal_velocity` | `stokes_terminal_velocity_u` (`stokes_terminal_velocity_propagate`) | Re ≤ 1; near_limit for diameter when the Re interval passes 1; a density difference of 0 (or within 2 standard deviations) is unavailable, as an error for this single output. |
| `hadamard_rybczynski_factor` | `hadamard_rybczynski_factor_u` (`hadamard_rybczynski_factor_propagate`) | viscosity_ratio ≥ 0; near_limit when its interval reaches 0; no corners or jumps. |
| `hadamard_rybczynski_drag_coefficient` | `hadamard_rybczynski_drag_coefficient_u` (`hadamard_rybczynski_drag_coefficient_propagate`) | 0 < Re ≤ 1, viscosity_ratio ≥ 0; near_limit names the input whose interval leaves its range; no corners or jumps. |
| `hadamard_rybczynski_terminal_velocity` | `hadamard_rybczynski_terminal_velocity_u` (`hadamard_rybczynski_terminal_velocity_propagate`) | all inputs positive (mu_particle ≥ 0), Re ≤ 1; a density difference of 0 or within 2 standard deviations of 0 is unavailable. |
| `haider_levenspiel_shape_drag_coefficient` | `haider_levenspiel_shape_drag_coefficient_u` (`haider_levenspiel_shape_drag_coefficient_propagate`) | 0 < Re ≤ 260000, 0.026 ≤ sphericity ≤ 1; near_limit names the input; no corners or jumps. |
| `ganser_drag_coefficient` | `ganser_drag_coefficient_u` (`ganser_drag_coefficient_propagate`) | 0 < Re ≤ 100000, 0.1 ≤ sphericity ≤ 1; at sphericity 1 the slope is infinite: unavailable for an uncertain sphericity, and in `_propagate`; just below 1 near_limit. |
| `holzer_sommerfeld_drag_coefficient` | `holzer_sommerfeld_drag_coefficient_u` (`holzer_sommerfeld_drag_coefficient_propagate`) | 0 < Re ≤ 300000, 0 < sphericity ≤ 1, 0 < crosswise_sphericity ≤ 1; sphericity 1 as for Ganser. |
| `tran_cong_drag_coefficient` | `tran_cong_drag_coefficient_u` (`tran_cong_drag_coefficient_propagate`) | 0 < Re ≤ 1500, diameter_ratio > 0, 0 < circularity ≤ 1; near_limit names the input; no corners or jumps. |
| `stokes_relaxation_time` | `stokes_relaxation_time_u` (`stokes_relaxation_time_propagate`) | all inputs positive; near_limit when an interval reaches 0; no corners or jumps. |
| `stokes_transient_velocity` | `stokes_transient_velocity_u` (`stokes_transient_velocity_propagate`) | time ≥ 0, tau > 0; near_limit for time or tau at 0; no corners or jumps. |
| `stokes_transient_distance` | `stokes_transient_distance_u` (`stokes_transient_distance_propagate`) | time ≥ 0, tau > 0; the change of series at time/tau = 0.5 is one smooth formula, no seam. |
| `morton_number` | `morton_number_u` (`morton_number_propagate`) | The plain limits apply; near_limit names the input whose interval of two standard deviations leaves its range; no corners or jumps. |
| `mendelson_bubble_velocity` | `mendelson_bubble_velocity_u` (`mendelson_bubble_velocity_propagate`) | The plain limits apply; near_limit names the input whose interval of two standard deviations leaves its range; no corners or jumps. |
| `davies_taylor_bubble_velocity` | `davies_taylor_bubble_velocity_u` (`davies_taylor_bubble_velocity_propagate`) | The plain limits apply; near_limit names the input whose interval of two standard deviations leaves its range; no corners or jumps. |
| `bubble_drag_coefficient_tomiyama_clean` | `bubble_drag_coefficient_tomiyama_clean_u` (`bubble_drag_coefficient_tomiyama_clean_propagate`) | The plain limits apply; near_limit names the input whose interval of two standard deviations leaves its range; a corner gives the result with a near_limit warning and the larger +/-; no jumps. |
| `bubble_drag_coefficient_tomiyama_contaminated` | `bubble_drag_coefficient_tomiyama_contaminated_u` (`bubble_drag_coefficient_tomiyama_contaminated_propagate`) | The plain limits apply; near_limit names the input whose interval of two standard deviations leaves its range; a corner gives the result with a near_limit warning and the larger +/-; no jumps. |
| `distorted_drag_coefficient_ishii_zuber` | `distorted_drag_coefficient_ishii_zuber_u` (`distorted_drag_coefficient_ishii_zuber_propagate`) | The plain limits apply; near_limit names the input whose interval of two standard deviations leaves its range; no corners or jumps. |
| `grace_terminal_velocity` | `grace_terminal_velocity_u` (`grace_terminal_velocity_propagate`) | The plain limits apply; near_limit names the input whose interval of two standard deviations leaves its range; a jump makes the output unavailable, with the reason; with one output the call is an error. |
| `wen_yu_voidage_inertial` | `wen_yu_voidage_inertial_u` (`wen_yu_voidage_inertial_propagate`) | The plain limits apply; near_limit names the input whose interval of two standard deviations leaves its range; no corners or jumps. |
| `wen_yu_voidage_viscous` | `wen_yu_voidage_viscous_u` (`wen_yu_voidage_viscous_propagate`) | The plain limits apply; near_limit names the input whose interval of two standard deviations leaves its range; no corners or jumps. |
| `fluidized_bed_pressure_drop` | `fluidized_bed_pressure_drop_u` (`fluidized_bed_pressure_drop_propagate`) | The plain limits apply; near_limit names the input whose interval of two standard deviations leaves its range; no corners or jumps. |
| `bed_height_at_voidage` | `bed_height_at_voidage_u` (`bed_height_at_voidage_propagate`) | The plain limits apply; near_limit names the input whose interval of two standard deviations leaves its range; no corners or jumps. |
| `ergun_minimum_fluidization_reynolds` | `ergun_minimum_fluidization_reynolds_u` (`ergun_minimum_fluidization_reynolds_propagate`) | The plain limits apply; near_limit names the input whose interval of two standard deviations leaves its range; no corners or jumps. |
| `wen_yu_minimum_fluidization_reynolds` | `wen_yu_minimum_fluidization_reynolds_u` (`wen_yu_minimum_fluidization_reynolds_propagate`) | The plain limits apply; near_limit names the input whose interval of two standard deviations leaves its range; no corners or jumps. |
| `chitester_minimum_fluidization_reynolds` | `chitester_minimum_fluidization_reynolds_u` (`chitester_minimum_fluidization_reynolds_propagate`) | The plain limits apply; near_limit names the input whose interval of two standard deviations leaves its range; no corners or jumps. |
| `grace_minimum_fluidization_reynolds` | `grace_minimum_fluidization_reynolds_u` (`grace_minimum_fluidization_reynolds_propagate`) | The plain limits apply; near_limit names the input whose interval of two standard deviations leaves its range; no corners or jumps. |
| `richardson_minimum_fluidization_reynolds` | `richardson_minimum_fluidization_reynolds_u` (`richardson_minimum_fluidization_reynolds_propagate`) | The plain limits apply; near_limit names the input whose interval of two standard deviations leaves its range; no corners or jumps. |
| `saxena_vogel_minimum_fluidization_reynolds` | `saxena_vogel_minimum_fluidization_reynolds_u` (`saxena_vogel_minimum_fluidization_reynolds_propagate`) | The plain limits apply; near_limit names the input whose interval of two standard deviations leaves its range; no corners or jumps. |
| `babu_minimum_fluidization_reynolds` | `babu_minimum_fluidization_reynolds_u` (`babu_minimum_fluidization_reynolds_propagate`) | The plain limits apply; near_limit names the input whose interval of two standard deviations leaves its range; no corners or jumps. |
| `thonglimp_minimum_fluidization_reynolds` | `thonglimp_minimum_fluidization_reynolds_u` (`thonglimp_minimum_fluidization_reynolds_propagate`) | The plain limits apply; near_limit names the input whose interval of two standard deviations leaves its range; no corners or jumps. |
| `richardson_zaki_exponent` | `richardson_zaki_exponent_u` (`richardson_zaki_exponent_propagate`) | The plain limits apply; near_limit names the input whose interval of two standard deviations leaves its range; a corner gives the result with a near_limit warning and the larger +/-; a jump makes the output unavailable, with the reason. |
| `garside_al_dibouni_exponent` | `garside_al_dibouni_exponent_u` (`garside_al_dibouni_exponent_propagate`) | The plain limits apply; near_limit names the input whose interval of two standard deviations leaves its range; no corners or jumps. |
| `rowe_exponent` | `rowe_exponent_u` (`rowe_exponent_propagate`) | The plain limits apply; near_limit names the input whose interval of two standard deviations leaves its range; no corners or jumps. |
| `hindered_settling_velocity` | `hindered_settling_velocity_u` (`hindered_settling_velocity_propagate`) | The plain limits apply; near_limit names the input whose interval of two standard deviations leaves its range; no corners or jumps. |
| `expanded_bed_voidage` | `expanded_bed_voidage_u` (`expanded_bed_voidage_propagate`) | The plain limits apply; near_limit names the input whose interval of two standard deviations leaves its range; no corners or jumps. |
| `francis_wall_factor` | `francis_wall_factor_u` (`francis_wall_factor_propagate`) | The plain limits apply; near_limit names the input whose interval of two standard deviations leaves its range; no corners or jumps. |
| `haberman_sayre_wall_factor` | `haberman_sayre_wall_factor_u` (`haberman_sayre_wall_factor_propagate`) | The plain limits apply; near_limit names the input whose interval of two standard deviations leaves its range; no corners or jumps. |
| `munroe_wall_factor` | `munroe_wall_factor_u` (`munroe_wall_factor_propagate`) | The plain limits apply; near_limit names the input whose interval of two standard deviations leaves its range; no corners or jumps. |
| `di_felice_wall_factor` | `di_felice_wall_factor_u` (`di_felice_wall_factor_propagate`) | The plain limits apply; near_limit names the input whose interval of two standard deviations leaves its range; no corners or jumps. |
| `power_law_particle_reynolds_number` | `power_law_particle_reynolds_number_u` (`power_law_particle_reynolds_number_propagate`) | The plain limits apply; near_limit names the input whose interval of two standard deviations leaves its range; no corners or jumps. |
| `power_law_drag_coefficient_amu` | `power_law_drag_coefficient_amu_u` (`power_law_drag_coefficient_amu_propagate`) | The plain limits apply; near_limit names the input whose interval of two standard deviations leaves its range; no corners or jumps. |
| `power_law_drag_coefficient_kmy` | `power_law_drag_coefficient_kmy_u` (`power_law_drag_coefficient_kmy_propagate`) | The plain limits apply; near_limit names the input whose interval of two standard deviations leaves its range; no corners or jumps. |
| `power_law_terminal_velocity_amu` | `power_law_terminal_velocity_amu_u` (`power_law_terminal_velocity_amu_propagate`) | The plain limits apply; near_limit names the input whose interval of two standard deviations leaves its range; no corners or jumps. |

The functions `drag_coefficient` and `settling_velocity` of the `law` module have no uncertain form
(they take a drag-law choice; the law functions above carry the limits).

These functions take plain numbers only: `batch_kernel`, `stokes_drag_coefficient_batch`, `oseen_drag_coefficient_batch`, `rouse_drag_coefficient_batch`, `drag_coefficient`, `settling_velocity`, `basset_history_force`, `particle_trajectory_step`, `terminal_reynolds_number`, `terminal_velocity`. They take an array, a callback, a choice of law or a slice, so they have no uncertain form.

The C library has `basset_history_force` and `particle_trajectory_step` (see `docs/c-api.md`; each has a `_f32` form).
These two functions take a caller array, and `particle_trajectory_step` also takes a drag callback.
Go and Ada have both functions: `BassetHistoryForce` and `ParticleTrajectoryStep` in Go, and `Basset_History_Force` and `Particle_Trajectory_Step` in Ada (package `Particle_Motion`). Each is written in native code from the Rust function and replays `tests/data/x34.tsv`.
WebAssembly (JavaScript) and Excel do not offer them. The WebAssembly module takes a fixed count of plain numbers and gives back one number. `basset_history_force` takes an array of any length. `particle_trajectory_step` gives four numbers and takes a drag callback. Excel goes over the WebAssembly module, so it has the same limit; a callback also cannot be an Excel function.
The other languages do not offer them yet: C# , Java, Python, Perl, MATLAB, R, Fortran and COBOL stay open
under the task FPART-PARTICLE-MOTION-C-BINDINGS, and the language pages do not list them.

A nominal input outside its range still returns the plain error. Nonfinite uncertainty
or gradients are unavailable. All exact inputs give zero uncertainty in `_u`.
At equal densities the Eötvös density derivatives have no single value: `_propagate`
is unavailable even for exact inputs; `_u` ignores derivatives of exact inputs.
These functions have no jumps; a single unavailable output returns an error.
Derivative and covariance arithmetic use f64 and round uncertainty and gradients once
for f32. The nominal value retains the plain function's existing precision policy.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
