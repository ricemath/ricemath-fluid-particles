# Methods of `transient`

The approach of a sphere to its terminal velocity in the linear (Stokes) drag range. The equation of motion is dv/dt = (v_terminal - v) / tau with the relaxation time tau.

## stokes_relaxation_time
**What it calculates.** The relaxation time of a sphere in Stokes drag.
**Equation.**
```text
tau = rho_particle d^2 / (18 mu)
```
**Steps in the code.**
1. Check `diameter`, `rho_particle`, `mu` > 0 (`InvalidInput`).
2. Return rho_particle * d * (d / mu) / 18 through `value`.
**Valid range and errors.** As in the steps.
**Definition.** The relaxation time is defined as tau = rho_particle d^2 / (18 mu) (kg/m^3, m, Pa s give s). It is the time constant of the linear equation above when the drag is Stokes drag and the added mass is ignored.

## stokes_transient_velocity
**What it calculates.** The velocity at time t of a sphere that starts at v0 and settles toward v_terminal.
**Equation.**
```text
v(t) = v0 e^(-t/tau) + v_terminal (1 - e^(-t/tau))
```
**Steps in the code.**
1. Check `time` >= 0, `tau` > 0, `v0` and `v_terminal` finite (`InvalidInput`).
2. x = t / tau; p = -expm1(-x) (which is 1 - e^-x without loss of digits).
3. Return v0 e^-x + v_terminal p through `value`.
**Valid range and errors.** As in the steps.
**Derivation.** Start from the stated equation dv/dt = (v_terminal - v) / tau with v(0) = v0, where tau and v_terminal are constants. Let u = v - v_terminal; then du/dt = -u / tau. Its solution is u = u(0) e^(-t/tau) with u(0) = v0 - v_terminal. So v = v_terminal + (v0 - v_terminal) e^(-t/tau) = v0 e^(-t/tau) + v_terminal (1 - e^(-t/tau)).
**Source.** Derived in this repository; see the derivation.

## stokes_transient_distance
**What it calculates.** The distance covered by that sphere up to time t.
**Equation.**
```text
s(t) = tau v0 (1 - e^(-t/tau)) + v_terminal (t - tau (1 - e^(-t/tau)))
```
**Steps in the code.**
1. Check the inputs as for the velocity; x = t / tau; p = -expm1(-x).
2. If x < 1/2: q = x - p is summed from its series x^2/2 - x^3/6 + ... (terms k = 3 to 41, stop when a term is below epsilon times the sum); return tau (v0 p + v_terminal q).
3. Else return tau v0 p + v_terminal (t - tau p). Both branches go through `value`.
**Valid range and errors.** As in the steps.
**Derivation.** Start from v(t) = v0 e^(-t/tau) + v_terminal (1 - e^(-t/tau)) (derived in `stokes_transient_velocity`) and s(0) = 0, s = integral of v dt. The integral of e^(-t/tau) from 0 to t is tau (1 - e^(-t/tau)) and the integral of 1 is t. So s = v0 tau (1 - e^(-t/tau)) + v_terminal (t - tau (1 - e^(-t/tau))). In units of tau, t - tau p = tau (x - p) = tau q, and x - (1 - e^-x) = x^2/2 - x^3/6 + ... is the series of the code, which avoids the loss of digits for small x.
**Source.** Derived in this repository; see the derivation.
