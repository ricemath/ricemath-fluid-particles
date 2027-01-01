# Worked examples

Each example uses a task from daily work. The code runs with the numbers shown, and the printed result is what the code gives.

## How fast does a sand grain sink in water?

A sand grain has a diameter of 0.1 mm (1e-4 m) and a density of 2650 kg/m^3. It sinks in still water with a density of 1000 kg/m^3 and a dynamic viscosity of 0.001 Pa s. The gravity is 9.80665 m/s^2.

```rust
fn example_1(out: &mut Vec<u8>) -> std::io::Result<()> {
    use ricemath_fluid_particles::{DragLaw, settling_velocity};
    let speed = settling_velocity(
        DragLaw::SchillerNaumann,
        1e-4,    // diameter, m
        2650.0,  // particle density, kg/m^3
        1000.0,  // fluid density, kg/m^3
        1e-3,    // dynamic viscosity, Pa s
        9.80665, // gravity, m/s^2
    )
    .unwrap();
    writeln!(out, "Terminal speed = {speed} m/s")
}
```

```python
from pyrmathfluidparticles import DragLaw, settling_velocity

speed = settling_velocity(DragLaw.SCHILLER_NAUMANN, 1.0, 1e-4, 2650.0, 1000.0, 1e-3, 9.80665)
print(f"Terminal speed = {speed} m/s")
```

Printed result:

```text
Terminal speed = 0.007967111493586062 m/s
```

The grain sinks at a steady speed of about 0.8 cm/s. A settling tank must hold the water long enough for grains of this size to fall to the bottom.

## How long does a silt grain take to follow the water?

A silt grain has a diameter of 10 micrometres (1e-5 m) and a density of 2650 kg/m^3. It moves in water with a dynamic viscosity of 0.001 Pa s.

```rust
fn example_2(out: &mut Vec<u8>) -> std::io::Result<()> {
    use ricemath_fluid_particles::stokes_relaxation_time;
    let tau = stokes_relaxation_time(1e-5, 2650.0, 1e-3).unwrap(); // diameter m; kg/m^3; Pa s
    writeln!(out, "Relaxation time = {tau} s")
}
```

```python
from decimal import Decimal

from pyrmathfluidparticles import stokes_relaxation_time

tau = stokes_relaxation_time(1e-5, 2650.0, 1e-3)
print(f"Relaxation time = {format(Decimal(repr(tau)), 'f')} s")
```

Printed result:

```text
Relaxation time = 0.000014722222222222224 s
```

The grain adjusts its speed in about 15 microseconds. It follows the water flow almost at once, so the water speed is a good guide to its speed.

## Which water flow expands a bed to 70 % fluid?

A bed has particles with a terminal speed of 0.02 m/s (2 cm/s) for one isolated particle. The particle Reynolds number is 100, and the vessel wall has no effect (wall ratio 0). The target voidage is 0.7, so the fluid fills 70 % of the bed volume.

```rust
fn example_3(out: &mut Vec<u8>) -> std::io::Result<()> {
    use ricemath_fluid_particles::{
        expanded_bed_voidage, hindered_settling_velocity, richardson_zaki_exponent,
    };
    let n = richardson_zaki_exponent(100.0, 0.0).unwrap(); // Re, dimensionless; wall ratio 0
    let terminal = 0.02; // isolated particle terminal speed, m/s
    let voidage = 0.7; // fluid volume fraction, dimensionless
    let velocity = hindered_settling_velocity(terminal, voidage, n).unwrap();
    let recovered = expanded_bed_voidage(velocity, terminal, n).unwrap();
    writeln!(
        out,
        "n = {n}; velocity = {velocity} m/s; voidage = {recovered}"
    )
}
```

```python
from pyrmathfluidparticles import (
    expanded_bed_voidage,
    hindered_settling_velocity,
    richardson_zaki_exponent,
)

n = richardson_zaki_exponent(100.0, 0.0)
terminal = 0.02
voidage = 0.7
velocity = hindered_settling_velocity(terminal, voidage, n)
recovered = expanded_bed_voidage(velocity, terminal, n)
print(f"n = {n}; velocity = {velocity} m/s; voidage = {recovered}")
```

Printed result:

```text
n = 2.80776018293686; velocity = 0.007346871436511435 m/s; voidage = 0.7
```

The bed holds 70 % fluid at the water speed of about 7.3 mm/s. The operator sets the water flow to this speed, and the check recovers the same voidage.

## What is the drag coefficient of a sphere at Reynolds number 100?

A sphere moves through a fluid at a particle Reynolds number of 100. The Reynolds number is a ratio of inertia to viscous force, so it has no unit.

```rust
fn example_4(out: &mut Vec<u8>) -> std::io::Result<()> {
    use ricemath_fluid_particles::schiller_naumann_drag_coefficient;
    let cd = schiller_naumann_drag_coefficient(100.0).unwrap(); // Re, dimensionless
    writeln!(out, "Cd = {cd}")
}
```

```python
from pyrmathfluidparticles import schiller_naumann_drag_coefficient

cd = schiller_naumann_drag_coefficient(100.0)
print(f"Cd = {cd}")
```

Printed result:

```text
Cd = 1.091731091094873
```

The drag coefficient of the sphere is about 1.09. An engineer uses it to find the drag force on the sphere in this flow.
