"""The oracle of ricemath-fluid-particles: routes O, S and X of every function.

Route O: the published form of each relation in mpmath at 70 digits (for an inverse problem
the root by the mpmath bracketing solver `illinois`).
Route S: an independent calculation: exact rational arithmetic (`fractions.Fraction`) for the
rational relations, an own mpmath bisection or `mpmath.findroot` on the defining equation for
the closed-form roots and the inverse problems, `mpmath.quad` of the ODE for the transient
settling, and the published form in exp/log form at 120 digits for the empirical fits (no
independent derivation exists for an empirical fit).
Route X: the Python package fluids (MIT) where it has the relation, else numpy or scipy
float64 of the textbook form: a coarse check.

No code of fluids was read: it is only called for values. The decision points of a range or of
a piecewise relation use the boundary rounded to the type of the fixture file (`CFG["round"]`),
as the crate compares with `T::from_f64(boundary)`.
"""

from collections.abc import Callable
from fractions import Fraction

import fluids
import fluids.packed_bed
import mpmath as mp
import numpy as np
from scipy import optimize

mp.mp.dps = 70
CFG: dict[str, Callable[[float], float]] = {"round": float}
G_FLUIDS = 9.80665


class NoValueError(Exception):
    """The inputs are valid, but no value exists."""


class NearBoundaryError(Exception):
    """A derived quantity is within 1e-4 of a range boundary: the row is not written."""


def near(v: mp.mpf, boundary: mp.mpf) -> None:
    """Raise NearBoundaryError when v is within 1e-4 relative of the boundary."""
    if abs(v - boundary) <= mp.mpf("1e-4") * abs(boundary):
        raise NearBoundaryError


class OutOfRangeError(Exception):
    """A valid input is outside the stated range of the relation."""

    def __init__(self, name: str) -> None:
        """Keep the argument name of the range."""
        super().__init__(name)
        self.name = name


def rb(v: float) -> mp.mpf:
    """Return a boundary constant rounded to the type of the fixture file, as mpf."""
    return mp.mpf(CFG["round"](v))


def mpf(v: object) -> mp.mpf:
    """Return the exact mpf of a decimal text or a number."""
    return mp.mpf(v)


def frac_mp(q: Fraction) -> mp.mpf:
    """Return a Fraction as mpf."""
    return mp.mpf(q.numerator) / q.denominator


def check_re(re: mp.mpf, re_max: float) -> None:
    """Raise OutOfRangeError('re') above the stated range."""
    if re > rb(re_max):
        raise OutOfRangeError(name="re")


def finite_or_none(v: float) -> float | None:
    """Return v when finite, else None."""
    return v if np.isfinite(v) else None


# ---- numbers ----------------------------------------------------------------------------------


def particle_re(v: mp.mpf, d: mp.mpf, rho: mp.mpf, mu: mp.mpf) -> mp.mpf:
    """Route O: rho |v| d / mu."""
    return rho * abs(v) * d / mu


def packed_re(v: mp.mpf, d: mp.mpf, rho: mp.mpf, mu: mp.mpf, e: mp.mpf) -> mp.mpf:
    """Route O: rho |v| d / (mu (1 - e))."""
    return rho * abs(v) * d / (mu * (1 - e))


def archimedes(d: mp.mpf, rp: mp.mpf, rf: mp.mpf, mu: mp.mpf, g: mp.mpf) -> mp.mpf:
    """Route O: g d^3 rho_f |rho_p - rho_f| / mu^2."""
    return g * d**3 * rf * abs(rp - rf) / mu**2


def q_of(v: mp.mpf) -> Fraction:
    """Return the exact Fraction of an mpf that holds a float."""
    return Fraction(float(v))


def particle_re_s(v: mp.mpf, d: mp.mpf, rho: mp.mpf, mu: mp.mpf) -> mp.mpf:
    """Route S: exact rational arithmetic."""
    return frac_mp(q_of(rho) * abs(q_of(v)) * q_of(d) / q_of(mu))


def packed_re_s(v: mp.mpf, d: mp.mpf, rho: mp.mpf, mu: mp.mpf, e: mp.mpf) -> mp.mpf:
    """Route S: exact rational arithmetic."""
    return frac_mp(q_of(rho) * abs(q_of(v)) * q_of(d) / (q_of(mu) * (1 - q_of(e))))


def archimedes_s(d: mp.mpf, rp: mp.mpf, rf: mp.mpf, mu: mp.mpf, g: mp.mpf) -> mp.mpf:
    """Route S: exact rational arithmetic."""
    qd = q_of(d)
    return frac_mp(q_of(g) * qd * qd * qd * q_of(rf) * abs(q_of(rp) - q_of(rf)) / q_of(mu) ** 2)


# ---- drag laws --------------------------------------------------------------------------------

RE_MAX = {
    "stokes": 1.0, "oseen": 5.0, "schiller_naumann": 1000.0, "clift_gauvin": 3e5,
    "haider_levenspiel": 2.6e5, "morrison": 1e6, "cheng": 2e5, "khan_richardson": 1e5,
    "swamee_ojha": 1.5e5, "rouse": 2e5, "haider_levenspiel_shape": 2.6e5, "ganser": 1e5,
}
SPHERICITY_MIN = {"haider_levenspiel_shape": 0.026, "ganser": 0.1}
FLUIDS_METHOD = {
    "stokes": "Stokes", "clift_gauvin": "Clift_Gauvin", "haider_levenspiel": "Haider_Levenspiel",
    "morrison": "Morrison", "cheng": "Cheng", "khan_richardson": "Khan_Richardson",
    "swamee_ojha": "Swamee_Ojha", "rouse": "Rouse",
}


def pw(x: mp.mpf, p: str) -> mp.mpf:
    """Return x to the decimal power p."""
    return mp.power(x, mpf(p))


def _hl_shape(re: mp.mpf, p: mp.mpf) -> mp.mpf:
    """Haider and Levenspiel, non-spherical form."""
    a = mp.exp(mpf("2.3288") - mpf("6.4581") * p + mpf("2.4486") * p**2)
    b = mpf("0.0964") + mpf("0.5565") * p
    c = mp.exp(mpf("4.905") - mpf("13.8944") * p + mpf("18.4222") * p**2 - mpf("10.2599") * p**3)
    d = mp.exp(mpf("1.4681") + mpf("12.2584") * p - mpf("20.7322") * p**2 + mpf("15.8855") * p**3)
    return 24 / re * (1 + a * mp.power(re, b)) + c / (1 + d / re)


def _ganser(re: mp.mpf, p: mp.mpf) -> mp.mpf:
    """Ganser, isometric particles without a wall."""
    k1 = 1 / (mpf(1) / 3 + mpf(2) / 3 / mp.sqrt(p))
    k2 = mp.power(10, mpf("1.8148") * pw(-mp.log10(p), "0.5743"))
    r = re * k1 * k2
    return k2 * (24 / r * (1 + mpf("0.1118") * pw(r, "0.6567")) + mpf("0.4305") / (1 + 3305 / r))


def _morrison(re: mp.mpf) -> mp.mpf:
    """Morrison, the published form."""
    a, x = re / 5, re / 263000
    return (24 / re + mpf("2.6") * a / (1 + pw(a, "1.52"))
            + mpf("0.411") * pw(x, "-7.94") / (1 + pw(x, "-8")) + pw(re, "0.8") / 461000)


def _swamee_ojha(re: mp.mpf) -> mp.mpf:
    """Swamee and Ojha, the published form."""
    inner = 16 * pw(pw(24 / re, "1.6") + pw(130 / re, "0.72"), "2.5")
    return mpf("0.5") * pw(inner + pw((40000 / re) ** 2 + 1, "-0.25"), "0.25")


SPHERE_FORMS: dict[str, Callable[[mp.mpf], mp.mpf]] = {
    "stokes": lambda re: 24 / re,
    "oseen": lambda re: 24 / re * (1 + 3 * re / 16),
    "schiller_naumann": lambda re: 24 / re * (1 + mpf("0.15") * pw(re, "0.687")),
    "clift_gauvin": lambda re: (24 / re * (1 + mpf("0.152") * pw(re, "0.677"))
                                + mpf("0.417") / (1 + 5070 * pw(re, "-0.94"))),
    "haider_levenspiel": lambda re: (24 / re * (1 + mpf("0.1806") * pw(re, "0.6459"))
                                     + mpf("0.4251") / (1 + mpf("6880.95") / re)),
    "morrison": _morrison,
    "cheng": lambda re: (24 / re * pw(1 + mpf("0.27") * re, "0.43")
                         + mpf("0.47") * (1 - mp.exp(-mpf("0.04") * pw(re, "0.38")))),
    "khan_richardson": lambda re: pw(mpf("2.49") * pw(re, "-0.328")
                                     + mpf("0.34") * pw(re, "0.067"), "3.18"),
    "swamee_ojha": _swamee_ojha,
    "rouse": lambda re: 24 / re + 3 / mp.sqrt(re) + mpf("0.34"),
}
SHAPE_FORMS: dict[str, Callable[[mp.mpf, mp.mpf], mp.mpf]] = {
    "haider_levenspiel_shape": _hl_shape,
    "ganser": _ganser,
}


def cd_published(law: str, re: mp.mpf, phi: mp.mpf | None = None) -> mp.mpf:
    """Route O: the published form of each drag law (no range check)."""
    if law in SHAPE_FORMS:
        return SHAPE_FORMS[law](re, phi)
    return SPHERE_FORMS[law](re)


def split_law(variant: str) -> tuple[str, mp.mpf | None]:
    """Return the law tag and the sphericity of a variant text."""
    if "/" in variant:
        tag, p = variant.split("/")
        return tag, mp.mpf(CFG["round"](float(p)))
    return variant, None


def check_shape(law: str, phi: mp.mpf | None) -> None:
    """Raise OutOfRangeError('sphericity') below the minimum of a shape law."""
    if phi is not None and phi < rb(SPHERICITY_MIN[law]):
        raise OutOfRangeError(name="sphericity")


def drag_o(law: str, re: mp.mpf, phi: mp.mpf | None = None) -> mp.mpf:
    """Route O of a drag function: the range checks, then the published form."""
    check_re(re, RE_MAX[law])
    if law in SPHERICITY_MIN:
        check_shape(law, phi)
    return cd_published(law, re, phi)


def drag_s(law: str, re: mp.mpf, phi: mp.mpf | None = None) -> mp.mpf:
    """Route S of a drag function: the published form at 120 digits, rational where exact."""
    if law == "stokes":
        return frac_mp(24 / q_of(re))
    if law == "oseen":
        q = q_of(re)
        return frac_mp(24 / q * (1 + 3 * q / 16))
    with mp.workdps(120):
        v = cd_published(law, mp.mpf(re), None if phi is None else mp.mpf(phi))
    return +v


def drag_x(law: str, re: float, phi: float | None = None) -> float | None:
    """Route X of a drag function: fluids where it has the law, else numpy float64."""
    if law in FLUIDS_METHOD:
        return float(fluids.drag_sphere(re, Method=FLUIDS_METHOD[law]))
    with np.errstate(all="ignore"):
        r = np.float64(re)
        if law == "oseen":
            return float(24 / r * (1 + 3 * r / 16))
        if law == "schiller_naumann":
            return float(24 / r * (1 + 0.15 * r**0.687))
        p = np.float64(phi)
        if law == "haider_levenspiel_shape":
            a = np.exp(2.3288 - 6.4581 * p + 2.4486 * p**2)
            b = 0.0964 + 0.5565 * p
            c = np.exp(4.905 - 13.8944 * p + 18.4222 * p**2 - 10.2599 * p**3)
            d = np.exp(1.4681 + 12.2584 * p - 20.7322 * p**2 + 15.8855 * p**3)
            return float(24 / r * (1 + a * r**b) + c / (1 + d / r))
        k1 = 1 / (1 / 3 + 2 / 3 / np.sqrt(p))
        k2 = 10 ** (1.8148 * (-np.log10(p)) ** 0.5743)
        rr = r * k1 * k2
        return float(k2 * (24 / rr * (1 + 0.1118 * rr**0.6567) + 0.4305 / (1 + 3305 / rr)))


# ---- terminal velocity ------------------------------------------------------------------------


def h_of(law: str, phi: mp.mpf | None) -> Callable[[mp.mpf], mp.mpf]:
    """Return h(Re) = Cd(Re) Re^2 of a law (no range check)."""
    return lambda r: cd_published(law, r, phi) * r * r


def terminal_re(law: str, ar: mp.mpf, phi: mp.mpf | None = None) -> mp.mpf:
    """Route O: the root of Cd(Re) Re^2 = 4 Ar / 3 (illinois), with the range of the law."""
    if ar == 0:
        return mp.mpf(0)
    t = 4 * ar / 3
    h = h_of(law, phi)
    hi = t / 24
    lo = hi
    while h(lo) >= t:
        lo /= 2
    while h(hi) < t:
        hi *= 2
    root = mp.findroot(lambda r: h(r) / t - 1, (lo, hi), solver="illinois")
    if abs(h(root) - t) > mp.mpf(10) ** -60 * t:
        msg = f"terminal root residual at {law} {ar}"
        raise SystemExit(msg)
    near(root, rb(RE_MAX[law]))
    if root > rb(RE_MAX[law]):
        raise OutOfRangeError(name="ar")
    if law in SPHERICITY_MIN:
        check_shape(law, phi)
    return root


def terminal_re_s(law: str, ar: mp.mpf, phi: mp.mpf | None = None) -> mp.mpf:
    """Route S: closed forms (Stokes, Oseen) or an own bisection at 70 digits."""
    if ar == 0:
        return mp.mpf(0)
    t = 4 * ar / 3
    if law == "stokes":
        return t / 24
    if law == "oseen":
        return 2 * t / (24 + mp.sqrt(24**2 + 4 * mpf("4.5") * t))
    h = h_of(law, phi)
    lo, hi = mp.mpf(0), t / 24
    while h(hi) < t:
        hi *= 2
    for _ in range(400):
        mid = (lo + hi) / 2
        if h(mid) < t:
            lo = mid
        else:
            hi = mid
        if hi - lo <= mp.mpf(10) ** -66 * hi:
            break
    return (lo + hi) / 2


def terminal_re_x(law: str, ar: float, phi: float | None = None) -> float | None:
    """Route X: scipy brentq in float64 on the numpy or fluids drag of the law."""
    if ar == 0:
        return 0.0
    t = 4 * ar / 3

    def f(r: float) -> float:
        return drag_x(law, r, phi) * r * r - t

    hi = t / 24
    lo = hi
    with np.errstate(all="ignore"):
        if not np.isfinite(f(hi)):
            return None
        while f(lo) >= 0 and lo > 1e-300:
            lo /= 2
        while f(hi) < 0:
            hi *= 2
        try:
            return float(optimize.brentq(f, lo, hi, xtol=1e-300, rtol=1e-15, maxiter=500))
        except (ValueError, RuntimeError):
            return None


Case = tuple[mp.mpf, mp.mpf, mp.mpf, mp.mpf, mp.mpf]
FCase = tuple[float, float, float, float, float]


def terminal_v(law: str, phi: mp.mpf | None, case: Case) -> mp.mpf:
    """Route O: Re mu / (rho_f d) at the terminal Reynolds number; case = (d, rp, rf, mu, g)."""
    d, _, rf, mu, _ = case
    re = terminal_re(law, archimedes(*case), phi)
    return re * mu / (rf * d)


def terminal_v_s(law: str, phi: mp.mpf | None, case: Case) -> mp.mpf:
    """Route S: the same with the route S root and the exact Archimedes number."""
    d, _, rf, mu, _ = case
    re = terminal_re_s(law, archimedes_s(*case), phi)
    return re * mu / (rf * d)


def terminal_v_x(law: str, phi: float | None, case: FCase) -> float | None:
    """Route X: fluids v_terminal (g = 9.80665 and a law it has), else brentq."""
    d, rp, rf, mu, g = case
    if law in FLUIDS_METHOD and g == G_FLUIDS and rp > rf:
        return abs(float(fluids.v_terminal(d, rp, rf, mu, Method=FLUIDS_METHOD[law])))
    ar = g * d**3 * rf * abs(rp - rf) / mu**2
    re = terminal_re_x(law, ar, phi)
    return None if re is None else re * mu / (rf * d)


def stokes_v(d: mp.mpf, rp: mp.mpf, rf: mp.mpf, mu: mp.mpf, g: mp.mpf) -> mp.mpf:
    """Route O: g d^2 |rho_p - rho_f| / (18 mu), in the range Re <= 1."""
    v = g * d**2 * abs(rp - rf) / (18 * mu)
    near(rf * v * d / mu, rb(RE_MAX["stokes"]))
    if rf * v * d / mu > rb(RE_MAX["stokes"]):
        raise OutOfRangeError(name="diameter")
    return v


def stokes_v_s(d: mp.mpf, rp: mp.mpf, rf: mp.mpf, mu: mp.mpf, g: mp.mpf) -> mp.mpf:
    """Route S: exact rational arithmetic."""
    qd = q_of(d)
    return frac_mp(q_of(g) * qd * qd * abs(q_of(rp) - q_of(rf)) / (18 * q_of(mu)))


def stokes_v_x(d: float, rp: float, rf: float, mu: float, g: float) -> float | None:
    """Route X: fluids v_terminal with the Stokes law (g = 9.80665), else numpy."""
    if g == G_FLUIDS and rp > rf:
        return abs(float(fluids.v_terminal(d, rp, rf, mu, Method="Stokes")))
    return g * d * d * abs(rp - rf) / (18 * mu)


# ---- transient settling -----------------------------------------------------------------------


def tau_o(d: mp.mpf, rp: mp.mpf, mu: mp.mpf) -> mp.mpf:
    """Route O: rho_p d^2 / (18 mu)."""
    return rp * d**2 / (18 * mu)


def tau_s(d: mp.mpf, rp: mp.mpf, mu: mp.mpf) -> mp.mpf:
    """Route S: exact rational arithmetic."""
    qd = q_of(d)
    return frac_mp(q_of(rp) * qd * qd / (18 * q_of(mu)))


def tvel(t: mp.mpf, tau: mp.mpf, v0: mp.mpf, vt: mp.mpf) -> mp.mpf:
    """Route O: vt + (v0 - vt) exp(-t / tau)."""
    return vt + (v0 - vt) * mp.exp(-t / tau)


def tdist(t: mp.mpf, tau: mp.mpf, v0: mp.mpf, vt: mp.mpf) -> mp.mpf:
    """Route O: vt t + (v0 - vt) tau (1 - exp(-t / tau))."""
    return vt * t + (v0 - vt) * tau * (-mp.expm1(-t / tau))


def pieces(t: mp.mpf, tau: mp.mpf) -> list[mp.mpf]:
    """Return the quadrature points 0, tau, 10 tau, ... below t, and t."""
    return [mp.mpf(0), *[k * tau for k in (1, 10, 100) if k * tau < t], t]


def tvel_s(t: mp.mpf, tau: mp.mpf, v0: mp.mpf, vt: mp.mpf) -> mp.mpf | None:
    """Route S: v0 plus the integral of dv/dt = (vt - v) / tau along the solution.

    Not for t > 50 tau: the sum cancels there (route O alone covers those rows).
    """
    if t == 0 or t > 50 * tau:
        return None
    return v0 + mp.quad(lambda s: (vt - tvel(s, tau, v0, vt)) / tau, pieces(t, tau))


def tdist_s(t: mp.mpf, tau: mp.mpf, v0: mp.mpf, vt: mp.mpf) -> mp.mpf:
    """Route S: mpmath.quad of the velocity."""
    if t == 0:
        return mp.mpf(0)
    return mp.quad(lambda s: tvel(s, tau, v0, vt), pieces(t, tau))


def tvel_x(t: float, tau: float, v0: float, vt: float) -> float:
    """Route X: numpy float64 of the textbook form."""
    return float(vt + (v0 - vt) * np.exp(-t / tau))


def tdist_x(t: float, tau: float, v0: float, vt: float) -> float:
    """Route X: numpy float64 of the textbook form."""
    return float(vt * t + (v0 - vt) * tau * (1 - np.exp(-t / tau)))


def tvel_scale(t: mp.mpf, tau: mp.mpf, v0: mp.mpf, vt: mp.mpf) -> mp.mpf:
    """Return |v0| e (1 + x) + |vt| (p + x e), e = exp(-x), p = 1 - e: the rounding of x counts."""
    x = t / tau
    e = mp.exp(-x)
    return abs(v0) * e * (1 + x) + abs(vt) * (-mp.expm1(-x) + x * e)


def tdist_scale(t: mp.mpf, tau: mp.mpf, v0: mp.mpf, vt: mp.mpf) -> mp.mpf:
    """Return tau (|v0| (p + x e) + |vt| (x - p + x p)), p = 1 - e, e = exp(-x)."""
    x = t / tau
    e = mp.exp(-x)
    p = -mp.expm1(-x)
    return tau * (abs(v0) * (p + x * e) + abs(vt) * (x - p + x * p))


# ---- hindered settling ------------------------------------------------------------------------


def rz_exponent(re: mp.mpf, w: mp.mpf) -> mp.mpf:
    """Route O: the Richardson-Zaki exponent, boundaries rounded to the type."""
    if re < rb(0.2):
        return mpf("4.65") + mpf("19.5") * w
    if re < rb(1.0):
        return (mpf("4.35") + mpf("17.5") * w) * pw(re, "-0.03")
    if re < rb(200.0):
        return (mpf("4.45") + 18 * w) * pw(re, "-0.1")
    if re < rb(500.0):
        return mpf("4.45") * pw(re, "-0.1")
    return mpf("2.39")


def rz_exponent_s(re: mp.mpf, w: mp.mpf) -> mp.mpf:
    """Route S: the same at 120 digits in exp/log form."""
    with mp.workdps(120):
        r, ww = mp.mpf(re), mp.mpf(w)

        def pe(e: str) -> mp.mpf:
            return mp.exp(mpf(e) * mp.log(r)) if r > 0 else mp.mpf(0)

        if re < rb(0.2):
            v = mpf("4.65") + mpf("19.5") * ww
        elif re < rb(1.0):
            v = (mpf("4.35") + mpf("17.5") * ww) * pe("-0.03")
        elif re < rb(200.0):
            v = (mpf("4.45") + 18 * ww) * pe("-0.1")
        elif re < rb(500.0):
            v = mpf("4.45") * pe("-0.1")
        else:
            v = mpf("2.39")
    return +v


def rz_exponent_x(re: float, w: float) -> float:
    """Route X: numpy float64 of the table."""
    r = np.float64(re)
    if r < CFG["round"](0.2):
        return 4.65 + 19.5 * w
    if r < CFG["round"](1.0):
        return float((4.35 + 17.5 * w) * r**-0.03)
    if r < CFG["round"](200.0):
        return float((4.45 + 18 * w) * r**-0.1)
    if r < CFG["round"](500.0):
        return float(4.45 * r**-0.1)
    return 2.39


def gad(re: mp.mpf) -> mp.mpf:
    """Route O: Garside and Al-Dibouni, (5.1 + 2.7 a) / (1 + a), a = 0.1 Re^0.9."""
    a = mpf("0.1") * pw(re, "0.9")
    return (mpf("5.1") + mpf("2.7") * a) / (1 + a)


def gad_s(re: mp.mpf) -> mp.mpf:
    """Route S: the root of (5.1 - n) = 0.1 Re^0.9 (n - 2.7) by findroot."""
    a = mpf("0.1") * pw(re, "0.9")
    return mp.findroot(lambda n: (mpf("5.1") - n) - a * (n - mpf("2.7")),
                       (mpf("2.7"), mpf("5.1")), solver="illinois")


def gad_x(re: float) -> float:
    """Route X: numpy float64 of the published relation, solved for n."""
    a = 0.1 * np.float64(re) ** 0.9
    return float((5.1 + 2.7 * a) / (1 + a))


def rowe(re: mp.mpf) -> mp.mpf:
    """Route O: Rowe, (4.7 + 0.41 Re^0.75) / (1 + 0.175 Re^0.75)."""
    b = pw(re, "0.75")
    return (mpf("4.7") + mpf("0.41") * b) / (1 + mpf("0.175") * b)


def rowe_s(re: mp.mpf) -> mp.mpf:
    """Route S: the same at 120 digits in exp/log form."""
    with mp.workdps(120):
        r = mp.mpf(re)
        b = mp.exp(mpf("0.75") * mp.log(r)) if r > 0 else mp.mpf(0)
        v = (mpf("4.7") + mpf("0.41") * b) / (1 + mpf("0.175") * b)
    return +v


def rowe_x(re: float) -> float:
    """Route X: numpy float64."""
    b = np.float64(re) ** 0.75
    return float((4.7 + 0.41 * b) / (1 + 0.175 * b))


def hindered_v(vt: mp.mpf, e: mp.mpf, n: mp.mpf) -> mp.mpf:
    """Route O: vt e^n."""
    return vt * mp.power(e, n)


def hindered_v_s(vt: mp.mpf, e: mp.mpf, n: mp.mpf) -> mp.mpf:
    """Route S: vt exp(n ln e) at 120 digits."""
    with mp.workdps(120):
        v = mp.mpf(vt) * mp.exp(mp.mpf(n) * mp.log(mp.mpf(e)))
    return +v


def bed_voidage(u: mp.mpf, vt: mp.mpf, n: mp.mpf) -> mp.mpf:
    """Route O: (u / vt)^(1 / n); NoValue above vt."""
    if u > vt:
        raise NoValueError
    return mp.power(u / vt, 1 / n)


def bisect(f: Callable[[mp.mpf], mp.mpf], lo: mp.mpf, hi: mp.mpf) -> mp.mpf:
    """Return the root of a rising f in [lo, hi] by bisection to 1e-66 relative."""
    for _ in range(2000):
        mid = (lo + hi) / 2
        if f(mid) < 0:
            lo = mid
        else:
            hi = mid
        if hi - lo <= mp.mpf(10) ** -66 * hi:
            break
    return (lo + hi) / 2


def bed_voidage_s(u: mp.mpf, vt: mp.mpf, n: mp.mpf) -> mp.mpf | None:
    """Route S: the root of vt e^n / u = 1 in (0, 1] by bisection."""
    if u in (0, vt):
        return None
    return bisect(lambda e: vt * mp.power(e, n) / u - 1, mp.mpf(0), mp.mpf(1))


# ---- packed beds ------------------------------------------------------------------------------


def ergun(d: mp.mpf, e: mp.mpf, v: mp.mpf, rho: mp.mpf, mu: mp.mpf) -> mp.mpf:
    """Route O: 150 mu (1-e)^2 v / (e^3 d^2) + 1.75 rho (1-e) v^2 / (e^3 d)."""
    return 150 * mu * (1 - e) ** 2 * v / (e**3 * d**2) + mpf("1.75") * rho * (1 - e) * v**2 / (
        e**3 * d)


def ergun_s(d: mp.mpf, e: mp.mpf, v: mp.mpf, rho: mp.mpf, mu: mp.mpf) -> mp.mpf:
    """Route S: exact rational arithmetic."""
    qd, qe, qv = q_of(d), q_of(e), q_of(v)
    m = 1 - qe
    return frac_mp(150 * q_of(mu) * m * m * qv / (qe**3 * qd * qd)
                   + Fraction(7, 4) * q_of(rho) * m * qv * qv / (qe**3 * qd))


def ergun_x(d: float, e: float, v: float, rho: float, mu: float) -> float:
    """Route X: fluids Ergun (L = 1)."""
    return float(fluids.packed_bed.Ergun(dp=d, voidage=e, vs=v, rho=rho, mu=mu, L=1.0))


def kta(d: mp.mpf, e: mp.mpf, v: mp.mpf, rho: mp.mpf, mu: mp.mpf) -> mp.mpf:
    """Route O: (160 / Re' + 3 / Re'^0.1) (1 - e) / e^3 rho v^2 / d, with the KTA ranges."""
    if e < rb(0.36) or e > rb(0.42):
        raise OutOfRangeError(name="voidage")
    rep = packed_re(v, d, rho, mu, e)
    near(rep, mp.mpf(1))
    near(rep, rb(1e5))
    if rep < 1 or rep > rb(1e5):
        raise OutOfRangeError(name="velocity")
    psi = 160 / rep + 3 / pw(rep, "0.1")
    return psi * (1 - e) / e**3 * rho * v**2 / d


def kta_s(d: mp.mpf, e: mp.mpf, v: mp.mpf, rho: mp.mpf, mu: mp.mpf) -> mp.mpf:
    """Route S: the viscous term exact, the other term in exp/log form at 120 digits."""
    qd, qe, qv, qr, qm = q_of(d), q_of(e), q_of(v), q_of(rho), q_of(mu)
    m = 1 - qe
    viscous = frac_mp(160 * qm * m * m * qv / (qe**3 * qd * qd))
    with mp.workdps(120):
        rep = frac_mp(qr * qv * qd / (qm * m))
        inertial = 3 * mp.exp(-mpf("0.1") * mp.log(rep)) * frac_mp(m * qr * qv * qv / (qe**3 * qd))
        v_ = viscous + inertial
    return +v_


def kta_x(d: float, e: float, v: float, rho: float, mu: float) -> float:
    """Route X: fluids KTA (L = 1)."""
    return float(fluids.packed_bed.KTA(dp=d, voidage=e, vs=v, rho=rho, mu=mu, L=1.0))


def kozeny_carman(d: mp.mpf, e: mp.mpf, v: mp.mpf, rho: mp.mpf, mu: mp.mpf) -> mp.mpf:
    """Route O: 180 mu (1 - e)^2 v / (e^3 d^2), for Re' <= 10."""
    near(packed_re(v, d, rho, mu, e), mp.mpf(10))
    if packed_re(v, d, rho, mu, e) > 10:
        raise OutOfRangeError(name="velocity")
    return 180 * mu * (1 - e) ** 2 * v / (e**3 * d**2)


def kozeny_carman_s(d: mp.mpf, e: mp.mpf, v: mp.mpf, _rho: mp.mpf, mu: mp.mpf) -> mp.mpf:
    """Route S: exact rational arithmetic."""
    qd, qe = q_of(d), q_of(e)
    return frac_mp(180 * q_of(mu) * (1 - qe) ** 2 * q_of(v) / (qe**3 * qd * qd))


def kozeny_carman_x(d: float, e: float, v: float, _rho: float, mu: float) -> float:
    """Route X: numpy float64."""
    return 180 * mu * (1 - e) ** 2 * v / (e**3 * d**2)


def ergun_velocity(d: mp.mpf, e: mp.mpf, grad: mp.mpf, rho: mp.mpf, mu: mp.mpf) -> mp.mpf:
    """Route O: the positive root of a v^2 + b v = G."""
    a = mpf("1.75") * rho * (1 - e) / (e**3 * d)
    b = 150 * mu * (1 - e) ** 2 / (e**3 * d**2)
    return 2 * grad / (b + mp.sqrt(b * b + 4 * a * grad))


def ergun_velocity_s(d: mp.mpf, e: mp.mpf, grad: mp.mpf, rho: mp.mpf, mu: mp.mpf
                     ) -> mp.mpf | None:
    """Route S: findroot of the forward Ergun relation."""
    if grad == 0:
        return None
    hi = mp.mpf(1)
    while ergun(d, e, hi, rho, mu) < grad:
        hi *= 2
    return mp.findroot(lambda v: ergun(d, e, v, rho, mu) - grad, (mp.mpf(0), hi),
                       solver="illinois")


def ergun_velocity_x(d: float, e: float, grad: float, rho: float, mu: float) -> float:
    """Route X: numpy float64 of the textbook quadratic formula."""
    a = 1.75 * rho * (1 - e) / (e**3 * d)
    b = 150 * mu * (1 - e) ** 2 / (e**3 * d**2)
    return float((-b + np.sqrt(b * b + 4 * a * grad)) / (2 * a))


# ---- minimum fluidization ---------------------------------------------------------------------

FITS = {"wen_yu": ("33.7", "0.0408"), "chitester": ("28.7", "0.0494"),
        "grace": ("27.2", "0.0408")}


def ergun_mf(ar: mp.mpf, e: mp.mpf, p: mp.mpf) -> mp.mpf:
    """Route O: the positive root of a Re^2 + b Re = Ar."""
    a = mpf("1.75") / (p * e**3)
    b = 150 * (1 - e) / (p**2 * e**3)
    return 2 * ar / (b + mp.sqrt(b * b + 4 * a * ar))


def ergun_mf_s(ar: mp.mpf, e: mp.mpf, p: mp.mpf) -> mp.mpf | None:
    """Route S: findroot of the Ergun balance."""
    if ar == 0:
        return None
    a = mpf("1.75") / (p * e**3)
    b = 150 * (1 - e) / (p**2 * e**3)
    hi = mp.mpf(1)
    while a * hi * hi + b * hi < ar:
        hi *= 2
    return mp.findroot(lambda r: a * r * r + b * r - ar, (mp.mpf(0), hi), solver="illinois")


def ergun_mf_x(ar: float, e: float, p: float) -> float:
    """Route X: numpy float64 of the textbook quadratic formula."""
    a = 1.75 / (p * e**3)
    b = 150 * (1 - e) / (p**2 * e**3)
    return float((-b + np.sqrt(b * b + 4 * a * ar)) / (2 * a))


def fit_mf(fit: str, ar: mp.mpf) -> mp.mpf:
    """Route O: sqrt(c1^2 + c2 Ar) - c1."""
    c1, c2 = (mpf(c) for c in FITS[fit])
    return mp.sqrt(c1 * c1 + c2 * ar) - c1


def fit_mf_s(fit: str, ar: mp.mpf) -> mp.mpf | None:
    """Route S: findroot of Re^2 + 2 c1 Re = c2 Ar."""
    if ar == 0:
        return None
    c1, c2 = (mpf(c) for c in FITS[fit])
    hi = mp.mpf(1)
    while hi * hi + 2 * c1 * hi < c2 * ar:
        hi *= 2
    return mp.findroot(lambda r: r * r + 2 * c1 * r - c2 * ar, (mp.mpf(0), hi), solver="illinois")


def fit_mf_x(fit: str, ar: float) -> float:
    """Route X: numpy float64 of the textbook form."""
    c1, c2 = (float(c) for c in FITS[fit])
    return float(np.sqrt(c1 * c1 + c2 * ar) - c1)
