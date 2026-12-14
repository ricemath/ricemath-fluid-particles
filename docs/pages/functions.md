# ricemath-fluid-particles

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-particles/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-particles/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-particles/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-particles/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library calculates how small particles move through a fluid. A fluid is a gas or a liquid. For example, you can ask how fast a grain of sand sinks in a river. You can also ask how much pressure you lose when water flows through a tube that is full of gravel. Engineers, scientists and students use it to size filters, settling tanks and fluidized beds. You give it sizes, densities and fluid properties in SI units (metres, kilograms, seconds). It gives you a number back, or an error that says what is wrong with your input. It never guesses outside the range where a published method is valid.

## Words to know

- **Fluid:** A gas or a liquid, such as air or water.
- **Particle:** A small solid piece in a fluid, such as a grain of sand.
- **Drag:** The force of the fluid that pushes against a moving particle.
- **Drag coefficient (`Cd`):** A number that tells how strong the drag is for a given shape and speed.
- **Reynolds number (`Re`):** A number with no unit that tells if a flow is smooth (small number) or turbulent (big number).
- **Archimedes number (`Ar`):** A number with no unit that compares the pull of gravity with the effect of the fluid viscosity.
- **Viscosity (`mu`):** How thick a fluid is. Honey has a high viscosity and air has a low one.
- **Density (`rho`):** The mass of a material in each cubic metre, in kg/m^3.
- **Terminal velocity:** The steady speed that a falling particle reaches when gravity and drag are equal.
- **Relaxation time:** The time that a particle needs to adjust to a change of the fluid speed.
- **Sphericity:** A number from 0 to 1 that tells how close a particle is to a sphere. 1 is a perfect sphere.
- **Voidage:** The part of a volume that is empty, or full of fluid, between the particles.
- **Packed bed:** A tube or a tank that is full of grains, with fluid that flows between them.
- **Superficial velocity:** The speed that the fluid would have if the bed were empty.
- **Pressure gradient:** The pressure that the fluid loses in each metre of bed, in Pa/m.
- **Fluidization:** The state of a bed of grains that floats like a liquid because fluid flows up through it fast enough.
- **Hindered settling:** The slower settling of a particle when many other particles are close to it.
- **Wall ratio:** The particle diameter divided by the tube diameter.
- **Closed formula:** A formula that gives the answer in one step, with no repeated search.

## Dimensionless numbers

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

## Drag of a sphere

The drag coefficient says how hard the fluid pushes against a particle that moves in it. These functions give it for a round sphere. Each one is a different published method with its own range.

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

### `garside_al_dibouni_exponent`

**In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Garside and Al-Dibouni.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite and 0 or more.

**Result:** The exponent `n` (no unit).

**It fails when:**
- `re` is not finite or is negative (`InvalidInput`).

**Method:** It uses the published Garside and Al-Dibouni fit.

### `rowe_exponent`

**In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Rowe.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite and 0 or more.

**Result:** The exponent `n` (no unit).

**It fails when:**
- `re` is not finite or is negative (`InvalidInput`).

**Method:** It uses the published Rowe fit.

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

### `wen_yu_minimum_fluidization_reynolds`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Wen and Yu. You only need the Archimedes number.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- `ar` is not finite or is negative (`InvalidInput`).

**Method:** It uses a published curve fit.

### `chitester_minimum_fluidization_reynolds`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Chitester and others. You only need the Archimedes number.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- `ar` is not finite or is negative (`InvalidInput`).

**Method:** It uses a published curve fit.

### `grace_minimum_fluidization_reynolds`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Grace. You only need the Archimedes number.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- `ar` is not finite or is negative (`InvalidInput`).

**Method:** It uses a published curve fit.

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

### `settling_velocity`

**In plain words:** Tells you how fast a particle falls at a steady speed, with the drag law that you choose.

**Inputs:**
- `law`: the drag law (`DragLaw`). The law `Ceylan` is not allowed here.
- `diameter`: particle diameter, in m. It must be more than 0.
- `rho_particle`: particle density, in kg/m^3. It must be more than 0.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `g`: gravity, in m/s^2. It must be more than 0.

**Result:** The steady speed, in m/s.

**It fails when:**
- An input is not valid (`InvalidInput`).
- The answer is outside the range of the law (`OutOfRange`).

**Method:** It runs the terminal velocity solver with the drag function of the law.

## Rust batch functions

Pass a slice of Reynolds numbers and an equally long slice of `Result<T, Error>`. Each output has the same bits or error as its scalar call. A wrong length returns `BatchError` and leaves all output unchanged.

### `stokes_drag_coefficient_batch`

- **In plain words:** Calculates Stokes drag for many Reynolds numbers in one call.
- **Call:** `stokes_drag_coefficient_batch(re, out)`.
- **Inputs:** A slice of dimensionless Reynolds numbers, each in `(0, 1]`, and an output slice of the same length.
- **Result:** `Ok(())`. Each output lane holds its scalar value or error.
- **Errors:** Unequal lengths return `BatchError::LengthMismatch` and leave the output unchanged. Each lane can hold the errors of `stokes_drag_coefficient`.
- **Example:** `let mut out = [Ok(0.0)]; stokes_drag_coefficient_batch(&[0.5_f64], &mut out)?;`.
- **Method:** Calls the scalar function for each lane in chunks of at most 64. The result bits stay the same.

### `oseen_drag_coefficient_batch`

- **In plain words:** Calculates Oseen drag for many Reynolds numbers in one call.
- **Call:** `oseen_drag_coefficient_batch(re, out)`.
- **Inputs:** A slice of dimensionless Reynolds numbers, each in `(0, 5]`, and an output slice of the same length.
- **Result:** `Ok(())`. Each output lane holds its scalar value or error.
- **Errors:** Unequal lengths return `BatchError::LengthMismatch` and leave the output unchanged. Each lane can hold the errors of `oseen_drag_coefficient`.
- **Example:** `let mut out = [Ok(0.0)]; oseen_drag_coefficient_batch(&[0.5_f64], &mut out)?;`.
- **Method:** Calls the scalar function for each lane in chunks of at most 64. The result bits stay the same.

### `rouse_drag_coefficient_batch`

- **In plain words:** Calculates Rouse drag for many Reynolds numbers in one call.
- **Call:** `rouse_drag_coefficient_batch(re, out)`.
- **Inputs:** A slice of dimensionless Reynolds numbers, each in `(0, 200000]`, and an output slice of the same length.
- **Result:** `Ok(())`. Each output lane holds its scalar value or error.
- **Errors:** Unequal lengths return `BatchError::LengthMismatch` and leave the output unchanged. Each lane can hold the errors of `rouse_drag_coefficient`.
- **Example:** `let mut out = [Ok(0.0)]; rouse_drag_coefficient_batch(&[0.5_f64], &mut out)?;`.
- **Method:** Calls the scalar function for each lane in chunks of at most 64. The result bits stay the same.

### `batch_kernel`

- **In plain words:** Tells you which implementation the batch functions use.
- **Call:** `batch_kernel()`.
- **Inputs:** None.
- **Result:** The string `"scalar"`.
- **Errors:** None.
- **Example:** `assert_eq!(batch_kernel(), "scalar");`.
- **Method:** Returns the name of the scalar implementation.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
