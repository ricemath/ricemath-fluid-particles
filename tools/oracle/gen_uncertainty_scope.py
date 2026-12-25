"""Write docs/uncertainty-scope.md: the scope table and the seam table for uncertain numbers.

Run from the repository root: python3 -I tools/oracle/gen_uncertainty_scope.py
It needs mpmath (50 digits). It reads src/ for the public functions, the limits and the seam
lines. It does not call the crate.
"""

import re
from collections.abc import Callable
from pathlib import Path

from mpmath import diff, exp, factorial, mp, mpf

mp.dps = 50
SIGMA = mpf("0.01")  # typical relative standard deviation of an input
RULE = mpf("0.01")  # corner when the step is at most 1 % of the std_dev of the result
OUT_FILE = Path("docs/uncertainty-scope.md")
Row = tuple[str, str, str, mpf, mpf, mpf, str, mpf]
Fn = Callable[[mpf], mpf]

OUT = {
    "batch_kernel": "helper: returns a text, not a number",
    "stokes_drag_coefficient_batch": "batch function (slices and SIMD)",
    "oseen_drag_coefficient_batch": "batch function (slices and SIMD)",
    "rouse_drag_coefficient_batch": "batch function (slices and SIMD)",
    "terminal_reynolds_number": "takes a callback (the drag law)",
    "terminal_velocity": "takes a callback (the drag law)",
    "basset_history_force": "takes an array (the velocity history)",
    "particle_trajectory_step": "takes an array (the state) and a callback",
    "drag_coefficient": "takes a DragLaw choice, not only real numbers; the law functions carry"
    " the seams",
    "settling_velocity": "takes a DragLaw choice and solves by iteration; the law functions carry"
    " the seams",
}


def src_fns() -> list[tuple[str, str, str]]:
    """Return (path, name, doc) of each public function at the top level of a src/ file."""
    found = []
    for path in sorted(Path("src").glob("*.rs")):
        lines = path.read_text().split("\n")
        for i, line in enumerate(lines):
            m = re.match(r"pub (?:const )?fn (\w+)", line)
            if m:
                doc = []
                j = i - 1
                while j >= 0 and lines[j].startswith(("///", "#[")):
                    doc.append(lines[j])
                    j -= 1
                found.append((str(path), m.group(1), "\n".join(reversed(doc))))
    return found


def limits(doc: str) -> str:
    """Return the input-limit sentence of a doc comment, or a pointer to the rustdoc."""
    for text in doc.split("\n"):
        if re.search(r"\bInputs?:", text) and "`" in text:
            return text.lstrip("/ ").strip().replace("|", "/")
    return "finite real inputs; the Errors section of the rustdoc lists the range checks"


def line_of(path: str, pattern: str) -> int:
    """Return the line number of the first line of a file that contains the pattern."""
    for n, text in enumerate(Path(path).read_text().split("\n"), 1):
        if pattern in text:
            return n
    msg = "pattern not found: " + pattern
    raise SystemExit(msg)


def verdict(step: mpf, slope_l: mpf, slope_r: mpf, x: mpf) -> tuple[str, mpf]:
    """Apply the rule: corner when the step is at most 1 % of the typical std_dev."""
    sd = max(abs(slope_l), abs(slope_r)) * SIGMA * x
    return ("corner" if abs(step) <= RULE * sd else "jump"), sd


def fmt(v: mpf) -> str:
    """Format a number with six digits."""
    return mp.nstr(v, 6)


def seam_row(label: tuple[str, str, str], left: Fn, right: Fn, x: mpf) -> Row:
    """Make a seam row: step and slopes of the two sides at x, then the verdict."""
    eps = mpf(10) ** -30
    step = right(x + eps) - left(x - eps)
    sl = diff(left, x - mpf(10) ** -12)
    sr = diff(right, x + mpf(10) ** -12)
    res, sd = verdict(step, sl, sr, x)
    return (*label, step, sl, sr, res, sd)


def rz_value(re: mpf, w: mpf) -> mpf:
    """Return the Richardson-Zaki exponent of src/hindered.rs, from its formulas."""
    if re < mpf("0.2"):
        return mpf("4.65") + mpf("19.5") * w
    if re < 1:
        return (mpf("4.35") + mpf("17.5") * w) * re ** mpf("-0.03")
    if re < 200:
        return (mpf("4.45") + mpf("18") * w) * re ** mpf("-0.1")
    if re < 500:
        return mpf("4.45") * re ** mpf("-0.1")
    return mpf("2.39")


def rz_rows() -> list[Row]:
    """Return the four seams of richardson_zaki_exponent, at two wall ratios."""
    rows = []
    for x, pat in (
        (mpf("0.2"), "re < T::from_f64(0.2)"),
        (mpf(1), "re < T::from_f64(1.0)"),
        (mpf(200), "re < T::from_f64(200.0)"),
        (mpf(500), "re < T::from_f64(500.0)"),
    ):
        line = line_of("src/hindered.rs", pat)
        for w in (mpf(0), mpf("0.1")):
            # The sides are the same formula; the point x itself moves to the right side.
            def one(re: mpf, w: mpf = w) -> mpf:
                return rz_value(re, w)

            rows.append(
                seam_row(
                    (
                        "richardson_zaki_exponent",
                        f"src/hindered.rs:{line}",
                        f"re = {fmt(x)}, wall_ratio = {fmt(w)}",
                    ),
                    one,
                    one,
                    x,
                ),
            )
    return rows


def bisect(f: Fn, lo: mpf, hi: mpf) -> mpf:
    """Return the root of f in [lo, hi], where f changes sign."""
    flo = f(lo)
    for _ in range(300):
        mid = (lo + hi) / 2
        if (f(mid) > 0) == (flo > 0):
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2


def tomiyama_rows() -> list[Row]:
    """Return the min and max seams of the two Tomiyama bubble drag functions."""
    rows = []
    line = line_of("src/fluid_particle.rs", "viscous.max(")
    for name, lead, cap in (
        ("bubble_drag_coefficient_tomiyama_clean", 16, 48),
        ("bubble_drag_coefficient_tomiyama_contaminated", 24, None),
    ):
        for eo in (mpf(1), mpf(10)):
            floor = mpf(8) / 3 * eo / (eo + 4)

            def viscous(re: mpf, lead: int = lead, cap: int | None = cap) -> mpf:
                v = mpf(lead) / re * (1 + mpf("0.15") * re ** mpf("0.687"))
                return v if cap is None else min(v, mpf(cap) / re)

            def cd(re: mpf, floor: mpf = floor, viscous: Fn = viscous) -> mpf:
                return max(viscous(re), floor)

            crossings = []
            if cap is not None:
                crossings.append(
                    (
                        (2 / mpf("0.15")) ** (1 / mpf("0.687")),
                        "cap: min(...) switches at 16/Re (1 + 0.15 Re^0.687) = 48/Re",
                    ),
                )
            # The viscous branch falls with re, so it meets the floor once.
            r0 = bisect(lambda r, f=floor, v=viscous: v(r) - f, mpf(1), mpf(10) ** 12)
            crossings.append((r0, "floor: max(...) switches at the floor 8/3 Eo/(Eo + 4)"))
            for x, why in crossings:
                if viscous(x) < floor:
                    continue  # the floor is already above this crossing: no seam here
                text = f"Eo = {fmt(eo)}, re = {fmt(x)} ({why})"
                rows.append(
                    seam_row((name, f"src/fluid_particle.rs:{line}", text), cd, cd, x),
                )
    return rows


def grace_rows() -> list[Row]:
    """Return the seam of grace_terminal_velocity where J changes from one fit to the other."""
    rho_p, rho_f, mu, st, g = (
        mpf("1.2"),
        mpf(1000),
        mpf("0.001"),
        mpf("0.072"),
        mpf("9.81"),
    )

    def h_of(d: mpf) -> mpf:
        eo = g * (rho_f - rho_p) * d * d / st
        mo = g * (rho_f - rho_p) / st * (mu / st) ** 2 * (mu / rho_f) ** 2
        return mpf(4) / 3 * eo * mo ** mpf("-0.149") * (mu / mpf("0.0009")) ** mpf("-0.14")

    def v(d: mpf, branch: int) -> mpf:
        mo = g * (rho_f - rho_p) / st * (mu / st) ** 2 * (mu / rho_f) ** 2
        h = h_of(d)
        j = mpf("0.94") * h ** mpf("0.757") if branch == 0 else mpf("3.42") * h ** mpf("0.441")
        return mu / rho_f / d * mo ** mpf("-0.149") * (j - mpf("0.857"))

    d0 = bisect(lambda d: h_of(d) - mpf("59.3"), mpf("0.001"), mpf("0.01"))
    line = line_of("src/fluid_particle.rs", "if h <= c(59.3)")
    text = (
        "H = 59.3 (J changes from 0.94 H^0.757 to 3.42 H^0.441); air bubble in water,"
        f" d = {fmt(d0)} m"
    )
    return [
        seam_row(
            ("grace_terminal_velocity", f"src/fluid_particle.rs:{line}", text),
            lambda d: v(d, 0),
            lambda d: v(d, 1),
            d0,
        ),
    ]


def transient_rows() -> list[Row]:
    """Return the seam of stokes_transient_distance between its series and its closed form."""

    def series(x: mpf) -> mpf:
        return sum((-1) ** k * x**k / factorial(k) for k in range(2, 80))

    def closed(x: mpf) -> mpf:
        return x - (1 - exp(-x))

    line = line_of("src/transient.rs", "if x < T::HALF")
    text = "time / tau = 0.5 (series below, closed form above: one function, per v_terminal tau)"
    return [
        seam_row(
            ("stokes_transient_distance", f"src/transient.rs:{line}", text),
            series,
            closed,
            mpf("0.5"),
        ),
    ]


HEAD = """# Uncertain numbers: scope of the public functions

Generated by `python3 -I tools/oracle/gen_uncertainty_scope.py` (mpmath, 50 digits). Do not edit
by hand.

In scope: a function that takes real numbers (f64 or f32) and returns a number. A small record of
numbers would also count; no public function returns one today. Not in scope: exact and integer
functions (this crate has none), functions that take arrays or callbacks, batch and SIMD
functions, and helpers.

## Table of the public functions

| Function | Module | Scope | Input limits or reason |
| --- | --- | --- | --- |"""

SEAM_INTRO = """
## Seams of the functions in scope

A seam is a place where the formula, a table row, a clamp or a regime changes. Each seam below was
read from the source folder (file and line). The step is the value on the right minus the
value on the left.
The slopes are the derivatives of the result with respect to the input that moves, on each side.
Both are calculated with mpmath at 50 digits from the formula of the source, not by the crate.

Rule: the result is a corner when the step is at most 1 % of the std_dev that the caller can
expect, and a jump otherwise. Typical std_dev: the larger absolute slope times 1 % of the value of
the moving input at the seam (column std_dev). For a corner, compare the full gradients of
all adjacent sides using the input covariance, choose the largest standard deviation u, and
report u + abs(step), scaling that full gradient by (u + abs(step))/u when u is nonzero.
A jump makes the affected output unavailable.

| Function | Source | Seam | Step | Slope left | Slope right | std_dev (typical) | Result |
| --- | --- | --- | --- | --- | --- | --- | --- |"""

TAIL = """
Range limits (an error above or below a stated value, such as `STOKES_RE_MAX`) are not seams: the
function returns an error there and no value. A function of the first table that is not in the
seam table has one formula over its whole range; its limits are in the first table.

No-slope point in this part: `eotvos_number` uses the absolute density difference.
At `rho_particle = rho_fluid` there is no single derivative in either density. The
`_propagate` form is unavailable there even for exact inputs; `_u` ignores exact-input
slopes. With uncertain densities, a difference within two standard deviations of zero
is unavailable. The standard deviation of the difference includes their correlation.
The fifteen drag functions in part 1 have no formula corners or jumps.

Not seams, listed so that they are not mistaken for one: the minimum and maximum scaling in
`almedeij_drag_coefficient` (a guard against overflow; the value is the same), and the bisection
of `wen_yu_voidage_inertial` and `wen_yu_voidage_viscous` (a solver, with no change of formula).

Go: every function of the first table has a `U` and a `Propagate` form in `go/`; the table of
`docs/go.md` lists them. `tests/go_uncertain_coverage.rs`, run by the gate, reads the C header and
fails when a function with a `_u` or `_propagate` form has none in `go/`. Its list of functions
without a Go form is empty.
"""


def main() -> None:
    """Write the document."""
    out = [HEAD]
    for path, name, doc in src_fns():
        mod = path[4:-3]
        if name.endswith(("_u", "_propagate")):
            out.append(
                f"| `{name}` | {mod} | not in scope | "
                "uncertainty companion, not a plain function |",
            )
        elif name in OUT:
            out.append(f"| `{name}` | {mod} | not in scope | {OUT[name]} |")
        else:
            out.append(f"| `{name}` | {mod} | in scope | {limits(doc)} |")
    out.append(SEAM_INTRO)
    for name, src, seam, step, sl, sr, res, sd in (
        rz_rows() + tomiyama_rows() + grace_rows() + transient_rows()
    ):
        out.append(
            f"| `{name}` | `{src}` | {seam} | {fmt(step)} | {fmt(sl)} | {fmt(sr)} | {fmt(sd)} |"
            f" {res} |",
        )
    out.append(TAIL)
    OUT_FILE.write_text("\n".join(out))


main()
