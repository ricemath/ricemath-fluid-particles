"""Writes docs/uncertainty-scope.md: the scope table and the seam table for uncertain numbers.

Run from the repository root: python3 -I tools/oracle/gen_uncertainty_scope.py
Needs mpmath (50 digits). It reads src/ for the public functions, the limits and the seam lines.
It does not call the crate.
"""
import glob
import re
from mpmath import mp, mpf, diff, exp, findroot, sqrt

mp.dps = 50
SIGMA = mpf("0.01")  # typical relative standard deviation of an input
RULE = mpf("0.01")   # corner when the step is at most 1 % of the std_dev of the result

OUT = {
    "batch_kernel": "helper: returns a text, not a number",
    "stokes_drag_coefficient_batch": "batch function (slices and SIMD)",
    "oseen_drag_coefficient_batch": "batch function (slices and SIMD)",
    "rouse_drag_coefficient_batch": "batch function (slices and SIMD)",
    "terminal_reynolds_number": "takes a callback (the drag law)",
    "terminal_velocity": "takes a callback (the drag law)",
    "basset_history_force": "takes an array (the velocity history)",
    "particle_trajectory_step": "takes an array (the state) and a callback",
    "drag_coefficient": "takes a DragLaw choice, not only real numbers; the law functions carry the seams",
    "settling_velocity": "takes a DragLaw choice and solves by iteration; the law functions carry the seams",
}


def src_fns():
    found = []
    for path in sorted(glob.glob("src/*.rs")):
        lines = open(path).read().split("\n")
        for i, line in enumerate(lines):
            m = re.match(r"pub (?:const )?fn (\w+)", line)
            if m:
                doc = []
                j = i - 1
                while j >= 0 and lines[j].startswith(("///", "#[")):
                    doc.append(lines[j])
                    j -= 1
                found.append((path, i + 1, m.group(1), "\n".join(reversed(doc))))
    return found


def limits(doc):
    for text in doc.split("\n"):
        if "Input" in text and "`" in text:
            t = text.lstrip("/ ").strip()
            return t.replace("|", "/")
    return "finite real inputs; see the Errors section of the rustdoc for the range checks"


def line_of(path, pattern):
    for n, text in enumerate(open(path).read().split("\n"), 1):
        if pattern in text:
            return n
    raise SystemExit("pattern not found: " + pattern)


def verdict(step, slope_l, slope_r, x):
    sd = max(abs(slope_l), abs(slope_r)) * SIGMA * x
    ok = abs(step) <= RULE * sd
    return ("corner" if ok else "jump"), sd


def fmt(v):
    return mp.nstr(v, 6)


def rz_rows():
    rows = []
    seams = [(mpf("0.2"), "re < T::from_f64(0.2)"), (mpf(1), "re < T::from_f64(1.0)"), (mpf(200), "re < T::from_f64(200.0)"), (mpf(500), "re < T::from_f64(500.0)")]

    def n(re, w):
        if re < mpf("0.2"):
            return mpf("4.65") + mpf("19.5") * w
        if re < 1:
            return (mpf("4.35") + mpf("17.5") * w) * re ** mpf("-0.03")
        if re < 200:
            return (mpf("4.45") + mpf("18") * w) * re ** mpf("-0.1")
        if re < 500:
            return mpf("4.45") * re ** mpf("-0.1")
        return mpf("2.39")

    for x, pat in seams:
        line = line_of("src/hindered.rs", pat)
        for w in (mpf(0), mpf("0.1")):
            eps = mpf(10) ** -30
            left = lambda r: n(r, w)  # noqa: E731
            sl = diff(left, x - mpf(10) ** -10) if x < 500 or True else 0
            sr = diff(lambda r: n(r, w), x + mpf(10) ** -10)
            step = n(x + eps, w) - n(x - eps, w)
            res, sd = verdict(step, sl, sr, x)
            rows.append(("richardson_zaki_exponent", f"src/hindered.rs:{line}", f"re = {fmt(x)}, wall_ratio = {fmt(w)}",
                         step, sl, sr, res, sd))
    return rows


def tomiyama_rows():
    rows = []
    c = mpf
    for name, lead, cap, fn_pat in (("bubble_drag_coefficient_tomiyama_clean", 16, 48, "Some(48.0)"),
                                    ("bubble_drag_coefficient_tomiyama_contaminated", 24, None, "tomiyama(re, eotvos, 24.0")):
        line = line_of("src/fluid_particle.rs", "viscous.max(")
        for eo in (c(1), c(10)):
            floor = c(8) / 3 * eo / (eo + 4)

            def cd(re, eo=eo, lead=lead, cap=cap, floor=floor):
                v = c(lead) / re * (1 + c("0.15") * re ** c("0.687"))
                if cap is not None:
                    v = min(v, c(cap) / re)
                return max(v, floor)

            crossings = []
            if cap is not None:
                crossings.append(((c(2) / c("0.15")) ** (1 / c("0.687")), "cap: min(...) switches at 16/Re (1 + 0.15 Re^0.687) = 48/Re"))
            # floor crossing: the decreasing branch meets the floor
            for lo, hi in ((c("0.5"), c(1e9)),):
                g = lambda r: (cd(r) - floor)  # noqa: E731
            base = lambda r: (min(c(lead) / r * (1 + c("0.15") * r ** c("0.687")), c(cap) / r) if cap is not None else c(lead) / r * (1 + c("0.15") * r ** c("0.687")))  # noqa: E731
            # the viscous branch falls with re at small re and may rise later; take the first crossing above re = 1
            r0 = findroot(lambda r: base(r) - floor, c(100)) if floor > 0 else None
            if r0 is not None and r0 > 0:
                crossings.append((r0, "floor: max(...) switches at the bubble floor 8/3 Eo/(Eo + 4)"))
            for x, why in crossings:
                eps = c(10) ** -30
                step = cd(x + eps) - cd(x - eps)
                sl = diff(cd, x - c(10) ** -12)
                sr = diff(cd, x + c(10) ** -12)
                res, sd = verdict(step, sl, sr, x)
                rows.append((name, f"src/fluid_particle.rs:{line}", f"Eo = {fmt(eo)}, re = {fmt(x)} ({why})", step, sl, sr, res, sd))
    return rows


def grace_rows():
    c = mpf
    rho_p, rho_f, mu, st, g = c("1.2"), c(1000), c("0.001"), c("0.072"), c("9.81")

    def v(d, branch):
        eo = g * (rho_f - rho_p) * d * d / st
        mo = g * (rho_f - rho_p) / st * (mu / st) ** 2 * (mu / rho_f) ** 2
        grp = mo ** c("-0.149")
        h = c(4) / 3 * eo * grp * (mu / c("0.0009")) ** c("-0.14")
        j = c("0.94") * h ** c("0.757") if branch == 0 else c("3.42") * h ** c("0.441")
        return mu / rho_f / d * grp * (j - c("0.857")), h

    d0 = findroot(lambda d: v(d, 0)[1] - c("59.3"), c("0.003"))
    step = v(d0, 1)[0] - v(d0, 0)[0]
    sl = diff(lambda d: v(d, 0)[0], d0)
    sr = diff(lambda d: v(d, 1)[0], d0)
    res, sd = verdict(step, sl, sr, d0)
    line = line_of("src/fluid_particle.rs", "if h <= c(59.3)")
    return [("grace_terminal_velocity", f"src/fluid_particle.rs:{line}",
             f"H = 59.3 (J changes from 0.94 H^0.757 to 3.42 H^0.441); air bubble in water, d = {fmt(d0)} m",
             step, sl, sr, res, sd)]


def transient_rows():
    c = mpf
    x = c("0.5")
    series = lambda x: x * x / 2 - x**3 / 6 + sum((-1) ** (k + 1) * x**k / mp.factorial(k) for k in range(4, 60))  # noqa: E731
    closed = lambda x: x - (1 - exp(-x))  # noqa: E731
    step = closed(x) - series(x)
    sl = diff(series, x)
    sr = diff(closed, x)
    res, sd = verdict(step, sl, sr, x)
    line = line_of("src/transient.rs", "if x < T::HALF")
    return [("stokes_transient_distance", f"src/transient.rs:{line}",
             "time / tau = 0.5 (series below, closed form above; the same function, per unit v_terminal tau)",
             step, sl, sr, res, sd)]


def main():
    fns = src_fns()
    out = []
    w = out.append
    w("# Uncertain numbers: scope of the public functions\n")
    w("Generated by `python3 -I tools/oracle/gen_uncertainty_scope.py` (mpmath, 50 digits). Do not edit by hand.\n")
    w("In scope: a function that takes real numbers (f64 or f32) and returns a number. A small record of numbers")
    w("would also count; no public function returns one today. Not in scope: exact and integer functions (this")
    w("crate has none), functions that take arrays or callbacks, batch and SIMD functions, and helpers.\n")
    w("## Table of the public functions\n")
    w("| Function | Module | Scope | Input limits or reason |")
    w("| --- | --- | --- | --- |")
    for path, _line, name, doc in fns:
        mod = path[4:-3]
        if name in OUT:
            w(f"| `{name}` | {mod} | not in scope | {OUT[name]} |")
        else:
            w(f"| `{name}` | {mod} | in scope | {limits(doc)} |")
    w("")
    w("## Seams of the functions in scope\n")
    w("A seam is a place where the formula, a table row, a clamp or a regime changes. Each seam below was read")
    w("from `src/` (file and line). The step is the value on the right minus the value on the left, and the")
    w("slopes are the derivatives of the result with respect to the quantity that moves on each side; both are")
    w("calculated with mpmath at 50 digits from the formula of the source, not by the crate.\n")
    w("Rule: the result is a corner when the step is at most 1 % of the std_dev that the caller can expect, and")
    w("a jump otherwise. Typical std_dev: 1 % of the value of the moving input at the seam, times the larger")
    w("absolute slope (column std_dev). A corner is continuous: propagate with the slope of the side of the")
    w("mean. A jump needs a rule for the mean on the seam (see the next task).\n")
    w("| Function | Source | Seam | Step | Slope left | Slope right | std_dev (typical) | Result |")
    w("| --- | --- | --- | --- | --- | --- | --- | --- |")
    for r in rz_rows() + tomiyama_rows() + grace_rows() + transient_rows():
        name, src, seam, step, sl, sr, res, sd = r
        w(f"| `{name}` | `{src}` | {seam} | {fmt(step)} | {fmt(sl)} | {fmt(sr)} | {fmt(sd)} | {res} |")
    w("")
    w("Range limits (an error above or below a stated value, such as `STOKES_RE_MAX`) are not seams: the")
    w("function returns an error there and no value. A function of the first table that is not in the seam")
    w("table has one formula over its whole range; its limits are in the first table.\n")
    w("Not seams, listed so that they are not mistaken for one: the minimum and maximum scaling in")
    w("`almedeij_drag_coefficient` (a guard against overflow; the value is the same), and the bisection of")
    w("`wen_yu_voidage_inertial` and `wen_yu_voidage_viscous` (a solver, with no change of formula).")
    open("docs/uncertainty-scope.md", "w").write("\n".join(out) + "\n")


main()
