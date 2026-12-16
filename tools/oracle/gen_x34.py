"""Generate tests/data/x34.tsv: references for the X34 functions (mpmath at 70 digits).

The formulas are written here again from the published forms; no crate code is called. The
Basset integral is done by numerical quadrature (not the closed form of the crate) and the
nonlinear trajectory by scipy solve_ivp. Columns: function, arguments, then reference values.
Run: python3 -I tools/oracle/gen_x34.py
"""

from importlib import import_module
from pathlib import Path

mp = import_module("mpmath")
integrate = import_module("scipy.integrate")
mp.mp.dps = 70
F = mp.mpf


def x_amu(n):
    """Acharya, Mashelkar and Ulbrecht drag correction factor."""
    top = 33 * n**5 - 63 * n**4 - 11 * n**3 + 97 * n**2 + 16 * n
    return mp.power(3, 3 * (n - 1) / 2) * top / (4 * n**2 * (n + 1) * (n + 2) * (2 * n + 1))


def x_kmy(n):
    """Kawase and Moo-Young drag correction factor."""
    top = -22 * n**2 + 29 * n + 2
    return mp.power(3, 3 * (n - 1) / 2) * top / (n * (n + 2) * (2 * n + 1))


def pl_speed(x, d, rp, rf, k, n, g):
    """Creeping terminal speed: root of the force balance."""
    return mp.power(g * (rp - rf) * d ** (n + 1) / (18 * k * x), 1 / n)


def tomiyama(re, eo, lead, cap):
    """Tomiyama drag coefficient; cap is None for a contaminated system."""
    viscous = lead / re * (1 + F("0.15") * re ** F("0.687"))
    if cap is not None:
        viscous = min(viscous, cap / re)
    return max(viscous, F(8) / 3 * eo / (eo + 4))


def grace(d, rp, rf, mu, sigma, g):
    """Grace correlation for the terminal speed of a bubble or drop."""
    drho = abs(rp - rf)
    mo = g * mu**4 * drho / (rf**2 * sigma**3)
    eo = g * drho * d**2 / sigma
    h = F(4) / 3 * eo * mo ** F("-0.149") * (mu / F("0.0009")) ** F("-0.14")
    j = F("0.94") * h ** F("0.757") if h <= F("59.3") else F("3.42") * h ** F("0.441")
    return mu / (rf * d) * mo ** F("-0.149") * (j - F("0.857"))


def basset(samples, dt, d, rf, mu):
    """History force by quadrature; s = sqrt(t - tau) removes the singularity."""
    t = dt * (len(samples) - 1)
    total = samples[0] / mp.sqrt(t)
    for i in range(len(samples) - 1):
        slope = (samples[i + 1] - samples[i]) / dt
        low, high = mp.sqrt(t - (i + 1) * dt), mp.sqrt(t - i * dt)
        total += mp.quad(lambda _s, a=slope: 2 * a, [low, high])
    return -F(3) / 2 * d**2 * mp.sqrt(mp.pi * rf * mu) * total


def path(d, rp, rf, mu, g, uf, t):
    """Trajectory from rest with Schiller-Naumann drag (scipy, tight tolerance)."""
    def rhs(_t, s):
        wx, wy = s[2] - uf[0], s[3] - uf[1]
        speed = (wx * wx + wy * wy) ** 0.5
        k = 0.0
        if speed > 0:
            re = rf * speed * d / mu
            cd = 24 / re * (1 + 0.15 * re**0.687)
            k = 0.75 * cd * rf * speed / d
        m = rp + 0.5 * rf
        return [s[2], s[3], -k * wx / m, ((rp - rf) * g - k * wy) / m]

    sol = integrate.solve_ivp(rhs, (0, t), [0.0] * 4, method="DOP853", rtol=1e-13, atol=1e-16)
    return [float(v) for v in sol.y[:, -1]]


def line(name, args, *values):
    """Format one TSV row."""
    return "\t".join([name, ",".join(args), *(repr(float(v)) for v in values)])


def rows():
    """Build all reference rows."""
    out = []

    def add(name, args, fn):
        out.append(line(name, args, fn(*[F(a) for a in args])))

    for args in (["0.01", "0.002", "1000", "0.5", "0.6"], ["0.5", "0.01", "900", "2", "1"]):
        add("re_pl", args, lambda v, d, rf, k, n: rf * v ** (2 - n) * d**n / k)
    for re in ("0.001", "0.5", "1"):
        for n in ("0.2", "0.5", "0.8", "1"):
            add("cd_amu", [re, n], lambda r, i: 24 * x_amu(i) / r)
            add("cd_kmy", [re, n], lambda r, i: 24 * x_kmy(i) / r)
    for n in ("0.5", "0.8", "1"):
        args = ["0.001", "2500", "1000", "1", n, "9.81"]
        add("vt_amu", args, lambda d, p, f, k, i, g: pl_speed(x_amu(i), d, p, f, k, i, g))
        add("vt_kmy", args, lambda d, p, f, k, i, g: pl_speed(x_kmy(i), d, p, f, k, i, g))
    add("yield", ["5", "0.01", "2500", "1000", "9.81"],
        lambda ty, d, p, f, g: ty / (g * d * abs(p - f)))
    add("eotvos", ["0.004", "1.2", "998", "0.072", "9.81"],
        lambda d, p, f, s, g: g * abs(p - f) * d**2 / s)
    add("morton", ["1.2", "998", "0.001", "0.072", "9.81"],
        lambda p, f, m, s, g: g * m**4 * abs(p - f) / (f**2 * s**3))
    for d in ("0.002", "0.005", "0.02"):
        add("mendelson", [d, "998", "0.072", "9.81"],
            lambda a, f, s, g: mp.sqrt(2 * s / (f * a) + g * a / 2))
        add("davies_taylor", [d, "9.81"], lambda r, g: F(2) / 3 * mp.sqrt(g * r))
    for re in ("0.1", "10", "500", "10000"):
        for eo in ("0", "1", "20"):
            add("tom_clean", [re, eo], lambda r, e: tomiyama(r, e, F(16), F(48)))
            add("tom_dirty", [re, eo], lambda r, e: tomiyama(r, e, F(24), None))
    for eo in ("0.5", "4", "30"):
        add("ishii_zuber", [eo], lambda e: F(2) / 3 * mp.sqrt(e))
    for d in ("0.002", "0.006", "0.012"):
        add("grace", [d, "1.2", "998", "0.001", "0.072", "9.81"], grace)
    add("grace", ["0.01", "1100", "998", "0.001", "0.04", "9.81"], grace)
    for r in ("0.001", "0.1", "0.3", "0.5"):
        add("jeschar", [r], lambda q: F("0.375") + F("0.34") * q)
        add("dixon", [r], lambda q: F("0.4") + F("0.05") * q + F("0.412") * q**2)
    for samples in (["0", "0.1", "0.2", "0.3"], ["0.5", "0.2", "0.4", "-0.1", "0"], ["1", "1"]):
        args = ["0.01", "0.001", "1000", "0.001"]
        values = [F(s) for s in samples]
        force = basset(values, *[F(a) for a in args])
        out.append(line("basset", [*args, *samples], force))
    for args in (["0.0002", "2500", "1000", "0.001", "9.81", "0.1", "0", "0.05"],
                 ["0.001", "2500", "1.2", "0.000018", "9.81", "2", "0", "0.5"]):
        d, rp, rf, mu, g, ux, uy, t = (float(a) for a in args)
        out.append(line("path", args, *path(d, rp, rf, mu, g, (ux, uy), t)))
    return out


if __name__ == "__main__":
    header = [
        "# generator: tools/oracle/gen_x34.py (do not edit)",
        f"# mpmath {mp.__version__}; 70 digits; path rows: scipy DOP853, rtol 1e-13",
    ]
    target = Path(__file__).resolve().parents[2] / "tests" / "data" / "x34.tsv"
    target.write_text("\n".join([*header, *rows()]) + "\n", encoding="utf-8")
