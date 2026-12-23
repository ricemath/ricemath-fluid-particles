"""Independent 50-digit derivatives of the formulas in spec/, not of Rust code.

Run with python3 -I tools/oracle/uncertain_reference.py. No crate code is called.
The generated table includes the value, full gradient and uncorrelated std_dev.
Relative replay tolerance is 1e-9 for every f64 function.
"""

from collections.abc import Callable, Iterable, Iterator
from pathlib import Path
from typing import Any, TypeAlias

import mpmath as mp

mp.mp.dps = 50
M = mp.mpf
ROOT = Path(__file__).resolve().parents[2]


def almedeij(r: mp.mpf) -> mp.mpf:
    """Evaluate the published form in spec/drag_more_curve.yaml, without Rust scaling."""
    p1 = (24 / r) ** 10 + (21 * r ** M("-.67")) ** 10 + (4 * r ** M("-.33")) ** 10 + M(".4") ** 10
    p2 = 1 / ((M(".148") * r ** M(".11")) ** -10 + M(".5") ** -10)
    p3 = (M("1.57e8") * r ** M("-1.625")) ** 10
    p4 = 1 / ((M("6e-17") * r ** M("2.63")) ** -10 + M(".2") ** -10)
    return (1 / (1 / (p1 + p2) + 1 / p3) + p4) ** M(".1")


def ceylan(r: mp.mpf) -> mp.mpf:
    """Evaluate the published form in spec/drag_more_curve.yaml."""
    return (
        1
        - M(".5") * mp.exp(M(".182"))
        + M("10.11") * r ** (-M(2) / 3) * mp.exp(M(".952") * r ** M("-.25"))
        - M(".03859") * r ** (-M(4) / 3) * mp.exp(M("1.30") * r ** M("-.5"))
        + M(".037e-4") * r * mp.exp(-M(".125e-4") * r)
        - M(".116e-10") * r * r * mp.exp(-M(".444e-5") * r)
    )


def mikhailov(r: mp.mpf) -> mp.mpf:
    """Rational form in spec/drag_more_simple.yaml."""
    return (
        M(3808)
        / 681
        * (M(1617933) / 2030 + r * (M(178861) / 1063 + M(1219) / 1084 * r))
        / (M(77531) / 422 + r * (M(13529) / 976 - r / 71154))
        / r
    )


FORMULAS = {
    "stokes": lambda r: 24 / r,
    "oseen": lambda r: 24 / r + M("4.5"),
    "schiller_naumann": lambda r: 24 / r * (1 + M(".15") * r ** M(".687")),
    "clift_gauvin": lambda r: (
        24 / r * (1 + M(".152") * r ** M(".677")) + M(".417") / (1 + 5070 * r ** M("-.94"))
    ),
    "haider_levenspiel": lambda r: (
        24 / r * (1 + M(".1806") * r ** M(".6459")) + M(".4251") / (1 + M("6880.95") / r)
    ),
    "morrison": lambda r: (
        24 / r
        + M("2.6") * (r / 5) / (1 + (r / 5) ** M("1.52"))
        + M(".411") * (r / 263000) ** M(".06") / (1 + (r / 263000) ** 8)
        + r ** M(".8") / 461000
    ),
    "almedeij": almedeij,
    "ceylan": ceylan,
    "cheng": lambda r: (
        24 / r * (1 + M(".27") * r) ** M(".43") + M(".47") * (1 - mp.exp(-M(".04") * r ** M(".38")))
    ),
    "khan_richardson": lambda r: (
        (M("2.49") * r ** M("-.328") + M(".34") * r ** M(".067")) ** M("3.18")
    ),
    "swamee_ojha": lambda r: (
        M(".5")
        * (
            16 * ((24 / r) ** M("1.6") + (130 / r) ** M(".72")) ** M("2.5")
            + ((40000 / r) ** 2 + 1) ** M("-.25")
        )
        ** M(".25")
    ),
    "rouse": lambda r: 24 / r + 3 / mp.sqrt(r) + M(".34"),
    "engelund_hansen": lambda r: 24 / r + M("1.5"),
    "graf": lambda r: 24 / r + M("7.3") / (1 + mp.sqrt(r)) + M(".25"),
    "mikhailov_freire": mikhailov,
}


def encode(numbers: Iterable[mp.mpf]) -> str:
    """Print 45 significant digits, retaining oracle precision beyond f64."""
    return ",".join(mp.nstr(x, 45) for x in numbers)


def rows() -> Iterator[str]:
    """Generate separate _u and _propagate rows without calling the crate."""
    for name, formula in FORMULAS.items():
        points = (
            ["0.25", "0.5", "0.9"]
            if name == "stokes"
            else ["0.25", "1", "4"]
            if name == "oseen"
            else ["0.25", "10", "100"]
        )
        if name == "almedeij":
            points += ["1e-12", "1e3", "1e5", "1e6"]
        for point in points:
            r = M(point)
            sd = r / 1000
            gradient = mp.diff(formula, r)
            for suffix in ["u", "propagate"]:
                yield "\t".join(
                    [
                        name + "_drag_coefficient_" + suffix,
                        encode([r]),
                        encode([sd]),
                        encode([formula(r)]),
                        encode([gradient]),
                        encode([abs(gradient) * sd]),
                    ]
                )

    def eotvos(d: mp.mpf, rp: mp.mpf, rf: mp.mpf, sigma: mp.mpf, g: mp.mpf) -> mp.mpf:
        return g * abs(rp - rf) * d * d / sigma

    for numbers in [("0.5", "1", "9", "4", "2"), ("0.01", "1000", "1", "0.072", "9.81")]:
        values = tuple(map(M, numbers))
        sd = tuple(abs(v) / 1000 for v in values)
        gradient = [mp.diff(eotvos, values, tuple(int(i == j) for j in range(5))) for i in range(5)]
        deviation = mp.sqrt(sum((a * b) ** 2 for a, b in zip(gradient, sd, strict=True)))
        for suffix in ["u", "propagate"]:
            yield "\t".join(
                [
                    "eotvos_number_" + suffix,
                    encode(values),
                    encode(sd),
                    encode([eotvos(*values)]),
                    encode(gradient),
                    encode([deviation]),
                ]
            )

    yield from part2_rows()


Num: TypeAlias = Any  # an mpmath mpf; mpmath has no type stubs


def tomiyama(lead: str, cap: str | None) -> Callable[[Num, Num], Num]:
    """Return the Tomiyama drag law with its leading constant and optional cap."""

    def f(re: Num, eo: Num) -> Num:
        viscous = M(lead) / re * (1 + M("0.15") * re ** M("0.687"))
        if cap is not None:
            viscous = min(viscous, M(cap) / re)
        return max(viscous, M(8) / 3 * eo / (eo + 4))

    return f


def morton(*a: Num) -> Num:
    """Morton number from rp, rf, mu, s, g."""
    rp, rf, mu, s, g = a
    return g * abs(rp - rf) * mu**4 / (rf**2 * s**3)


def mendelson(*a: Num) -> Num:
    """Mendelson bubble velocity from d, rf, s, g."""
    d, rf, s, g = a
    return mp.sqrt(2 * s / (rf * d) + g * d / 2)


def grace(*a: Num) -> Num:
    """Grace terminal velocity from d, rp, rf, mu, s, g."""
    d, rp, rf, mu, s, g = a
    eo = g * abs(rp - rf) * d**2 / s
    mo = morton(rp, rf, mu, s, g)
    h = M(4) / 3 * eo * mo ** M("-0.149") * (mu / M("0.0009")) ** M("-0.14")
    j = M("0.94") * h ** M("0.757") if h <= M("59.3") else M("3.42") * h ** M("0.441")
    return mu / rf / d * mo ** M("-0.149") * (j - M("0.857"))


def voidage_inertial(*a: Num) -> Num:
    """Wen-Yu inertial voidage."""
    return (M("1.75") * M("0.0408") / a[0]) ** (M(1) / 3)


def voidage_viscous(*a: Num) -> Num:
    """Wen-Yu viscous voidage, from the root of the Ergun balance."""
    k = 2 * M("33.7") / M("0.0408")
    return mp.findroot(lambda e: 150 * (1 - e) - k * a[0] ** 2 * e**3, M("0.5"))


def pressure_drop(*a: Num) -> Num:
    """Fluidized bed pressure drop from h, e, rp, rf, g."""
    h, e, rp, rf, g = a
    return h * (1 - e) * (rp - rf) * g


def bed_height(*a: Num) -> Num:
    """Bed height at voidage from h0, e0, e."""
    h0, e0, e = a
    return h0 * (1 - e0) / (1 - e)


def ergun(*a: Num) -> Num:
    """Ergun minimum fluidization Reynolds number from ar, e, p."""
    ar, e, p = a
    b = 150 * (1 - e) / (p**2 * e**3)
    q = 7 * p / (150 * (1 - e)) * ar / b
    return 2 * (ar / b) / (1 + mp.sqrt(1 + q))


def fit(c1: str, c2: str) -> Callable[..., Num]:
    """Return a two-constant minimum fluidization fit of the Archimedes number."""
    return lambda a: M(c2) * a / (mp.sqrt(M(c1) ** 2 + M(c2) * a) + M(c1))


def rz_exponent(re: Num, w: Num) -> Num:
    """Richardson-Zaki exponent by Reynolds regime, spec/hindered.yaml."""
    if re < M("0.2"):
        return M("4.65") + M("19.5") * w
    if re < 1:
        return (M("4.35") + M("17.5") * w) * re ** M("-0.03")
    if re < 200:
        return (M("4.45") + M("18") * w) * re ** M("-0.1")
    if re < 500:
        return M("4.45") * re ** M("-0.1")
    return M("2.39")


def gad_exponent(re: Num) -> Num:
    """Garside and Al-Dibouni exponent."""
    a = M("0.1") * re ** M("0.9")
    return (M("5.1") + M("2.7") * a) / (1 + a)


def rowe_exponent(re: Num) -> Num:
    """Rowe exponent."""
    b = re ** M("0.75")
    return (M("4.7") + M("0.41") * b) / (1 + M("0.175") * b)


def francis(w: Num) -> Num:
    """Francis wall factor."""
    return ((1 - w) / (1 - M("0.475") * w)) ** 4


def haberman(w: Num) -> Num:
    """Haberman and Sayre wall factor."""
    num = 1 - M("2.105") * w + M("2.0865") * w**3 - M("1.7068") * w**5 + M("0.72603") * w**6
    return num / (1 - M("0.75857") * w**5)


def di_felice(re: Num, w: Num) -> Num:
    """Di Felice wall factor."""
    exponent = (M("3.3") + M("0.085") * re) / (1 + M("0.1") * re)
    return ((1 - w) / (1 - M("0.33") * w)) ** exponent


def amu(n: Num) -> Num:
    """Power-law correction factor of Ansley, Mashelkar and Unny."""
    top = 33 * n**4 - 63 * n**3 - 11 * n**2 + 97 * n + 16
    return 3 ** (M("1.5") * (n - 1)) * top / (4 * n * (n + 1) * (n + 2) * (2 * n + 1))


def kmy(n: Num) -> Num:
    """Power-law correction factor of Kawase and Moo-Young."""
    return 3 ** (M("1.5") * (n - 1)) * (29 * n - 22 * n**2 + 2) / (n * (n + 2) * (2 * n + 1))


def terminal_amu(*args: Num) -> Num:
    """Creeping power-law terminal velocity of (d, rp, rf, k, n, g)."""
    d, rp, rf, k, n, g = args
    return (g * (rp - rf) / k * d ** (n + 1) / (18 * amu(n))) ** (1 / n)


def kta(d: Num, e: Num, v: Num, rf: Num, mu: Num) -> Num:
    """KTA pressure gradient of the pebble bed, with Re' = rf v d / (mu (1 - e))."""
    re = rf * v * d / (mu * (1 - e))
    return (160 / re + 3 * re ** M("-0.1")) * (1 - e) / e**3 * rf * v * (v / d)


def ergun_velocity(d: Num, e: Num, grad: Num, rf: Num, mu: Num) -> Num:
    """Positive root v of a v^2 + b v = G; a = 1.75 m rf / (e^3 d), b = 150 mu m^2 / (e^3 d^2)."""
    m = 1 - e
    a = M("1.75") * m * rf / (e**3 * d)
    b = 150 * mu * m * m / (e**3 * d * d)
    return (-b + mp.sqrt(b * b + 4 * a * grad)) / (2 * a)


WALL = [("0.1",), ("0.4",), ("0.7",)]


GRACE_FLUID = ("1.2", "998", "0.001", "0.072", "9.81")
ARCH = [("1000",), ("1e6",), ("0.5",)]
VOID = [("0.5",), ("0.9",), ("0.2",)]
def hr_factor(k: Num) -> Num:
    """Hadamard-Rybczynski factor (2/3 + kappa) / (1 + kappa)."""
    return (M(2) / 3 + k) / (1 + k)


def ganser(re: Num, p: Num) -> Num:
    """Ganser isometric drag law, spec/drag_shape.yaml form."""
    w = mp.sqrt(p)
    k1 = 3 * w / (w + 2)
    k2 = 10 ** (M("1.8148") * (-mp.log10(p)) ** M("0.5743"))
    r = re * k1 * k2
    return k2 * (24 / r * (1 + M("0.1118") * r ** M("0.6567")) + M("0.4305") * r / (r + 3305))


def haider_shape(re: Num, p: Num) -> Num:
    """Haider-Levenspiel drag law with sphericity."""
    a = mp.exp(M("2.3288") - M("6.4581") * p + M("2.4486") * p**2)
    b = M("0.0964") + M("0.5565") * p
    c = mp.exp(M("4.905") - M("13.8944") * p + M("18.4222") * p**2 - M("10.2599") * p**3)
    d = mp.exp(M("1.4681") + M("12.2584") * p - M("20.7322") * p**2 + M("15.8855") * p**3)
    return 24 / re * (1 + a * re**b) + c * re / (re + d)


def holzer(re: Num, p: Num, pc: Num) -> Num:
    """Holzer-Sommerfeld drag law."""
    shape = 10 ** (M("0.4") * (-mp.log10(p)) ** M("0.2"))
    return (
        8 / (re * mp.sqrt(pc))
        + 16 / (re * mp.sqrt(p))
        + 3 / (mp.sqrt(re) * p ** M("0.75"))
        + M("0.42") * shape / pc
    )


def tran_cong(re: Num, r: Num, circ: Num) -> Num:
    """Tran-Cong drag law."""
    x = r * re
    return 24 * r / re * (1 + M("0.15") / mp.sqrt(circ) * x ** M("0.687")) + M("0.42") * r * r / (
        mp.sqrt(circ) * (1 + 42500 * x ** M("-1.16"))
    )


def transient_velocity(t: Num, tau: Num, v0: Num, vt: Num) -> Num:
    """v0 exp(-t/tau) + vt (1 - exp(-t/tau))."""
    return v0 * mp.exp(-t / tau) + vt * (1 - mp.exp(-t / tau))


def transient_distance(t: Num, tau: Num, v0: Num, vt: Num) -> Num:
    """Distance: vt t + (v0 - vt) tau (1 - exp(-t/tau))."""
    return vt * t + (v0 - vt) * tau * (1 - mp.exp(-t / tau))


PART5_CASES = [
    ("hadamard_rybczynski_factor", hr_factor, [("0",), ("0.5",), ("2",), ("40",)]),
    ("hadamard_rybczynski_drag_coefficient", lambda re, k: hr_factor(k) * 24 / re,
     [("0.5", "2"), ("0.1", "0.3"), ("1", "0")]),
    ("hadamard_rybczynski_terminal_velocity",
     lambda d, rp, rf, mu, mup, g: g * d**2 * abs(rp - rf) / (18 * mu) / hr_factor(mup / mu),
     [("0.0001", "1000", "1.2", "0.001", "1.8e-5", "9.80665"),
      ("0.0002", "1200", "1000", "0.001", "0.002", "9.81")]),
    ("haider_levenspiel_shape_drag_coefficient", haider_shape,
     [("10", "0.8"), ("0.5", "0.3"), ("1000", "0.95")]),
    ("ganser_drag_coefficient", ganser, [("10", "0.8"), ("0.5", "0.3"), ("1000", "0.95")]),
    ("holzer_sommerfeld_drag_coefficient", holzer,
     [("10", "0.8", "0.7"), ("0.5", "0.3", "0.2"), ("1000", "0.95", "0.9")]),
    ("tran_cong_drag_coefficient", tran_cong,
     [("10", "1", "0.8"), ("1.5", "2.5", "0.5"), ("500", "0.7", "0.95")]),
    ("stokes_relaxation_time", lambda d, rp, mu: rp * d**2 / (18 * mu),
     [("0.0001", "2650", "0.001"), ("0.001", "1000", "0.0005")]),
    ("stokes_transient_velocity", transient_velocity,
     [("0.05", "0.01", "-0.5", "0.02"), ("0.3", "0.2", "1", "-0.4"),
      ("0.001", "0.5", "0.3", "0.7")]),
    ("stokes_transient_distance", transient_distance,
     [("0.05", "0.01", "-0.5", "0.02"), ("0.3", "0.2", "1", "-0.4"),
      ("0.001", "0.5", "0.3", "0.7")]),
]

CASES = [
    ("morton_number", morton,
     [("3", "1", "1", "1", "9"), ("1200", "1000", "0.001", "0.07", "9.81")]),
    ("mendelson_bubble_velocity", mendelson,
     [("2", "1", "3", "1"), ("0.01", "1000", "0.07", "9.81")]),
    ("davies_taylor_bubble_velocity", lambda r, g: mp.mpf(2) / 3 * mp.sqrt(g * r),
     [("1", "9"), ("0.02", "9.81")]),
    ("bubble_drag_coefficient_tomiyama_clean", tomiyama("16", "48"),
     [("1e4", "4"), ("0.5", "0.1"), ("100", "2")]),
    ("bubble_drag_coefficient_tomiyama_contaminated", tomiyama("24", None),
     [("1", "1"), ("1e4", "20"), ("30", "0.5")]),
    ("distorted_drag_coefficient_ishii_zuber", lambda eo: mp.mpf(2) / 3 * mp.sqrt(eo),
     [("9",), ("0.5",), ("30",)]),
    ("grace_terminal_velocity", grace, [("0.005", *GRACE_FLUID), ("0.003", *GRACE_FLUID)]),
    ("wen_yu_voidage_inertial", voidage_inertial, VOID),
    ("wen_yu_voidage_viscous", voidage_viscous, VOID),
    ("fluidized_bed_pressure_drop", pressure_drop,
     [("1", "0.5", "2000", "1000", "9.81"), ("0.3", "0.8", "2500", "1.2", "9.81")]),
    ("bed_height_at_voidage", bed_height, [("1", "0.4", "0.5"), ("0.2", "0.45", "0.8")]),
    ("ergun_minimum_fluidization_reynolds", ergun,
     [("1000", "0.4", "0.8"), ("1e5", "0.45", "0.6"), ("0", "0.4", "0.8")]),
    ("wen_yu_minimum_fluidization_reynolds", fit("33.7", "0.0408"), ARCH),
    ("chitester_minimum_fluidization_reynolds", fit("28.7", "0.0494"), ARCH),
    ("grace_minimum_fluidization_reynolds", fit("27.2", "0.0408"), ARCH),
    ("richardson_minimum_fluidization_reynolds", fit("25.7", "0.0365"), ARCH),
    ("saxena_vogel_minimum_fluidization_reynolds", fit("25.28", "0.0571"), ARCH),
    ("babu_minimum_fluidization_reynolds", fit("25.25", "0.0651"), ARCH),
    ("thonglimp_minimum_fluidization_reynolds", fit("31.6", "0.0425"), ARCH),
    ("richardson_zaki_exponent", rz_exponent,
     [("0.05", "0.1"), ("0.5", "0.1"), ("5", "0.1"), ("100", "0.05"),
      ("300", "0.1"), ("900", "0.1")]),
    ("garside_al_dibouni_exponent", gad_exponent, [("0.5",), ("10",), ("1000",)]),
    ("rowe_exponent", rowe_exponent, [("0.5",), ("10",), ("1000",)]),
    ("hindered_settling_velocity", lambda vt, e, n: vt * e**n,
     [("1", "0.5", "3"), ("2", "0.8", "2.5")]),
    ("expanded_bed_voidage", lambda v, vt, n: (v / vt) ** (1 / n),
     [("0.2", "1", "3"), ("0.5", "1.2", "2.4")]),
    ("francis_wall_factor", francis, WALL),
    ("haberman_sayre_wall_factor", haberman, WALL),
    ("munroe_wall_factor", lambda w: 1 - w ** M("1.5"), WALL),
    ("di_felice_wall_factor", di_felice, [("5", "0.1"), ("0.5", "0.4")]),
    ("power_law_particle_reynolds_number",
     lambda v, d, rho, k, n: rho / k * abs(v) ** (2 - n) * d**n,
     [("0.1", "0.01", "1000", "10", "0.8"), ("0.5", "0.002", "1100", "3", "0.6")]),
    ("power_law_drag_coefficient_amu", lambda re, n: 24 * amu(n) / re,
     [("0.1", "0.8"), ("0.5", "0.3")]),
    ("power_law_drag_coefficient_kmy", lambda re, n: 24 * kmy(n) / re,
     [("0.1", "0.8"), ("0.5", "0.3")]),
    ("power_law_terminal_velocity_amu", terminal_amu,
     [("0.001", "2500", "1000", "10", "0.8", "9.81"),
      ("0.002", "3000", "1100", "20", "0.5", "9.81")]),
    ("power_law_terminal_velocity_kmy",
     lambda d, rp, rf, k, n, g: (g * (rp - rf) / k * d ** (n + 1) / (18 * kmy(n))) ** (1 / n),
     [("0.001", "2500", "1000", "10", "0.8", "9.81"),
      ("0.002", "3000", "1100", "20", "0.5", "9.81")]),
    ("gravity_yield_number", lambda ys, d, rp, rf, g: ys / (g * d * abs(rp - rf)),
     [("5", "0.5", "2000", "1000", "10"), ("2", "0.01", "900", "1000", "9.81")]),
    ("particle_reynolds_number", lambda v, d, rf, mu: rf * abs(v) * d / mu,
     [("0.1", "0.001", "1000", "0.001"), ("-0.2", "0.002", "998", "0.0009")]),
    ("packed_bed_reynolds_number", lambda v, d, rf, mu, e: rf * abs(v) * d / (mu * (1 - e)),
     [("0.01", "0.002", "1000", "0.001", "0.5"), ("-0.3", "0.005", "1.2", "1.8e-5", "0.4")]),
    ("archimedes_number", lambda d, rp, rf, mu, g: g * d**3 * rf * abs(rp - rf) / mu**2,
     [("0.0001", "2650", "1000", "0.001", "9.80665"), ("0.001", "1.2", "1000", "0.001", "9.81")]),
    ("dimensionless_diameter",
     lambda d, rp, rf, mu, g: d * (g * rf * abs(rp - rf) / mu**2) ** (M(1) / 3),
     [("0.001", "2650", "1000", "0.001", "9.81"), ("0.0002", "1.2", "1000", "0.001", "9.81")]),
    ("dimensionless_velocity",
     lambda v, rp, rf, mu, g: abs(v) * (rf**2 / (g * mu * abs(rp - rf))) ** (M(1) / 3),
     [("0.1", "2650", "1000", "0.001", "9.81"), ("-0.05", "1.2", "1000", "0.001", "9.81")]),
    ("stokes_number", lambda v, d, rp, mu, length: rp * d**2 * abs(v) / (18 * mu * length),
     [("0.1", "0.001", "2650", "0.001", "0.01"), ("-0.3", "0.0005", "1000", "0.002", "0.1")]),
    ("ferguson_church_dimensionless_velocity",
     lambda d, c1, c2: d**2 / (c1 + mp.sqrt(M("0.75") * c2 * d**3)),
     [("1", "18", "1"), ("5", "18", "0.4"), ("0.2", "18", "1.2")]),
    ("ergun_pressure_gradient",
     lambda d, e, v, rf, mu: (1 - e) / e**3 * (v / d)
     * (150 * mu * (1 - e) / d + M("1.75") * rf * v),
     [("0.001953125", "0.5", "0.015625", "1024", "0.0009765625"),
      ("0.003", "0.4", "0.2", "1.2", "1.8e-5")]),
    ("kta_pressure_gradient", kta,
     [("0.001953125", "0.375", "0.000305175781250", "1024", "0.0009765625"),
      ("0.06", "0.4", "2", "5", "3e-5")]),
    ("kozeny_carman_pressure_gradient",
     lambda d, e, v, _rf, mu: (1 - e) / e**3 * (v / d) * (180 * mu * (1 - e) / d),
     [("0.001953125", "0.5", "0.001953125", "1024", "0.0009765625"),
      ("0.002", "0.4", "0.003", "1000", "0.001")]),
    ("ergun_superficial_velocity", ergun_velocity,
     [("0.001953125", "0.5", "2096", "1024", "0.0009765625"),
      ("0.003", "0.4", "50", "1.2", "1.8e-5"), ("0.003", "0.4", "0", "1.2", "1.8e-5")]),
    ("random_bed_voidage_jeschar", lambda r: M("0.375") + M("0.34") * r,
     [("0.1",), ("0.3",), ("0.5",)]),
    ("random_bed_voidage_dixon", lambda r: M("0.4") + (M("0.05") + M("0.412") * r) * r,
     [("0.1",), ("0.3",), ("0.5",)]),
    ("stokes_terminal_velocity", lambda d, rp, rf, mu, g: g * d**2 * abs(rp - rf) / (18 * mu),
     [("0.0001", "2650", "1000", "0.001", "9.80665"), ("0.00005", "900", "1000", "0.001", "9.81")]),
    *PART5_CASES,
]


def part2_point(name: str, formula: Callable[..., Num], numbers: tuple[str, ...]) -> Iterator[str]:
    """Rows of one function at one point."""
    values = tuple(map(M, numbers))
    n = len(values)
    # An input of 0 keeps its derivative but gets the standard deviation 0.
    sd = tuple(abs(v) / 1000 for v in values)
    gradient = [
        mp.diff(formula, values, tuple(int(i == j) for j in range(n))) for i in range(n)
    ]
    deviation = mp.sqrt(sum((a * b) ** 2 for a, b in zip(gradient, sd, strict=True)))
    for suffix in ["u", "propagate"]:
        yield "\t".join(
            [
                name + "_" + suffix,
                encode(values),
                encode(sd),
                encode([formula(*values)]),
                encode(gradient),
                encode([deviation]),
            ]
        )


def part2_rows() -> Iterator[str]:
    """Fluid-particle and fluidization functions, from the formulas of spec/."""
    for name, formula, points in CASES:
        for numbers in points:
            yield from part2_point(name, formula, numbers)


def main() -> None:
    """Write the reproducible oracle output."""
    header = (
        "# Generated by tools/oracle/uncertain_reference.py v1; mpmath "
        + mp.__version__
        + "; precision 50 decimal digits; f64 rtol 1e-9\n"
        "# function\tvalues\tstd_dev\tvalue\tgradient\toutput_std_dev\n"
    )
    data = list(rows())
    (ROOT / "tests/data/uncertain_reference.tsv").write_text(
        header + "\n".join(data) + "\n", encoding="utf-8"
    )
    # The legacy spec checker needs one row per named drag API, not the full grid.
    drag = list(
        {
            row.split("\t", 1)[0]: row
            for row in reversed(data)
            if row.split("\t", 1)[0].endswith("_drag_coefficient_u")
            or row.split("\t", 1)[0].endswith("_drag_coefficient_propagate")
        }.values()
    )
    (ROOT / "tests/data/uncertain_drag_reference.tsv").write_text(
        header + "\n".join(drag) + "\n", encoding="utf-8"
    )


if __name__ == "__main__":
    main()
