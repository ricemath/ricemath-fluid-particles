"""Generate tests/data/x34.tsv: references for the X34 functions (mpmath at 70 digits).

The formulas are written here again from the published forms; no crate code is called. The
Basset integral is done by numerical quadrature (not the closed form of the crate) and the
nonlinear trajectory by scipy solve_ivp. Columns: function, arguments, then reference values.
Run: python3 -I tools/oracle/gen_x34.py
"""

from collections.abc import Callable
from importlib import import_module
from pathlib import Path

mp = import_module("mpmath")
integrate = import_module("scipy.integrate")
mp.mp.dps = 70
F = mp.mpf


def x_amu(n: F) -> F:
    """Acharya, Mashelkar and Ulbrecht drag correction factor."""
    top = 33 * n**5 - 63 * n**4 - 11 * n**3 + 97 * n**2 + 16 * n
    return mp.power(3, 3 * (n - 1) / 2) * top / (4 * n**2 * (n + 1) * (n + 2) * (2 * n + 1))


def x_kmy(n: F) -> F:
    """Kawase and Moo-Young drag correction factor."""
    top = -22 * n**2 + 29 * n + 2
    return mp.power(3, 3 * (n - 1) / 2) * top / (n * (n + 2) * (2 * n + 1))


def pl_speed(x: Callable[[F], F], args: list[F]) -> F:
    """Creeping terminal speed: root of the force balance."""
    d, rp, rf, k, n, g = args
    return mp.power(g * (rp - rf) * d ** (n + 1) / (18 * k * x(n)), 1 / n)


def tomiyama(re: F, eo: F, lead: int, cap: int | None) -> F:
    """Tomiyama drag coefficient; cap is None for a contaminated system."""
    viscous = F(lead) / re * (1 + F("0.15") * re ** F("0.687"))
    if cap is not None:
        viscous = min(viscous, F(cap) / re)
    return max(viscous, F(8) / 3 * eo / (eo + 4))


def grace(args: list[F]) -> F:
    """Grace correlation for the terminal speed of a bubble or drop."""
    d, rp, rf, mu, sigma, g = args
    drho = abs(rp - rf)
    mo = g * mu**4 * drho / (rf**2 * sigma**3)
    eo = g * drho * d**2 / sigma
    h = F(4) / 3 * eo * mo ** F("-0.149") * (mu / F("0.0009")) ** F("-0.14")
    j = F("0.94") * h ** F("0.757") if h <= F("59.3") else F("3.42") * h ** F("0.441")
    return mu / (rf * d) * mo ** F("-0.149") * (j - F("0.857"))


def basset(samples: list[F], args: list[F]) -> F:
    """History force by quadrature; s = sqrt(t - tau) removes the singularity."""
    dt, d, rf, mu = args
    t = dt * (len(samples) - 1)
    total = samples[0] / mp.sqrt(t)
    for i in range(len(samples) - 1):
        slope = (samples[i + 1] - samples[i]) / dt
        low, high = mp.sqrt(t - (i + 1) * dt), mp.sqrt(t - i * dt)
        total += mp.quad(lambda _s, a=slope: 2 * a, [low, high])
    return -F(3) / 2 * d**2 * mp.sqrt(mp.pi * rf * mu) * total


def path(args: list[float]) -> list[float]:
    """Trajectory from rest with Schiller-Naumann drag (scipy, tight tolerance)."""
    d, rp, rf, mu, g, ux, uy, t = args

    def rhs(_t: float, s: list[float]) -> list[float]:
        """Return the time derivative of position and velocity."""
        wx, wy = s[2] - ux, s[3] - uy
        speed = (wx * wx + wy * wy) ** 0.5
        k = 0.0
        if speed > 0:
            re = rf * speed * d / mu
            k = 0.75 * 24 / re * (1 + 0.15 * re**0.687) * rf * speed / d
        m = rp + 0.5 * rf
        return [s[2], s[3], -k * wx / m, ((rp - rf) * g - k * wy) / m]

    sol = integrate.solve_ivp(rhs, (0, t), [0.0] * 4, method="DOP853", rtol=1e-13, atol=1e-16)
    return [float(v) for v in sol.y[:, -1]]


def line(name: str, args: list[str], values: list[F]) -> str:
    """Format one TSV row."""
    return "\t".join([name, ",".join(args), *(repr(float(v)) for v in values)])


def add(out: list[str], name: str, args: list[str], fn: Callable[[list[F]], F]) -> None:
    """Append the row of one function at one argument list."""
    out.append(line(name, args, [fn([F(a) for a in args])]))


def power_law_rows(out: list[str]) -> None:
    """Add the non-Newtonian rows."""
    for args in (["0.01", "0.002", "1000", "0.5", "0.6"], ["0.5", "0.01", "900", "2", "1"]):
        add(out, "re_pl", args, lambda a: a[2] * a[0] ** (2 - a[4]) * a[1] ** a[4] / a[3])
    for re in ("0.001", "0.5", "1"):
        for n in ("0.2", "0.5", "0.8", "1"):
            add(out, "cd_amu", [re, n], lambda a: 24 * x_amu(a[1]) / a[0])
            add(out, "cd_kmy", [re, n], lambda a: 24 * x_kmy(a[1]) / a[0])
    for n in ("0.5", "0.8", "1"):
        args = ["0.001", "2500", "1000", "1", n, "9.81"]
        add(out, "vt_amu", args, lambda a: pl_speed(x_amu, a))
        add(out, "vt_kmy", args, lambda a: pl_speed(x_kmy, a))
    add(out, "yield", ["5", "0.01", "2500", "1000", "9.81"],
        lambda a: a[0] / (a[4] * a[1] * abs(a[2] - a[3])))


def bubble_rows(out: list[str]) -> None:
    """Add the bubble and drop rows."""
    add(out, "eotvos", ["0.004", "1.2", "998", "0.072", "9.81"],
        lambda a: a[4] * abs(a[1] - a[2]) * a[0] ** 2 / a[3])
    add(out, "morton", ["1.2", "998", "0.001", "0.072", "9.81"],
        lambda a: a[4] * a[2] ** 4 * abs(a[0] - a[1]) / (a[1] ** 2 * a[3] ** 3))
    for d in ("0.002", "0.005", "0.02"):
        add(out, "mendelson", [d, "998", "0.072", "9.81"],
            lambda a: mp.sqrt(2 * a[2] / (a[1] * a[0]) + a[3] * a[0] / 2))
        add(out, "davies_taylor", [d, "9.81"], lambda a: F(2) / 3 * mp.sqrt(a[1] * a[0]))
    for re in ("0.1", "10", "500", "10000"):
        for eo in ("0", "1", "20"):
            add(out, "tom_clean", [re, eo], lambda a: tomiyama(a[0], a[1], 16, 48))
            add(out, "tom_dirty", [re, eo], lambda a: tomiyama(a[0], a[1], 24, None))
    for eo in ("0.5", "4", "30"):
        add(out, "ishii_zuber", [eo], lambda a: F(2) / 3 * mp.sqrt(a[0]))
    for d in ("0.002", "0.006", "0.012"):
        add(out, "grace", [d, "1.2", "998", "0.001", "0.072", "9.81"], grace)
    add(out, "grace", ["0.01", "1100", "998", "0.001", "0.04", "9.81"], grace)


def motion_rows(out: list[str]) -> None:
    """Add the random-bed, Basset and trajectory rows."""
    for r in ("0.001", "0.1", "0.3", "0.5"):
        add(out, "jeschar", [r], lambda a: F("0.375") + F("0.34") * a[0])
        add(out, "dixon", [r], lambda a: F("0.4") + F("0.05") * a[0] + F("0.412") * a[0] ** 2)
    for samples in (["0", "0.1", "0.2", "0.3"], ["0.5", "0.2", "0.4", "-0.1", "0"], ["1", "1"]):
        args = ["0.01", "0.001", "1000", "0.001"]
        force = basset([F(s) for s in samples], [F(a) for a in args])
        out.append(line("basset", [*args, *samples], [force]))
    cases = (["0.0002", "2500", "1000", "0.001", "9.81", "0.1", "0", "0.05"],
             ["0.001", "2500", "1.2", "0.000018", "9.81", "2", "0", "0.5"])
    out.extend(line("path", args, path([float(a) for a in args])) for args in cases)


def main() -> None:
    """Write the reference file."""
    out = [
        "# generator: tools/oracle/gen_x34.py (do not edit)",
        f"# mpmath {mp.__version__}; 70 digits; path rows: scipy DOP853, rtol 1e-13",
    ]
    power_law_rows(out)
    bubble_rows(out)
    motion_rows(out)
    target = Path(__file__).resolve().parents[2] / "tests" / "data" / "x34.tsv"
    target.write_text("\n".join(out) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
