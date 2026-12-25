# Methods of `particle_motion`

Forces on a moving sphere and one step of its path in two dimensions.

## basset_history_force
**What it calculates.** The Basset history force on a sphere from samples of its velocity relative to the fluid.
**Equation.**
```text
F = -(3/2) d^2 sqrt(pi rho_fluid mu) * ( v(0) / sqrt(t) + integral over [0, t] of (dv/ds) / sqrt(t - s) ds )
```
The samples are equally spaced by `dt`, with the last sample at time t.
**Steps in the code.**
1. Require at least 2 samples (`InvalidInput` named `relative_velocity`), the first and last finite, and `dt`, `diameter`, `rho_fluid`, `mu` > 0.
2. Go from the newest interval back. For the interval at age k = 1, 2, ..., each other sample is checked finite. Add (newer - older) / (sqrt(k) + sqrt(k - 1)); that is the change in v times sqrt(k) - sqrt(k - 1).
3. integral = 2 * sum / sqrt(dt) + first / (sqrt(dt) * sqrt(number of intervals)). The first term is the exact integral of the 1/sqrt(t - s) kernel for a velocity that is linear in each interval; the second is v(0) / sqrt(t).
4. Return -(1.5 d^2 sqrt(pi rho_fluid mu)) * integral through `value`.
**Valid range and errors.** As in the steps; `NoValue` for a result that is not finite.
**Source.** The formula is the commonly quoted form of the Basset force; no work is in the register for it and no source text was read. The step 2 and 3 are the integral of the piecewise linear velocity, written without cancellation.

## particle_trajectory_step
**What it calculates.** One step of size `dt` of the position and velocity of a sphere, in a uniform fluid velocity, with drag, weight, buoyancy and added mass.
**Equation.**
```text
state = [x, y, vx, vy] ;  w = v - u (relative velocity, u = fluid_velocity)
m' = rho_particle + rho_fluid / 2
k = 0.75 Cd(Re) |w| / d * rho_fluid / m' ,  Re = rho_fluid |w| d / mu
dx/dt = vx , dy/dt = vy , dvx/dt = -k wx , dvy/dt = (rho_particle - rho_fluid) g / m' - k wy
```
The y axis points in the direction of gravity (a heavier particle gains vy).
**Steps in the code.**
1. Check each of the four state numbers, `fluid_velocity`, `g` finite; `diameter`, `rho_particle`, `rho_fluid`, `mu`, `dt` > 0 (`InvalidInput`).
2. Define the rate function with the equations above; at |w| = 0 the drag factor k is 0.
3. Take the classical 4-stage Runge-Kutta step: k1 = f(s), k2 = f(s + dt/2 k1), k3 = f(s + dt/2 k2), k4 = f(s + dt k3), s' = s + dt/6 (k1 + 2 k2 + 2 k3 + k4).
4. Check each new number is finite through `value`.
**Valid range and errors.** The drag law `drag_law` is a function of Re; its errors are returned. The result has the error of a 4th-order scheme in `dt`; the code does not choose the step.
**Source.** The equation of motion and the Runge-Kutta step are textbook forms; no source text was read and no work is in the register, so this function is not complete.
