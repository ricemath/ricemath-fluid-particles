# Methods of `terminal`

The terminal (settling) velocity of a sphere. Velocities are magnitudes. Ar is the Archimedes number (see `archimedes_number`).

## terminal_reynolds_number
**What it calculates.** The Reynolds number at which the drag of a sphere balances its weight less buoyancy, for any drag law.
**Equation.**
```text
Cd(Re) Re^2 = 4 Ar / 3 , solved for Re
```
**Steps in the code.**
1. Check `ar` >= 0 and `re_max` > 0 (`InvalidInput`); `ar` = 0 returns 0.
2. t = 4 Ar / 3 (through `value`); h(Re) = Cd(Re) Re^2.
3. Start with hi = min(t / 24, `re_max`). If h(hi) < t, set hi = `re_max`; if still h(hi) < t, return `OutOfRange` named `ar`.
4. Halve lo = hi / 2 while h(lo) >= t (at most 2200 halvings; `NoValue` if lo underflows to 0 or the count is used up); each time hi takes the old lo.
5. Bisect between lo and hi for at most 200 steps (stop when the mid point equals an end). If h(mid) < t then lo = mid, else hi = mid.
6. Return, through `value`, the end of the bracket where |h - t| is smaller.
**Valid range and errors.** As in the steps. The result is a point where h crosses t; if a drag law gave several crossings, the code finds one of them.
**Derivation.** Start from two stated equations: (1) at the terminal velocity v the drag equals the weight less the buoyancy: Cd (1/2) rho_fluid v^2 (pi d^2 / 4) = (pi d^3 / 6) |rho_particle - rho_fluid| g. (2) The Reynolds number Re = rho_fluid v d / mu. Cancel pi d^2 / 8 in (1): Cd rho_fluid v^2 = (4/3) g d |drho|. Multiply by d^2 rho_fluid / mu^2: Cd (rho_fluid v d / mu)^2 = (4/3) g d^3 rho_fluid |drho| / mu^2, that is Cd Re^2 = 4 Ar / 3 with Ar = g d^3 rho_fluid |drho| / mu^2. The steps 3 to 6 are the numerical solution of this equation for Re by bracketing and bisection.
**Source.** Derived in this repository; see the derivation.

## terminal_velocity
**What it calculates.** The terminal velocity of a sphere for a drag law.
**Equation.**
```text
Ar = g d^3 rho_fluid |drho| / mu^2 ;  Cd(Re) Re^2 = 4 Ar / 3 ;  v = Re mu / (rho_fluid d)
```
**Steps in the code.**
1. Compute Ar with `archimedes_number` (its input checks apply).
2. Solve for Re with `terminal_reynolds_number(ar, re_max, drag)`.
3. Return (Re / d) * (mu / rho_fluid) through `value`.
**Valid range and errors.** Those of the two functions called.
**Derivation.** The balance Cd Re^2 = 4 Ar / 3 is derived in the section of `terminal_reynolds_number`. The definition Re = rho_fluid v d / mu, solved for v, gives v = Re mu / (rho_fluid d).
**Source.** Derived in this repository; see the derivation.

## stokes_terminal_velocity
**What it calculates.** The terminal velocity of a sphere in creeping flow.
**Equation.**
```text
v = g d^2 |rho_particle - rho_fluid| / (18 mu) , valid for Re <= 1
```
**Steps in the code.**
1. Check `diameter`, `rho_particle`, `rho_fluid`, `mu`, `g` > 0 (`InvalidInput`).
2. v = g d (d / mu) |drho| / 18.
3. Compute Re = rho_fluid v d / mu; if Re > `STOKES_RE_MAX` return `OutOfRange` named `diameter`; else return v through `value`.
**Valid range and errors.** As in the steps.
**Derivation.** Start from two stated equations: (1) the balance Cd Re^2 = 4 Ar / 3 (derived in `terminal_reynolds_number`), and (2) the creeping-flow drag law Cd = 24 / Re (Stokes' law, the first-order drag in the limit of small Re; the repository takes it as given, see `stokes_drag_coefficient`). Put (2) in (1): 24 Re = 4 Ar / 3, so Re = Ar / 18. With v = Re mu / (rho_fluid d) and Ar = g d^3 rho_fluid |drho| / mu^2: v = g d^2 |drho| / (18 mu).
**Source.** Derived in this repository from the stated Stokes law; the Stokes law itself is not derived here and its source is in the section of `stokes_drag_coefficient`.
