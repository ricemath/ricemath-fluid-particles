"""A float64 and float32 mirror (numpy) of the methods of the crate and of the stub docs.

It sets the tolerance factor `k` of each fixture row: `k` is the smallest power of two at
least 4 times the largest error of the mirror of a function and variant, at least 16. It is
not code under test. It follows the method of each module doc step by step, in the same type,
with each coefficient rounded to the type (as `T::from_f64` does in the crate).
"""

from collections.abc import Callable

import numpy as np

Num = np.floating
Fn = Callable[..., Num]


def c(dt: type, v: float) -> Num:
    """Return the constant v rounded to the type."""
    return dt(v)


# ---- numbers ----------------------------------------------------------------------------------


def particle_re(_dt: type, v: Num, d: Num, rho: Num, mu: Num) -> Num:
    """Mirror of numbers::particle_reynolds_number."""
    return (rho * abs(v)) * (d / mu)


def packed_re(dt: type, *a: Num) -> Num:
    """Mirror of numbers::packed_bed_reynolds_number; a = (v, d, rho, mu, e)."""
    v, d, rho, mu, e = a
    return (rho * abs(v)) * (d / mu) / (dt(1) - e)


def archimedes(_dt: type, *case: Num) -> Num:
    """Mirror of numbers::archimedes_number; case = (d, rp, rf, mu, g)."""
    d, rp, rf, mu, g = case
    drho = abs(rp - rf)
    q = d / mu
    return g * d * rf * drho * q * q


# ---- drag laws --------------------------------------------------------------------------------


def stokes(dt: type, re: Num) -> Num:
    """Mirror of drag_basic::stokes_drag_coefficient."""
    return c(dt, 24.0) / re


def oseen(dt: type, re: Num) -> Num:
    """Mirror of drag_basic::oseen_drag_coefficient."""
    return c(dt, 24.0) / re + c(dt, 4.5)


def schiller_naumann(dt: type, re: Num) -> Num:
    """Mirror of drag_basic::schiller_naumann_drag_coefficient."""
    s = c(dt, 24.0) / re
    return s * (dt(1) + c(dt, 0.15) * re ** c(dt, 0.687))


def clift_gauvin(dt: type, re: Num) -> Num:
    """Mirror of the stub method of drag_curve::clift_gauvin_drag_coefficient."""
    s = c(dt, 24.0) / re
    return s * (dt(1) + c(dt, 0.152) * re ** c(dt, 0.677)) + c(dt, 0.417) / (
        dt(1) + c(dt, 5070.0) * re ** c(dt, -0.94))


def haider_levenspiel(dt: type, re: Num) -> Num:
    """Mirror of the stub method of drag_curve::haider_levenspiel_drag_coefficient."""
    s = c(dt, 24.0) / re
    return s * (dt(1) + c(dt, 0.1806) * re ** c(dt, 0.6459)) + c(dt, 0.4251) * re / (
        re + c(dt, 6880.95))


def morrison(dt: type, re: Num) -> Num:
    """Mirror of the stub method of drag_curve::morrison_drag_coefficient."""
    s = c(dt, 24.0) / re
    a = re / c(dt, 5.0)
    x = re / c(dt, 263000.0)
    return (s + c(dt, 2.6) * a / (dt(1) + a ** c(dt, 1.52))
            + c(dt, 0.411) * x ** c(dt, 0.06) / (dt(1) + x ** c(dt, 8.0))
            + re ** c(dt, 0.8) / c(dt, 461000.0))


def cheng(dt: type, re: Num) -> Num:
    """Mirror of the stub method of drag_simple::cheng_drag_coefficient."""
    s = c(dt, 24.0) / re
    return s * (dt(1) + c(dt, 0.27) * re) ** c(dt, 0.43) - c(dt, 0.47) * np.expm1(
        -(c(dt, 0.04) * re ** c(dt, 0.38)))


def khan_richardson(dt: type, re: Num) -> Num:
    """Mirror of the stub method of drag_simple::khan_richardson_drag_coefficient."""
    return (c(dt, 2.49) * re ** c(dt, -0.328) + c(dt, 0.34) * re ** c(dt, 0.067)) ** c(dt, 3.18)


def swamee_ojha(dt: type, re: Num) -> Num:
    """Mirror of the stub method of drag_simple::swamee_ojha_drag_coefficient."""
    u = c(dt, 24.0) / re
    r = (c(dt, 130.0) / re) ** c(dt, 0.72) * (re / c(dt, 24.0)) ** c(dt, 1.6)
    b = ((c(dt, 40000.0) / re) ** c(dt, 2.0) + dt(1)) ** c(dt, -0.25)
    q = b * (re / c(dt, 24.0)) ** c(dt, 4.0) / (c(dt, 16.0) * (dt(1) + r) ** c(dt, 2.5))
    return u * (dt(1) + r) ** c(dt, 0.625) * (dt(1) + q) ** c(dt, 0.25)


def rouse(dt: type, re: Num) -> Num:
    """Mirror of the stub method of drag_simple::rouse_drag_coefficient."""
    return c(dt, 24.0) / re + c(dt, 3.0) / np.sqrt(re) + c(dt, 0.34)


def hl_shape(dt: type, re: Num, p: Num) -> Num:
    """Mirror of the stub method of drag_shape::haider_levenspiel_shape_drag_coefficient."""
    a = np.exp(c(dt, 2.3288) + p * (c(dt, -6.4581) + p * c(dt, 2.4486)))
    b = c(dt, 0.0964) + c(dt, 0.5565) * p
    cc = np.exp(c(dt, 4.905) + p * (c(dt, -13.8944) + p * (c(dt, 18.4222) + p * c(dt, -10.2599))))
    d = np.exp(c(dt, 1.4681) + p * (c(dt, 12.2584) + p * (c(dt, -20.7322) + p * c(dt, 15.8855))))
    return (c(dt, 24.0) / re) * (dt(1) + a * re**b) + cc * re / (re + d)


def ganser(dt: type, re: Num, p: Num) -> Num:
    """Mirror of the stub method of drag_shape::ganser_drag_coefficient."""
    w = np.sqrt(p)
    k1 = c(dt, 3.0) * w / (w + c(dt, 2.0))
    k2 = c(dt, 10.0) ** (c(dt, 1.8148) * (-np.log10(p)) ** c(dt, 0.5743))
    r = re * k1 * k2
    return k2 * ((c(dt, 24.0) / r) * (dt(1) + c(dt, 0.1118) * r ** c(dt, 0.6567))
                 + c(dt, 0.4305) * r / (r + c(dt, 3305.0)))


SPHERE: dict[str, Fn] = {
    "stokes": stokes, "oseen": oseen, "schiller_naumann": schiller_naumann,
    "clift_gauvin": clift_gauvin, "haider_levenspiel": haider_levenspiel, "morrison": morrison,
    "cheng": cheng, "khan_richardson": khan_richardson, "swamee_ojha": swamee_ojha,
    "rouse": rouse,
}
SHAPE: dict[str, Fn] = {"haider_levenspiel_shape": hl_shape, "ganser": ganser}


def law_fn(dt: type, variant: str) -> Callable[[Num], Num]:
    """Return the drag mirror of a law variant (`<law>` or `<law>/<sphericity>`)."""
    if "/" in variant:
        tag, p = variant.split("/")
        return lambda re: SHAPE[tag](dt, re, dt(float(p)))
    return lambda re: SPHERE[variant](dt, re)


# ---- terminal velocity ------------------------------------------------------------------------


def terminal_re(dt: type, variant: str, re_max: float, ar: Num) -> Num:
    """Mirror of the stub method of terminal::terminal_reynolds_number."""
    cd = law_fn(dt, variant)
    if ar == 0:
        return dt(0)
    t = (ar * c(dt, 4.0)) / c(dt, 3.0)

    def h(r: Num) -> Num:
        return cd(r) * r * r

    rm = dt(re_max)
    hi = min(t / c(dt, 24.0), rm)
    if h(hi) < t:
        hi = rm
    lo = hi / dt(2)
    while h(lo) >= t:
        hi, lo = lo, lo / dt(2)
    for _ in range(200):
        mid = lo + (hi - lo) / dt(2)
        if mid <= lo or mid >= hi:
            break
        if h(mid) < t:
            lo = mid
        else:
            hi = mid
    return lo if abs(h(lo) - t) < abs(h(hi) - t) else hi


def terminal_v(dt: type, variant: str, re_max: float, case: tuple[Num, ...]) -> Num:
    """Mirror of the stub method of terminal::terminal_velocity."""
    d, _, rf, mu, _ = case
    re = terminal_re(dt, variant, re_max, archimedes(dt, *case))
    return (re / d) * (mu / rf)


def stokes_v(dt: type, *case: Num) -> Num:
    """Mirror of the stub method of terminal::stokes_terminal_velocity."""
    d, rp, rf, mu, g = case
    return g * d * (d / mu) * abs(rp - rf) / c(dt, 18.0)


# ---- transient settling -----------------------------------------------------------------------


def tau(dt: type, d: Num, rp: Num, mu: Num) -> Num:
    """Mirror of the stub method of transient::stokes_relaxation_time."""
    return rp * d * (d / mu) / c(dt, 18.0)


def tvel(_dt: type, t: Num, tau_: Num, v0: Num, vt: Num) -> Num:
    """Mirror of the stub method of transient::stokes_transient_velocity."""
    x = t / tau_
    return v0 * np.exp(-x) + vt * -np.expm1(-x)


def tdist(dt: type, t: Num, tau_: Num, v0: Num, vt: Num) -> Num:
    """Mirror of the stub method of transient::stokes_transient_distance."""
    x = t / tau_
    p = -np.expm1(-x)
    if x < c(dt, 0.5):
        term = x * x / dt(2)
        q = term
        for k in range(3, 43):
            term = -term * x / dt(k)
            q = q + term
            if abs(term) <= np.finfo(dt).eps * abs(q):
                break
        return tau_ * (v0 * p + vt * q)
    return tau_ * v0 * p + vt * (t - tau_ * p)


# ---- hindered settling ------------------------------------------------------------------------


def rz(dt: type, re: Num, w: Num) -> Num:
    """Mirror of the stub method of hindered::richardson_zaki_exponent."""
    if re < c(dt, 0.2):
        return c(dt, 4.65) + c(dt, 19.5) * w
    if re < dt(1):
        return (c(dt, 4.35) + c(dt, 17.5) * w) * re ** c(dt, -0.03)
    if re < c(dt, 200.0):
        return (c(dt, 4.45) + c(dt, 18.0) * w) * re ** c(dt, -0.1)
    if re < c(dt, 500.0):
        return c(dt, 4.45) * re ** c(dt, -0.1)
    return c(dt, 2.39)


def gad(dt: type, re: Num) -> Num:
    """Mirror of the stub method of hindered::garside_al_dibouni_exponent."""
    a = c(dt, 0.1) * re ** c(dt, 0.9)
    return (c(dt, 5.1) + c(dt, 2.7) * a) / (dt(1) + a)


def rowe(dt: type, re: Num) -> Num:
    """Mirror of the stub method of hindered::rowe_exponent."""
    b = re ** c(dt, 0.75)
    return (c(dt, 4.7) + c(dt, 0.41) * b) / (dt(1) + c(dt, 0.175) * b)


def hindered_v(_dt: type, vt: Num, e: Num, n: Num) -> Num:
    """Mirror of the stub method of hindered::hindered_settling_velocity."""
    return vt * e**n


def bed_voidage(dt: type, u: Num, vt: Num, n: Num) -> Num:
    """Mirror of the stub method of hindered::expanded_bed_voidage."""
    return (u / vt) ** (dt(1) / n)


# ---- packed beds and fluidization -------------------------------------------------------------


def ergun(dt: type, *a: Num) -> Num:
    """Mirror of the stub method of packed_bed::ergun_pressure_gradient."""
    d, e, v, rho, mu = a
    m = dt(1) - e
    e3 = e * e * e
    return (m / e3) * (v / d) * (c(dt, 150.0) * mu * m / d + c(dt, 1.75) * rho * v)


def kta(dt: type, *a: Num) -> Num:
    """Mirror of the stub method of packed_bed::kta_pressure_gradient."""
    d, e, v, rho, mu = a
    m = dt(1) - e
    e3 = e * e * e
    rep = packed_re(dt, v, d, rho, mu, e)
    psi = c(dt, 160.0) / rep + c(dt, 3.0) * rep ** c(dt, -0.1)
    return psi * (m / e3) * (rho * v) * (v / d)


def kozeny_carman(dt: type, *a: Num) -> Num:
    """Mirror of the stub method of packed_bed::kozeny_carman_pressure_gradient."""
    d, e, v, _, mu = a
    m = dt(1) - e
    e3 = e * e * e
    return (m / e3) * (v / d) * (c(dt, 180.0) * mu * m / d)


def ergun_velocity(dt: type, *a: Num) -> Num:
    """Mirror of the stub method of packed_bed::ergun_superficial_velocity."""
    d, e, grad, rho, mu = a
    m = dt(1) - e
    e3 = e * e * e
    b = c(dt, 150.0) * mu * m * m / (e3 * d * d)
    q = (c(dt, 7.0) * rho * d / (c(dt, 150.0) * mu * m)) * (grad / b)
    return dt(2) * (grad / b) / (dt(1) + np.sqrt(dt(1) + q))


def ergun_mf(dt: type, ar: Num, e: Num, p: Num) -> Num:
    """Mirror of the stub method of fluidization::ergun_minimum_fluidization_reynolds."""
    m = dt(1) - e
    b = c(dt, 150.0) * m / (p * p * e * e * e)
    q = (c(dt, 7.0) * p / (c(dt, 150.0) * m)) * (ar / b)
    return dt(2) * (ar / b) / (dt(1) + np.sqrt(dt(1) + q))


FIT_C = {"wen_yu": (33.7, 0.0408), "chitester": (28.7, 0.0494), "grace": (27.2, 0.0408)}


def fit_mf(dt: type, fit: str, ar: Num) -> Num:
    """Mirror of the stub method of the three fits of the fluidization module."""
    c1, c2 = (c(dt, v) for v in FIT_C[fit])
    return c2 * ar / (np.sqrt(c1 * c1 + c2 * ar) + c1)
