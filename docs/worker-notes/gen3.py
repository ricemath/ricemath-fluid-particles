p = "tools/oracle/uncertain_reference.py"
s = open(p).read()

funcs = '''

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


def terminal_amu(d: Num, rp: Num, rf: Num, k: Num, n: Num, g: Num) -> Num:
    """Creeping power-law terminal velocity."""
    return (g * (rp - rf) / k * d ** (n + 1) / (18 * amu(n))) ** (1 / n)


WALL = [("0.1",), ("0.4",), ("0.7",)]
'''
s = s.replace("\n\nGRACE_FLUID =", funcs + "\n\nGRACE_FLUID =", 1)
cases = '''    ("richardson_zaki_exponent", rz_exponent,
     [("0.05", "0.1"), ("0.5", "0.1"), ("5", "0.1"), ("100", "0.05"), ("300", "0.1"), ("900", "0.1")]),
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
    ("power_law_particle_reynolds_number", lambda v, d, rho, k, n: rho / k * abs(v) ** (2 - n) * d**n,
     [("0.1", "0.01", "1000", "10", "0.8"), ("0.5", "0.002", "1100", "3", "0.6")]),
    ("power_law_drag_coefficient_amu", lambda re, n: 24 * amu(n) / re, [("0.1", "0.8"), ("0.5", "0.3")]),
    ("power_law_drag_coefficient_kmy", lambda re, n: 24 * kmy(n) / re, [("0.1", "0.8"), ("0.5", "0.3")]),
    ("power_law_terminal_velocity_amu", terminal_amu,
     [("0.001", "2500", "1000", "10", "0.8", "9.81"), ("0.002", "3000", "1100", "20", "0.5", "9.81")]),
]


def part2_point'''
s = s.replace("]\n\n\ndef part2_point", cases, 1)
open(p, "w").write(s)
