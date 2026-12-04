"""Write the fixtures of ricemath-fluid-particles and their MANIFEST.

Run from the repository root with the oracle Python (mpmath, numpy, scipy, fluids):

    nice -n 10 <python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/values.tsv, tests/fixtures/values_f32.tsv and tests/fixtures/MANIFEST.
Stops (exit 1) when routes O and S differ, when the float mirror of a stated method gives no
finite value where the oracle has a finite value, or when a row cannot be computed.
"""

import argparse
import hashlib
import importlib.util
import itertools
import pathlib
import platform
from collections.abc import Callable
from dataclasses import dataclass, field
from types import ModuleType

import fluids
import mpmath as mp
import numpy as np
import scipy

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
VERSION = "1.0"


def load(name: str) -> ModuleType:
    """Load a sibling module of this script (python -I does not add the script folder)."""
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        msg = f"cannot load {name}"
        raise SystemExit(msg)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


F = load("formulas")
M = load("mirror")

S_TOL = mp.mpf(10) ** -45
K_FLOOR = 16
K_FLOOR_SOLVER = 64
COLUMNS = ["function", "variant", "a1", "a2", "a3", "a4", "a5", "error", "o", "o_dec", "scale",
           "k", "x", "mono"]
NAN, INF = float("nan"), float("inf")
BAD = {"finite": [NAN, INF, -INF], "ge0": [-1.0, NAN, INF], "gt0": [0.0, -1.0, NAN, INF],
       "open01": [0.0, 1.0, -0.5, NAN], "unitc": [0.0, 1.5, NAN], "wall": [-0.1, 1.0, NAN]}

RE_GRID = [1e-38, 1e-30, 1e-12, 1e-6, 1e-3, 0.01, 0.1, 0.2, 0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0,
           100.0, 200.0, 500.0, 1000.0, 2000.0, 5000.0, 1e4, 2e4, 5e4, 1e5, 1.5e5, 2e5, 2.6e5,
           3e5, 5e5, 1e6]
SHAPE_RE = [1e-6, 1e-3, 0.1, 1.0, 10.0, 100.0, 1000.0, 1e4, 1e5, 2.6e5]
PHI = [1.0, 0.9, 0.7, 0.5, 0.3, 0.1, 0.026]
DRAG = {"stokes_drag_coefficient": "stokes", "oseen_drag_coefficient": "oseen",
        "schiller_naumann_drag_coefficient": "schiller_naumann",
        "clift_gauvin_drag_coefficient": "clift_gauvin",
        "haider_levenspiel_drag_coefficient": "haider_levenspiel",
        "morrison_drag_coefficient": "morrison", "cheng_drag_coefficient": "cheng",
        "khan_richardson_drag_coefficient": "khan_richardson",
        "swamee_ojha_drag_coefficient": "swamee_ojha", "rouse_drag_coefficient": "rouse"}
SHAPE = {"haider_levenspiel_shape_drag_coefficient": "haider_levenspiel_shape",
         "ganser_drag_coefficient": "ganser"}
SEED_LAWS = ["stokes", "oseen", "schiller_naumann"]
ALL_LAWS = [*DRAG.values(), "haider_levenspiel_shape/0.7", "ganser/0.7"]
AR_GRID = [0.0, 1e-30, 1e-12, 1e-6, 1e-3, 0.1, 1.0, 10.0, 17.0, 100.0, 170.0, 1e3, 1e4, 1e5, 3e5,
           1e6]
G0 = 9.80665
TV_CASES = ([(d, 2650.0, 1000.0, 1e-3, G0) for d in (1e-6, 1e-5, 3e-5, 1e-4, 3e-4, 1e-3, 3e-3)]
            + [(d, 2500.0, 1.2, 1.8e-5, G0) for d in (1e-6, 1e-5, 1e-4, 1e-3)]
            + [(d, 1.2, 1000.0, 1e-3, G0) for d in (1e-5, 1e-4, 1e-3)]
            + [(1e-3, 1000.5, 1000.0, 1e-3, G0), (1e-2, 1000.5, 1000.0, 1e-3, G0),
               (1e-4, 3000.0, 1000.0, 1e-3, 1.62)])
TAU_CASES = [(d, rp, mu) for d in (1e-6, 1e-4, 1e-2) for rp in (2650.0, 1.2)
             for mu in (1e-3, 1.8e-5)]
X_GRID = [0.0, 1e-12, 1e-6, 1e-3, 0.1, 0.49, 0.5, 0.51, 1.0, 2.0, 10.0, 50.0, 700.0]
TAUS = [1e-3, 2.5]
VELS = [(0.0, 0.1), (0.5, 0.1), (-0.2, 0.3), (1.0, 0.0)]
RZ_RE = [0.0, 1e-3, 0.1, ("pre", 0.2), 0.2, 0.5, ("pre", 1.0), 1.0, 10.0, 100.0, ("pre", 200.0),
         200.0, 300.0, ("pre", 500.0), 500.0, 1000.0, 1e5]
RZ_W = [0.0, 0.01, 0.1]
N_RE = [0.0, 1e-6, 1e-3, 0.1, 1.0, 10.0, 100.0, 1000.0, 1e5, 1e10]
PB_D = [1e-4, 1e-3, 1e-2]
PB_E = [0.36, 0.4, 0.42, 0.5, 0.9]
PB_V = [0.0, 1e-6, 1e-3, 0.1, 1.0]
PB_FLUIDS = [(1000.0, 1e-3), (1.2, 1.8e-5)]
MF_AR = [0.0, 1e-6, 1e-3, 1.0, 10.0, 100.0, 1e3, 1e4, 1e5, 1e6, 1e8, 1e10]
MF_E = [0.4, 0.45, 0.5]
MF_PHI = [1.0, 0.8, 0.6]
LAW_RE = [0.01, 1.0, 100.0, 1000.0, 1e4, 1e5]
LAW_CASES = [(1e-4, 2650.0, 1000.0, 1e-3, G0), (1e-3, 2650.0, 1000.0, 1e-3, G0),
             (3e-3, 2650.0, 1000.0, 1e-3, G0), (1e-4, 2500.0, 1.2, 1.8e-5, G0)]


@dataclass
class Fn:
    """The definition of one public function of the plan."""

    args: list[str]
    rules: list[str]
    o: Callable[..., mp.mpf]
    s: Callable[..., mp.mpf | None] | None
    x: Callable[..., float | None] | None
    m: Callable[..., np.floating]
    scale: Callable[..., mp.mpf] | None = None
    k_floor: int = K_FLOOR


def law_of(variant: str) -> tuple[str, mp.mpf | None]:
    """Return the law and the sphericity (rounded to the type) of a variant."""
    return F.split_law(variant)


def phi_float(variant: str) -> float | None:
    """Return the sphericity of a variant as a float."""
    return float(variant.split("/")[1]) if "/" in variant else None


def re_max_of(variant: str) -> float:
    """Return the upper end of the range of the law of a variant."""
    return F.RE_MAX[variant.partition("/")[0]]


def drag_fn(law: str) -> Fn:
    """Return the definition of a drag function of one law."""
    return Fn(["re"], ["gt0"], lambda _v, re: F.drag_o(law, re), lambda _v, re: F.drag_s(law, re),
              lambda _v, re: F.drag_x(law, re), lambda dt, _v, re: M.SPHERE[law](dt, re))


def shape_fn(law: str) -> Fn:
    """Return the definition of a drag function of a shape law."""
    return Fn(["re", "sphericity"], ["gt0", "unitc"],
              lambda _v, re, p: F.drag_o(law, re, p), lambda _v, re, p: F.drag_s(law, re, p),
              lambda _v, re, p: F.drag_x(law, re, p),
              lambda dt, _v, re, p: M.SHAPE[law](dt, re, p))


def fit_fn(fit: str) -> Fn:
    """Return the definition of a minimum fluidization fit."""
    return Fn(["ar"], ["ge0"], lambda _v, ar: F.fit_mf(fit, ar), lambda _v, ar: F.fit_mf_s(fit, ar),
              lambda _v, ar: F.fit_mf_x(fit, ar), lambda dt, _v, ar: M.fit_mf(dt, fit, ar))


PB_ARGS = ["diameter", "voidage", "velocity", "rho_fluid", "mu"]
PB_RULES = ["gt0", "open01", "ge0", "gt0", "gt0"]
TV_ARGS = ["diameter", "rho_particle", "rho_fluid", "mu", "g"]
FUNCS: dict[str, Fn] = {
    "particle_reynolds_number": Fn(
        ["velocity", "diameter", "rho_fluid", "mu"], ["finite", "gt0", "gt0", "gt0"],
        lambda _v, *a: F.particle_re(*a), lambda _v, *a: F.particle_re_s(*a),
        lambda _v, v, d, r, m: r * abs(v) * d / m, lambda dt, _v, *a: M.particle_re(dt, *a)),
    "packed_bed_reynolds_number": Fn(
        ["velocity", "diameter", "rho_fluid", "mu", "voidage"],
        ["finite", "gt0", "gt0", "gt0", "open01"],
        lambda _v, *a: F.packed_re(*a), lambda _v, *a: F.packed_re_s(*a),
        lambda _v, v, d, r, m, e: r * abs(v) * d / (m * (1 - e)),
        lambda dt, _v, *a: M.packed_re(dt, *a)),
    "archimedes_number": Fn(
        TV_ARGS, ["gt0"] * 5, lambda _v, *a: F.archimedes(*a), lambda _v, *a: F.archimedes_s(*a),
        lambda _v, d, rp, rf, m, g: g * d**3 * rf * abs(rp - rf) / m**2,
        lambda dt, _v, *a: M.archimedes(dt, *a)),
    **{name: drag_fn(law) for name, law in DRAG.items()},
    **{name: shape_fn(law) for name, law in SHAPE.items()},
    "terminal_reynolds_number": Fn(
        ["ar"], ["ge0"], F.terminal_re, F.terminal_re_s, F.terminal_re_x,
        lambda dt, v, ar: M.terminal_re(dt, v, re_max_of(v), ar), k_floor=K_FLOOR_SOLVER),
    "terminal_velocity": Fn(
        TV_ARGS, ["gt0"] * 5, lambda v, *a: F.terminal_v(v, None, a),
        lambda v, *a: F.terminal_v_s(v, None, a), lambda v, *a: F.terminal_v_x(v, None, a),
        lambda dt, v, *a: M.terminal_v(dt, v, re_max_of(v), a), k_floor=K_FLOOR_SOLVER),
    "stokes_terminal_velocity": Fn(
        TV_ARGS, ["gt0"] * 5, lambda _v, *a: F.stokes_v(*a), lambda _v, *a: F.stokes_v_s(*a),
        lambda _v, *a: F.stokes_v_x(*a), lambda dt, _v, *a: M.stokes_v(dt, *a)),
    "stokes_relaxation_time": Fn(
        ["diameter", "rho_particle", "mu"], ["gt0"] * 3, lambda _v, *a: F.tau_o(*a),
        lambda _v, *a: F.tau_s(*a), lambda _v, d, rp, m: rp * d * d / (18 * m),
        lambda dt, _v, *a: M.tau(dt, *a)),
    "stokes_transient_velocity": Fn(
        ["time", "tau", "v0", "v_terminal"], ["ge0", "gt0", "finite", "finite"],
        lambda _v, *a: F.tvel(*a), lambda _v, *a: F.tvel_s(*a), lambda _v, *a: F.tvel_x(*a),
        lambda dt, _v, *a: M.tvel(dt, *a), scale=lambda _v, *a: F.tvel_scale(*a)),
    "stokes_transient_distance": Fn(
        ["time", "tau", "v0", "v_terminal"], ["ge0", "gt0", "finite", "finite"],
        lambda _v, *a: F.tdist(*a), lambda _v, *a: F.tdist_s(*a), lambda _v, *a: F.tdist_x(*a),
        lambda dt, _v, *a: M.tdist(dt, *a), scale=lambda _v, *a: F.tdist_scale(*a)),
    "richardson_zaki_exponent": Fn(
        ["re", "wall_ratio"], ["ge0", "wall"], lambda _v, *a: F.rz_exponent(*a),
        lambda _v, *a: F.rz_exponent_s(*a), lambda _v, *a: F.rz_exponent_x(*a),
        lambda dt, _v, *a: M.rz(dt, *a)),
    "garside_al_dibouni_exponent": Fn(
        ["re"], ["ge0"], lambda _v, re: F.gad(re), lambda _v, re: F.gad_s(re),
        lambda _v, re: F.gad_x(re), lambda dt, _v, re: M.gad(dt, re)),
    "rowe_exponent": Fn(
        ["re"], ["ge0"], lambda _v, re: F.rowe(re), lambda _v, re: F.rowe_s(re),
        lambda _v, re: F.rowe_x(re), lambda dt, _v, re: M.rowe(dt, re)),
    "hindered_settling_velocity": Fn(
        ["v_terminal", "voidage", "n"], ["finite", "unitc", "ge0"],
        lambda _v, *a: F.hindered_v(*a), lambda _v, *a: F.hindered_v_s(*a),
        lambda _v, vt, e, n: vt * e**n, lambda dt, _v, *a: M.hindered_v(dt, *a)),
    "expanded_bed_voidage": Fn(
        ["velocity", "v_terminal", "n"], ["ge0", "gt0", "gt0"],
        lambda _v, *a: F.bed_voidage(*a), lambda _v, *a: F.bed_voidage_s(*a),
        lambda _v, u, vt, n: (u / vt) ** (1 / n), lambda dt, _v, *a: M.bed_voidage(dt, *a)),
    "ergun_pressure_gradient": Fn(
        PB_ARGS, PB_RULES, lambda _v, *a: F.ergun(*a), lambda _v, *a: F.ergun_s(*a),
        lambda _v, *a: F.ergun_x(*a), lambda dt, _v, *a: M.ergun(dt, *a)),
    "kta_pressure_gradient": Fn(
        PB_ARGS, PB_RULES, lambda _v, *a: F.kta(*a), lambda _v, *a: F.kta_s(*a),
        lambda _v, *a: F.kta_x(*a), lambda dt, _v, *a: M.kta(dt, *a)),
    "kozeny_carman_pressure_gradient": Fn(
        PB_ARGS, PB_RULES, lambda _v, *a: F.kozeny_carman(*a),
        lambda _v, *a: F.kozeny_carman_s(*a), lambda _v, *a: F.kozeny_carman_x(*a),
        lambda dt, _v, *a: M.kozeny_carman(dt, *a)),
    "ergun_superficial_velocity": Fn(
        ["diameter", "voidage", "gradient", "rho_fluid", "mu"], PB_RULES,
        lambda _v, *a: F.ergun_velocity(*a), lambda _v, *a: F.ergun_velocity_s(*a),
        lambda _v, *a: F.ergun_velocity_x(*a), lambda dt, _v, *a: M.ergun_velocity(dt, *a)),
    "ergun_minimum_fluidization_reynolds": Fn(
        ["ar", "voidage", "sphericity"], ["ge0", "open01", "unitc"],
        lambda _v, *a: F.ergun_mf(*a), lambda _v, *a: F.ergun_mf_s(*a),
        lambda _v, *a: F.ergun_mf_x(*a), lambda dt, _v, *a: M.ergun_mf(dt, *a)),
    "wen_yu_minimum_fluidization_reynolds": fit_fn("wen_yu"),
    "chitester_minimum_fluidization_reynolds": fit_fn("chitester"),
    "grace_minimum_fluidization_reynolds": fit_fn("grace"),
    "drag_coefficient": Fn(
        ["re"], ["gt0"], lambda v, re: F.drag_o(*law_of(v)[:1], re, law_of(v)[1]),
        lambda v, re: F.drag_s(law_of(v)[0], re, law_of(v)[1]),
        lambda v, re: F.drag_x(v.split("/")[0], re, phi_float(v)),
        lambda dt, v, re: M.law_fn(dt, v)(re)),
    "settling_velocity": Fn(
        TV_ARGS, ["gt0"] * 5, lambda v, *a: F.terminal_v(law_of(v)[0], law_of(v)[1], a),
        lambda v, *a: F.terminal_v_s(law_of(v)[0], law_of(v)[1], a),
        lambda v, *a: F.terminal_v_x(v.split("/")[0], phi_float(v), a),
        lambda dt, v, *a: M.terminal_v(dt, v, re_max_of(v), a), k_floor=K_FLOOR_SOLVER),
}
DEFAULTS = {"velocity": 0.1, "diameter": 1e-3, "rho_fluid": 1000.0, "mu": 1e-3, "voidage": 0.4,
            "rho_particle": 2650.0, "g": G0, "re": 10.0, "sphericity": 0.7, "ar": 100.0,
            "time": 1.0, "tau": 0.5, "v0": 0.0, "v_terminal": 0.1, "wall_ratio": 0.01,
            "n": 4.65, "gradient": 1e3}


class Typ:
    """The float type of one fixture file."""

    def __init__(self, dt: type) -> None:
        """Keep the numpy type and its limits."""
        self.dt = dt
        info = np.finfo(dt)
        self.eps = float(info.eps)
        self.max = float(info.max)
        self.tiny = float(info.tiny)
        self.name = "f32" if dt is np.float32 else "f64"

    def r(self, v: float) -> float:
        """Return v rounded to the type, as an exact float64."""
        return float(self.dt(v))


def rule_ok(rule: str, v: float) -> bool:
    """Return True when v passes the input rule."""
    if not np.isfinite(v):
        return False
    checks = {"finite": True, "ge0": v >= 0, "gt0": v > 0, "open01": 0 < v < 1,
              "unitc": 0 < v <= 1, "wall": 0 <= v < 1}
    return bool(checks[rule])


def text(v: float | None) -> str:
    """Return the shortest round-trip text of a float64, or `-`."""
    return "-" if v is None else repr(float(v))


@dataclass
class Gen:
    """The rows of one fixture file."""

    typ: Typ
    rows: list[dict[str, object]] = field(default_factory=list)
    s_diff: mp.mpf = field(default_factory=lambda: mp.mpf(0))
    counts: dict[str, int] = field(default_factory=dict)
    mirror_err: dict[tuple[str, str], float] = field(default_factory=dict)

    def bump(self, key: str) -> None:
        """Count an event for the header."""
        self.counts[key] = self.counts.get(key, 0) + 1

    def add(self, fname: str, variant: str, args: list[float], **kw: object) -> None:
        """Add one row."""
        a = [*args, *[None] * (5 - len(args))]
        self.rows.append({"function": fname, "variant": variant, "a": a,
                          "error": kw.get("error", "-"), "o": kw.get("o"),
                          "scale": kw.get("scale"), "k": kw.get("k"), "x": kw.get("x"),
                          "mono": "-"})

    def bad_rows(self, fname: str, variant: str = "-") -> None:
        """Add the InvalidInput rows: each argument in order, the others at their defaults."""
        fn = FUNCS[fname]
        defaults = [self.typ.r(DEFAULTS[a]) for a in fn.args]
        for i, (an, rule) in enumerate(zip(fn.args, fn.rules, strict=True)):
            for bv in BAD[rule]:
                a = list(defaults)
                a[i] = bv
                self.add(fname, variant, a, error=f"InvalidInput:{an}")

    def oracle(self, fname: str, variant: str, ar: list[float]) -> str | mp.mpf | None:
        """Return the oracle value or its error text; None when the row is not written."""
        try:
            o = FUNCS[fname].o(variant, *[mp.mpf(v) for v in ar])
        except F.NoValueError:
            o = "NoValue"
        except F.OutOfRangeError as e:
            o = f"OutOfRange:{e.name}"
        except F.NearBoundaryError:
            self.bump("near a range boundary (not written)")
            o = None
        return o

    def outcome(self, fname: str, variant: str, ar: list[float]) -> str | mp.mpf | None:
        """Return the error text, the oracle value, or None (no row) at rounded inputs."""
        fn = FUNCS[fname]
        for an, rule, v in zip(fn.args, fn.rules, ar, strict=True):
            if not rule_ok(rule, v):
                return f"InvalidInput:{an}"
        o = self.oracle(fname, variant, ar)
        if o is None or isinstance(o, str):
            return o
        if abs(o) > self.typ.max:
            return "NoValue"
        if o != 0 and abs(o) < self.typ.tiny:
            self.bump("below the smallest normal value (not written)")
            return None
        return o

    def row(self, fname: str, variant: str, args: list[float]) -> None:
        """Add one value or error row at the inputs rounded to the type."""
        ar = [self.typ.r(v) for v in args]
        o = self.outcome(fname, variant, ar)
        if o is None:
            return
        if isinstance(o, str):
            self.add(fname, variant, ar, error=o)
            return
        fn = FUNCS[fname]
        am = [mp.mpf(v) for v in ar]
        sc = abs(o) if fn.scale is None else fn.scale(variant, *am)
        if fn.s is not None:
            s = fn.s(variant, *am)
            if s is not None:
                d = abs(o - s) / max(abs(o), abs(sc), mp.mpf(10) ** -300)
                if d > S_TOL:
                    msg = f"{fname} {variant} {ar}: routes O and S differ: {o} {s}"
                    raise SystemExit(msg)
                self.s_diff = max(self.s_diff, d)
                self.bump("route S rows")
        dt = self.typ.dt
        with np.errstate(all="ignore"):
            mv = fn.m(dt, variant, *[dt(v) for v in ar])
        if not np.isfinite(mv):
            msg = f"{fname} {variant} {ar}: the mirror gives {mv}, the oracle {o}"
            raise SystemExit(msg)
        unit = self.typ.eps * float(sc)
        e = abs(float(mp.mpf(float(mv)) - o)) / unit if unit > 0 else float(mv != 0) * INF
        key = (fname, variant)
        self.mirror_err[key] = max(self.mirror_err.get(key, 0.0), e)
        x = None
        if fn.x is not None:
            with np.errstate(all="ignore"):
                try:
                    xv = fn.x(variant, *ar)
                except (OverflowError, ValueError, ZeroDivisionError):
                    xv = None
            if xv is not None and np.isfinite(xv) and abs(xv - float(o)) <= 1e-6 * float(sc):
                x = float(xv)
                self.bump("route X rows")
            else:
                self.bump("route X values dropped (farther than 1e-6 scale or none)")
        self.add(fname, variant, ar, o=o, scale=sc, x=x)

    def drag_rows(self) -> None:
        """Rows of the drag functions of one law and of the shape laws."""
        for fname, law in DRAG.items():
            top = F.RE_MAX[law]
            for re in RE_GRID:
                if re <= top:
                    self.row(fname, "-", [re])
            nxt = float(np.nextafter(self.typ.dt(top), self.typ.dt(INF)))
            self.row(fname, "-", [nxt])
            self.row(fname, "-", [2 * top])
            self.bad_rows(fname)
        for fname, law in SHAPE.items():
            top = F.RE_MAX[law]
            for p in PHI:
                for re in SHAPE_RE:
                    if re <= top:
                        self.row(fname, "-", [re, p])
            low = float(np.nextafter(self.typ.dt(F.SPHERICITY_MIN[law]), self.typ.dt(0)))
            self.row(fname, "-", [10.0, low])
            self.row(fname, "-", [2 * top, 0.7])
            self.bad_rows(fname)

    def terminal_rows(self) -> None:
        """Rows of the terminal velocity functions."""
        for law in SEED_LAWS:
            for ar in AR_GRID:
                self.row("terminal_reynolds_number", law, [ar])
            for case in TV_CASES:
                self.row("terminal_velocity", law, list(case))
        self.bad_rows("terminal_reynolds_number", "schiller_naumann")
        self.bad_rows("terminal_velocity", "schiller_naumann")
        for case in TV_CASES:
            self.row("stokes_terminal_velocity", "-", list(case))
        self.bad_rows("stokes_terminal_velocity")

    def transient_rows(self) -> None:
        """Rows of the transient settling functions."""
        for case in TAU_CASES:
            self.row("stokes_relaxation_time", "-", list(case))
        self.bad_rows("stokes_relaxation_time")
        for fname in ["stokes_transient_velocity", "stokes_transient_distance"]:
            for tau in TAUS:
                for v0, vt in VELS:
                    for x in X_GRID:
                        self.row(fname, "-", [self.typ.r(x * self.typ.r(tau)), tau, v0, vt])
            self.bad_rows(fname)

    def hindered_rows(self) -> None:
        """Rows of the hindered settling functions."""
        dt = self.typ.dt
        for w in RZ_W:
            for re in RZ_RE:
                v = float(np.nextafter(dt(re[1]), dt(0))) if isinstance(re, tuple) else re
                self.row("richardson_zaki_exponent", "-", [v, w])
        self.bad_rows("richardson_zaki_exponent")
        for fname in ["garside_al_dibouni_exponent", "rowe_exponent"]:
            for re in N_RE:
                self.row(fname, "-", [re])
            self.bad_rows(fname)
        self.velocity_rows()

    def velocity_rows(self) -> None:
        """Rows of the hindered velocity and of the bed voidage."""
        for vt in [0.01, -0.02]:
            for n in [0.0, 2.39, 4.65, 5.1]:
                for e in [1e-3, 0.4, 0.6, 0.9, 1.0]:
                    self.row("hindered_settling_velocity", "-", [vt, e, n])
        self.bad_rows("hindered_settling_velocity")
        for vt in [0.01, 2.0]:
            for n in [2.39, 4.65]:
                targets = [0.0] + [float(self.typ.r(vt) * self.typ.r(e) ** self.typ.r(n))
                                   for e in [1e-3, 0.4, 0.6, 0.9, 1.0]]
                for u in [*targets, vt * 1.001]:
                    self.row("expanded_bed_voidage", "-", [u, vt, n])
        self.bad_rows("expanded_bed_voidage")

    def bed_rows(self) -> None:
        """Rows of the packed bed and minimum fluidization functions."""
        for fname in ["ergun_pressure_gradient", "kta_pressure_gradient",
                      "kozeny_carman_pressure_gradient"]:
            for rho, mu in PB_FLUIDS:
                for d in PB_D:
                    for e in PB_E:
                        for v in PB_V:
                            self.row(fname, "-", [d, e, v, rho, mu])
            self.bad_rows(fname)
        self.inverse_bed_rows()
        self.fluidization_rows()

    def inverse_bed_rows(self) -> None:
        """Rows of the Ergun superficial velocity."""
        r = self.typ.r
        for rho, mu in PB_FLUIDS:
            for d in PB_D:
                for e in PB_E:
                    for v in PB_V:
                        am = [mp.mpf(r(z)) for z in (d, e, v, rho, mu)]
                        grad = float(F.ergun(*am))
                        self.row("ergun_superficial_velocity", "-", [d, e, grad, rho, mu])
        self.bad_rows("ergun_superficial_velocity")

    def fluidization_rows(self) -> None:
        """Rows of the minimum fluidization functions."""
        for e in MF_E:
            for p in MF_PHI:
                for ar in MF_AR:
                    self.row("ergun_minimum_fluidization_reynolds", "-", [ar, e, p])
        self.bad_rows("ergun_minimum_fluidization_reynolds")
        for fit in ["wen_yu", "chitester", "grace"]:
            fname = f"{fit}_minimum_fluidization_reynolds"
            for ar in MF_AR:
                self.row(fname, "-", [ar])
            self.bad_rows(fname)

    def law_rows(self) -> None:
        """Rows of the drag law dispatch."""
        for law in ALL_LAWS:
            for re in LAW_RE:
                self.row("drag_coefficient", law, [re])
            for case in LAW_CASES:
                self.row("settling_velocity", law, list(case))
        self.bad_rows("drag_coefficient", "cheng")
        self.bad_rows("settling_velocity", "cheng")

    def run(self) -> None:
        """Make every row, then the tolerance factors and the monotone groups."""
        for fname in ["particle_reynolds_number", "packed_bed_reynolds_number"]:
            for rho, mu in PB_FLUIDS:
                for d in PB_D:
                    for v in [-0.5, *PB_V]:
                        extra = [0.4] if fname == "packed_bed_reynolds_number" else []
                        self.row(fname, "-", [v, d, rho, mu, *extra])
            extra = [0.5] if "packed" in fname else []
            self.row(fname, "-", [3e38, 1e30, 1e10, 1e-30, *extra])
            self.bad_rows(fname)
        hard = [(1e-6, 1.0 + 2.0**-20, 1.0, 1e-3, G0), (5.0, 3000.0, 1e3, 1e-6, G0)]
        for case in [*TV_CASES, *hard]:
            self.row("archimedes_number", "-", list(case))
        self.bad_rows("archimedes_number")
        self.drag_rows()
        self.terminal_rows()
        self.transient_rows()
        self.hindered_rows()
        self.bed_rows()
        self.law_rows()
        self.finish()

    def finish(self) -> None:
        """Set k from the mirror errors and mark the monotone groups (route P)."""
        self.set_k()
        self.set_mono()

    def set_k(self) -> None:
        """Set k of each value row from the mirror errors."""
        for row in self.rows:
            if row["o"] is not None:
                fn = FUNCS[str(row["function"])]
                e = self.mirror_err[(str(row["function"]), str(row["variant"]))]
                k = fn.k_floor
                while k < 4 * e:
                    k *= 2
                row["k"] = k

    def set_mono(self) -> None:
        """Mark the monotone groups (route P)."""
        groups: dict[tuple[object, ...], list[dict[str, object]]] = {}
        for row in self.rows:
            if row["o"] is not None:
                a = row["a"]
                key = (row["function"], row["variant"], *[text(z) for z in a[1:]])
                groups.setdefault(key, []).append(row)
        for rs in groups.values():
            vals = [r["o"] for r in rs]
            if len(vals) < 3 or vals[-1] == vals[0]:
                continue
            if all(b >= a for a, b in itertools.pairwise(vals)):
                tag = "up"
            elif all(b <= a for a, b in itertools.pairwise(vals)):
                tag = "down"
            else:
                continue
            for r in rs:
                r["mono"] = tag
                self.bump(f"mono {tag} rows")


def versions() -> str:
    """Return the versions of the tools of the oracle."""
    return (f"python {platform.python_version()}, mpmath {mp.__version__}, numpy {np.__version__}, "
            f"scipy {scipy.__version__}, fluids {fluids.__version__}")


def write(gen: Gen, path: pathlib.Path, date: str) -> int:
    """Write one fixture file; return its number of data rows."""
    worst: dict[str, float] = {}
    for (name, _), e in gen.mirror_err.items():
        worst[name] = max(worst.get(name, 0.0), e)
    lines = [
        f"# generator: tools/oracle/gen_fixtures.py {VERSION}; {versions()}; date {date}",
        f"# type: {gen.typ.name}; eps = {gen.typ.eps!r}; mpmath at {mp.mp.dps} digits",
        ("# Route O: |y - o| <= k * eps * scale (o: the oracle at the inputs of the row, which"
         " are values of the type; a row with scale 0 must give exactly o)."),
        ("# Route X: |y - x| <= k * eps * scale + |x - o| where x is given (fluids where it has"
         " the relation, else numpy or scipy float64)."),
        ("# Route P: column mono: up or down over the rows of one function, variant and a2..a5"
         " in file order; a step against it may be at most 2 * k * eps * scale (the larger"
         " bound)."),
        ("# Column error: InvalidInput:<argument>, OutOfRange:<argument> or NoValue; o, scale"
         " and k are - there."),
        f"# Routes O and S agree to {mp.nstr(gen.s_diff, 3)} relative (limit {mp.nstr(S_TOL, 3)}).",
        ("# k = the smallest power of two at least 4 times the largest mirror error, at least"
         f" {K_FLOOR} ({K_FLOOR_SOLVER} for the terminal velocity solvers)."),
        "# Counts: " + "; ".join(f"{k} {v}" for k, v in sorted(gen.counts.items())),
        ("# Largest mirror error in units of eps * scale: "
         + ", ".join(f"{k} {v:.3g}" for k, v in sorted(worst.items()))),
        "\t".join(COLUMNS),
    ]
    for row in gen.rows:
        a = row["a"]
        o = row["o"]
        fields = [row["function"], row["variant"], *[text(z) for z in a], row["error"],
                  "-" if o is None else text(float(o)),
                  "-" if o is None else mp.nstr(o, 40, strip_zeros=False),
                  "-" if o is None else text(float(row["scale"])),
                  "-" if row["k"] is None else str(row["k"]), text(row["x"]), row["mono"]]
        lines.append("\t".join(str(f) for f in fields))
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return len(gen.rows)


def main() -> None:
    """Write both fixture files and the MANIFEST."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    FIX.mkdir(parents=True, exist_ok=True)
    counts = {}
    for dt, name in [(np.float64, "values.tsv"), (np.float32, "values_f32.tsv")]:
        typ = Typ(dt)
        F.CFG["round"] = typ.r
        gen = Gen(typ)
        gen.run()
        counts[name] = write(gen, FIX / name, args.date)
        print(f"{name}: {counts[name]} rows; S diff {mp.nstr(gen.s_diff, 3)}; {gen.counts}")
    manifest = ["# sha256  rows  path (tools/check_fixtures.py checks this file)"]
    for rel in ["tests/fixtures/values.tsv", "tests/fixtures/values_f32.tsv",
                "tools/oracle/formulas.py", "tools/oracle/mirror.py",
                "tools/oracle/gen_fixtures.py"]:
        data = (ROOT / rel).read_bytes()
        rows = counts.get(rel.rsplit("/", 1)[-1], 0)
        manifest.append(f"{hashlib.sha256(data).hexdigest()} {rows} {rel}")
    (FIX / "MANIFEST").write_text("\n".join(manifest) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
