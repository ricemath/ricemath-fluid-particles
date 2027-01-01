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
**Derivation.** Start from Newton's law for a sphere of volume V = pi d^3 / 6 with relative velocity w = v - u in a uniform steady fluid velocity u. Step 1, added mass: the kinetic energy of the potential flow round a sphere of radius R moving at speed U is (1/3) pi rho_fluid R^3 U^2 = (1/2) m_a U^2, so m_a = (2/3) pi rho_fluid R^3 = (1/2) rho_fluid V. Step 2: (m_p + m_a) dv/dt = (m_p - m_f) g - (1/2) rho_fluid Cd (pi d^2 / 4) |w| w, with m_p = rho_particle V and m_f = rho_fluid V. Step 3: divide by V: (rho_particle + rho_fluid/2) dv/dt = (rho_particle - rho_fluid) g - (3/4)(rho_fluid Cd / d) |w| w, because (1/2)(pi d^2/4)/(pi d^3/6) = 3/(4 d). With m' = rho_particle + rho_fluid/2 this gives dv/dt = (rho_particle - rho_fluid) g / m' - k w with k = (3/4) Cd |w| / d * rho_fluid / m', the rate function of the code. The fluid acceleration terms vanish because u is steady and uniform. Step 4, order of the step: for s' = F(s) the classical rule has c = (0, 1/2, 1/2, 1), a21 = a32 = 1/2, a43 = 1 (other a = 0) and b = (1, 2, 2, 1)/6. Taylor expansion of the exact solution and of the step agree when the order conditions hold: sum b = 1, sum b c = 1/2 (3/6), sum b c^2 = 1/3 (2/6), sum b a c = 1/6 (1/12 + 1/12), sum b c^3 = 1/4 (1.5/6), sum b c a c = 1/8 (1/24 + 1/12), sum b a c^2 = 1/12 (1/24 + 1/24), sum b a a c = 1/24 (1/6 * 1/2 * 1/2). All eight hold, so the error of one step is O(dt^5) and the global error is O(dt^4).

## basset_history_force_u
The measured history is copied into a caller-owned work slice and passed to the
plain function, preserving its nominal result bits. No memory is allocated.
For interval age `k`, let `w_k = 1/(sqrt(k+1)+sqrt(k))` and
`C = (3/2) d^2 sqrt(pi rho mu) / sqrt(dt)`. History derivatives are
`-2 C w_0` for the newest sample, `-2 C (w_k-w_(k-1))` for an interior
sample and `-C (1/sqrt(n-1)-2 w_(n-2))` for the oldest sample (including
the initial jump). Scalar derivatives are `-F/(2 dt)`, `2 F/d`, `F/(2 rho)`
and `F/(2 mu)`. Independent contributions are combined with `hypot` in f64.
The length must match the work slice; nominal domain errors are preserved.
A two-standard-deviation crossing of a scalar's positive domain warns.

**Derivation.** Conditional on the plain discrete force formula, each interval
contributes `-2 C w_k (v_new-v_old)` and the initial jump contributes
`-C v_first/sqrt(n-1)`. Differentiating this linear sum gives the three sample
weights above. Since `C` is proportional to `d^2 rho^(1/2) mu^(1/2) dt^(-1/2)`,
the four scalar derivatives follow by differentiating these powers. For independent
input errors, the covariance terms vanish, leaving the sum of squared derivative
weights times input variances. This derives the propagation algorithm only; the
physical source gap of the plain Basset formula remains open.
