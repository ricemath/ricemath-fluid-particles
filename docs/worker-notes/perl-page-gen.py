"""Throwaway generator of docs/perl.md (run from the repository root; results come from the C library)."""
import ctypes, json, re, sys, pathlib

sys.path.insert(0, "tools")
import check_pages as cp

ROOT = pathlib.Path(".")
old = (ROOT / "docs/perl.md").read_text()
fn_text = (ROOT / "docs/pages/functions.md").read_text()
lib = ctypes.CDLL(str(ROOT / "target/release/libricemath_fluid_particles_capi.so"))


class Detail(ctypes.Structure):
    _fields_ = [("code", ctypes.c_int32), ("set", ctypes.c_uint32), ("expected", ctypes.c_uint64),
                ("found", ctypes.c_uint64), ("index", ctypes.c_uint64),
                ("expected_value", ctypes.c_double), ("found_value", ctypes.c_double),
                ("field", ctypes.c_char * 32), ("reason", ctypes.c_char * 128)]


KINDS = "ok invalid_input out_of_range no_value no_convergence null_pointer panic unknown_error".split()
CLASSES = "UnknownError InvalidInput OutOfRange NoValue NoConvergence NullPointer Panic UnknownError".split()


class Err(Exception):
    def __init__(self, st, d):
        self.st, self.d = st, d


def ccall(name, f32, pre, args, drag=None):
    t = ctypes.c_float if f32 else ctypes.c_double
    fn = getattr(lib, "rm_fluidparticles_" + name + ("_f32" if f32 else ""))
    out = t(0)
    d = Detail()
    argv = [x[1] for x in pre]
    argt = [x[0] for x in pre]
    if drag is not None:
        dt = ctypes.CFUNCTYPE(t, t, ctypes.c_void_p)
        cb = dt(lambda re, ctx: drag(re, f32))
        argt = [dt, ctypes.c_void_p] + argt
        argv = [cb, None] + argv
    argt += [t] * len(args) + [ctypes.POINTER(t), ctypes.POINTER(Detail)]
    fn.argtypes = argt
    fn.restype = ctypes.c_int32
    st = fn(*argv, *args, ctypes.byref(out), ctypes.byref(d))
    if st:
        raise Err(st, d)
    return out.value


def table(name, f32, args):
    return ccall(name, f32, [], args)


def fmt(v):
    return "%.6g" % v


rows = re.findall(r"^\| `([a-z_0-9]+)`, `[a-z_0-9]+_f32` \| `\((.*?)\)` \| (.*) \|$", old, re.M)
ORDER = [r[0] for r in rows]
ARGS = {r[0]: [a.strip() for a in r[1].split(",")] for r in rows}
assert len(rows) == 49

EX = {
    "stokes_drag_coefficient": [0.1], "oseen_drag_coefficient": [0.1],
    "schiller_naumann_drag_coefficient": [100], "clift_gauvin_drag_coefficient": [100],
    "haider_levenspiel_drag_coefficient": [100], "morrison_drag_coefficient": [1000],
    "cheng_drag_coefficient": [100], "khan_richardson_drag_coefficient": [100],
    "swamee_ojha_drag_coefficient": [100], "rouse_drag_coefficient": [100],
    "ergun_minimum_fluidization_reynolds": [100000, 0.4, 0.8],
    "wen_yu_minimum_fluidization_reynolds": [100000],
    "chitester_minimum_fluidization_reynolds": [100000],
    "grace_minimum_fluidization_reynolds": [100000],
    "richardson_zaki_exponent": [10, 0.05], "garside_al_dibouni_exponent": [10],
    "rowe_exponent": [10], "hindered_settling_velocity": [0.05, 0.5, 4.0],
    "expanded_bed_voidage": [0.02, 0.05, 4.0],
    "francis_wall_factor": [0.1], "haberman_sayre_wall_factor": [0.1],
    "munroe_wall_factor": [0.1], "di_felice_wall_factor": [10, 0.1],
    "particle_reynolds_number": [0.01, 0.0001, 1000, 0.001],
    "packed_bed_reynolds_number": [0.01, 0.0001, 1000, 0.001, 0.4],
    "archimedes_number": [0.0001, 2650, 1000, 0.001, 9.80665],
    "dimensionless_diameter": [0.0001, 2650, 1000, 0.001, 9.80665],
    "dimensionless_velocity": [0.01, 2650, 1000, 0.001, 9.80665],
    "stokes_number": [0.01, 0.0001, 2650, 0.001, 0.05],
    "ferguson_church_dimensionless_velocity": [5, 18, 1],
    "ergun_pressure_gradient": [0.001, 0.4, 0.01, 1000, 0.001],
    "kta_pressure_gradient": [0.001, 0.4, 0.01, 1000, 0.001],
    "kozeny_carman_pressure_gradient": [0.001, 0.4, 0.0001, 1000, 0.001],
    "ergun_superficial_velocity": [0.001, 0.4, 10000, 1000, 0.001],
    "stokes_terminal_velocity": [0.00005, 2650, 1000, 0.001, 9.80665],
    "hadamard_rybczynski_factor": [0.5], "hadamard_rybczynski_drag_coefficient": [0.1, 0.5],
    "hadamard_rybczynski_terminal_velocity": [0.00005, 1500, 1000, 0.001, 0.002, 9.80665],
    "haider_levenspiel_shape_drag_coefficient": [100, 0.8], "ganser_drag_coefficient": [100, 0.8],
    "holzer_sommerfeld_drag_coefficient": [100, 0.8, 0.7],
    "tran_cong_drag_coefficient": [100, 0.9, 0.9],
    "stokes_relaxation_time": [0.0001, 2650, 0.001],
    "stokes_transient_velocity": [0.01, 0.001, 0, 0.1],
    "stokes_transient_distance": [0.01, 0.001, 0, 0.1],
}
LAW_EX = {
    "drag_coefficient": ("'schiller_naumann'", 2, 0.0, [100]),
    "settling_velocity": ("'schiller_naumann'", 2, 0.0, [0.0001, 2650, 1000, 0.001, 9.80665]),
}
DRAGSUB = "sub { schiller_naumann_drag_coefficient($_[0]) }"
CB_EX = {
    "terminal_reynolds_number": [100, 1000],
    "terminal_velocity": [0.0001, 2650, 1000, 0.001, 9.80665, 1000],
}


def sn(re, f32):
    return table("schiller_naumann_drag_coefficient", False, [re])


def run(name, f32):
    t = ctypes.c_float if f32 else ctypes.c_double
    if name in LAW_EX:
        _, code, sph, a = LAW_EX[name]
        return ccall(name, f32, [(ctypes.c_int32, code), (t, sph)], a)
    if name in CB_EX:
        return ccall(name, f32, [], CB_EX[name], drag=sn)
    return table(name, f32, EX[name])


def num(x):
    return repr(x) if not isinstance(x, int) else str(x)


def perl_args(name):
    if name in LAW_EX:
        return [LAW_EX[name][0]] + [num(x) for x in LAW_EX[name][3]]
    if name in CB_EX:
        return [num(x) for x in CB_EX[name]] + [DRAGSUB]
    return [num(x) for x in EX[name]]


fsec = {}
for part in re.split(r"^### ", fn_text, flags=re.M)[1:]:
    head, _, body = part.partition("\n")
    body = re.split(r"^#{1,3} ", body, flags=re.M)[0]
    fsec[head.strip("` ")] = body

POS = "It must be more than 0."
FLUID = ["`rho_fluid`: fluid density, in kg/m^3. " + POS, "`mu`: fluid viscosity, in Pa s. " + POS]
PART = ["`rho_particle`: particle density, in kg/m^3. " + POS]
G = "`g`: gravity, in m/s^2. " + POS
WALL = "`wall_ratio`: particle diameter divided by tube diameter (no unit). It must be 0 or more and less than 1."
WRES = "The wall factor (no unit): the speed in the tube divided by the speed in an unbounded fluid."
WFAIL = ["`wall_ratio` is not finite, is below 0, or is 1 or more (`InvalidInput`)."]
BIG = "The result is too large for the number type (`NoValue`)."
BAD = "An input is not finite, or a positive input is 0 or less (`InvalidInput`)."


def E(plain, inputs, result, fails, method):
    return dict(plain=plain, inputs=inputs, result=result, fails=fails, method=method)


EXTRA = {
    "francis_wall_factor": E("Tells you how much a tube wall slows a falling sphere. The answer is a factor from 0 to 1 that you multiply with the speed in an unbounded fluid.", [WALL], WRES, WFAIL, "It uses the Francis form, ((1 - l) / (1 - 0.475 l))^4, where l is `wall_ratio`."),
    "haberman_sayre_wall_factor": E("Tells you how much a tube wall slows a falling sphere, with the Haberman-Sayre form. Use it as a second opinion next to the Francis factor.", [WALL], WRES, WFAIL, "It evaluates the Haberman-Sayre polynomial in l and divides it by 1 - 0.75857 l^5, where l is `wall_ratio`."),
    "munroe_wall_factor": E("Tells you how much a tube wall slows a falling sphere, with the Munroe form. This form is the simplest of the wall factors.", [WALL], WRES, WFAIL, "It gives 1 - l^1.5, where l is `wall_ratio`."),
    "di_felice_wall_factor": E("Tells you how much a tube wall slows a falling sphere, with a form that also depends on the Reynolds number.", ["`re`: the particle Reynolds number (no unit). It must be 0 or more.", WALL], WRES, ["An input is not finite, `re` is below 0, or `wall_ratio` is below 0 or 1 or more (`InvalidInput`)."], "It uses the Di Felice form, ((1 - l) / (1 - 0.33 l))^((3.3 + 0.085 Re) / (1 + 0.1 Re))."),
    "dimensionless_diameter": E("Gives a diameter without a unit, built from the fluid and the particle. Use it to read settling charts that use this diameter.", ["`diameter`: particle diameter, in m. " + POS] + PART + FLUID + [G], "The dimensionless diameter `d*` (no unit).", [BAD, BIG], "It gives d (g rho_fluid |rho_particle - rho_fluid| / mu^2)^(1/3)."),
    "dimensionless_velocity": E("Gives a speed without a unit, built from the fluid and the particle. Use it to read settling charts that use this speed.", ["`velocity`: particle speed, in m/s. It must be finite."] + PART + FLUID + [G], "The dimensionless velocity `w*` (no unit).", [BAD, "The two densities are equal, or the result is too large for the number type (`NoValue`)."], "It gives |v| (rho_fluid^2 / (g mu |rho_particle - rho_fluid|))^(1/3)."),
    "stokes_number": E("Tells you if a particle follows the fluid or goes straight on when the fluid turns. A small number means that the particle follows the fluid.", ["`velocity`: particle speed, in m/s. It must be finite.", "`diameter`: particle diameter, in m. " + POS] + PART + ["`mu`: fluid viscosity, in Pa s. " + POS, "`length`: the size of the obstacle or the pipe, in m. " + POS], "The Stokes number `St` (no unit).", [BAD, BIG], "It gives rho_particle d^2 |v| / (18 mu length)."),
    "ferguson_church_dimensionless_velocity": E("Gives the settling speed of a particle without a unit, from its dimensionless diameter. One formula works for fine and for coarse grains.", ["`d_star`: the dimensionless diameter (no unit). It must be 0 or more.", "`c1`: the constant of the viscous term (no unit). It must be more than 0. Use 18 for a sphere.", "`c2`: the constant of the inertial term (no unit). It must be more than 0. Use 1 for a sphere."], "The dimensionless settling velocity (no unit).", ["An input is not finite, `d_star` is below 0, or `c1` or `c2` is 0 or less (`InvalidInput`).", BIG], "It gives d*^2 / (c1 + sqrt(0.75 c2 d*^3))."),
    "hadamard_rybczynski_factor": E("Gives the factor by which a drop or a bubble has less drag than a solid sphere. The factor is 2/3 for a gas bubble and tends to 1 for a solid sphere.", ["`viscosity_ratio`: viscosity of the drop divided by viscosity of the fluid around it (no unit). It must be 0 or more."], "The factor `f` (no unit), from 2/3 up to less than 1.", ["`viscosity_ratio` is not finite or is below 0 (`InvalidInput`)."], "It gives (2 + 3 k) / (3 (1 + k)), where k is `viscosity_ratio`."),
    "hadamard_rybczynski_drag_coefficient": E("Gives the drag coefficient of a small drop or bubble in slow flow.", ["`re`: the particle Reynolds number (no unit). It must be more than 0 and not more than 1.", "`viscosity_ratio`: viscosity of the drop divided by viscosity of the fluid around it (no unit). It must be 0 or more."], "The drag coefficient `Cd` (no unit).", ["An input is not finite, `re` is 0 or less, or `viscosity_ratio` is below 0 (`InvalidInput`).", "`re` is more than 1 (`OutOfRange`)."], "It multiplies the Stokes drag, 24 / Re, by the Hadamard-Rybczynski factor."),
    "hadamard_rybczynski_terminal_velocity": E("Tells you how fast a small drop or bubble rises or falls at a steady speed in slow flow.", ["`diameter`: drop diameter, in m. " + POS, "`rho_particle`: drop density, in kg/m^3. " + POS] + FLUID + ["`mu_particle`: drop viscosity, in Pa s. It must be 0 or more.", G], "The steady speed, in m/s.", ["An input is not finite or not in its range (`InvalidInput`).", "The Reynolds number of the answer is more than 1 (`OutOfRange`).", BIG], "It gives g d^2 |rho_particle - rho_fluid| / (18 mu f), where f is the Hadamard-Rybczynski factor."),
    "holzer_sommerfeld_drag_coefficient": E("Gives the drag coefficient of a particle that is not round. It uses two shape numbers.", ["`re`: the particle Reynolds number (no unit). It must be more than 0 and not more than 300000.", "`sphericity`: how close the particle is to a sphere (no unit). It must be more than 0 and not more than 1.", "`crosswise_sphericity`: the same measure for the view across the flow (no unit). It must be more than 0 and not more than 1."], "The drag coefficient `Cd` (no unit).", ["An input is not finite or not in its range (`InvalidInput`).", "`re` is more than 300000 (`OutOfRange`).", BIG], "It uses the Holzer-Sommerfeld sum of four terms in Re and the two sphericities."),
    "tran_cong_drag_coefficient": E("Gives the drag coefficient of a particle that is not round. It uses the size of its shadow and how round the shadow is.", ["`re`: the particle Reynolds number (no unit). It must be more than 0 and not more than 1500.", "`diameter_ratio`: diameter of the circle with the same area as the shadow, divided by the diameter of the sphere with the same volume (no unit). It must be more than 0.", "`circularity`: how round the shadow is (no unit). It must be more than 0 and not more than 1."], "The drag coefficient `Cd` (no unit).", ["An input is not finite or not in its range (`InvalidInput`).", "`re` is more than 1500 (`OutOfRange`).", BIG], "It uses the Tran-Cong form: a viscous term in 24 r / Re and an inertial term."),
}

TYPES = {"law": "name, code or array ref", "drag": "code ref"}
FIXES = {
    "InvalidInput": "Correct the input value.",
    "OutOfRange": "Use an input inside the range of the method, or use another function.",
    "NoValue": "Use smaller, or less extreme, input values.",
    "NoConvergence": "Check that the drag function is valid up to `re_max`, or raise `re_max`.",
}
ERRP = "Math::RiceMath::FluidParticles::Error::"


def parse_inputs(bullets):
    out = []
    for b in bullets:
        m = re.match(r"- ?`(\w+)`: (.*)", b.strip())
        name, rest = m.group(1), m.group(2)
        sents = re.split(r"(?<=\.)\s+", rest.strip())
        first = sents[0].rstrip(".")
        limits = " ".join(sents[1:]) or "-"
        unit = "no unit"
        mu_ = re.search(r",? in ([A-Za-z/^ 0-9]+?)$", first)
        if "(no unit)" in first:
            first = first.replace(" (no unit)", "")
        elif mu_:
            unit = mu_.group(1)
            first = first[:mu_.start()]
        out.append((name, TYPES.get(name, "number"), unit, first.strip(" ,"), limits))
    return out


def get(name):
    if name in EXTRA:
        e = EXTRA[name]
        return e["plain"], ["- " + x for x in e["inputs"]], e["result"], e["fails"], e["method"]
    body = fsec[name]
    plain = re.search(r"\*\*In plain words:\*\* (.*?)\n\n", body, re.S).group(1)
    inp = re.search(r"\*\*Inputs:\*\*\n(.*?)\n\n", body, re.S).group(1).split("\n")
    res = re.search(r"\*\*Result:\*\* (.*?)\n\n", body, re.S).group(1)
    fails = [x[2:] for x in re.search(r"\*\*It fails when:\*\*\n(.*?)\n\n", body, re.S).group(1).split("\n")]
    meth = re.search(r"\*\*Method:\*\* (.*?)(\n\n|$)", body, re.S).group(1)
    return plain, inp, res, fails, meth


def errline(f):
    m = re.search(r"\s*\(`(\w+)`\)\.?(.*)$", f)
    if not m:
        return "  - Any error class: " + f.rstrip(".") + ". The error object is thrown unchanged. Correct the drag function."
    return f"  - `{m.group(1)}`: {f[:m.start()].rstrip('.')}. {FIXES[m.group(1)]}"


def section(name):
    plain, inp, res, fails, meth = get(name)
    L = [f"### `{name}`\n", f"**In plain words:** {plain}\n"]
    L.append(f"- **Call:** `{name}(" + ", ".join(ARGS[name]) + f")` in the package `Math::RiceMath::FluidParticles`. The single precision call is `{name}_f32(...)`. Both return one Perl number.")
    L.append("- **Inputs:**\n")
    L.append("  | Name | Type | Unit | Meaning | Limits |\n  |---|---|---|---|---|")
    for n, t, u, mn, lim in parse_inputs(inp):
        L.append(f"  | `{n}` | {t} | {u} | {mn} | {lim} |")
    L.append("")
    L.append(f"- **Result:** a Perl number. {res} The `_f32` form gives the f32 result.")
    L.append("- **Errors:** each error is an object of a class below `Math::RiceMath::FluidParticles::Error` (see [Errors](#errors)). The class name is the name that follows.")
    for f in fails:
        L.append(errline(f))
    try:
        a64, a32 = run(name, False), run(name, True)
    except Err as e:
        raise SystemExit(f"{name}: {e.d.field} {e.d.reason}")
    args = ", ".join(perl_args(name))
    L.append("- **Example:**\n")
    L += ["  ```perl", f"  use Math::RiceMath::FluidParticles qw({name} {name}_f32" + (" schiller_naumann_drag_coefficient" if name in CB_EX else "") + ");",
          f'  printf "%.6g\\n", {name}({args});', f'  printf "%.6g\\n", {name}_f32({args});', "  ```\n",
          "  ```text", "  " + fmt(a64), "  " + fmt(a32), "  ```"]
    L.append(f"- **Method:** {meth}\n")
    return "\n".join(L)


try:
    table("stokes_drag_coefficient", False, [10])
    raise SystemExit("expected an error")
except Err as e:
    kind = e.st & 255
    field, reason = e.d.field.decode(), e.d.reason.decode()
    kname = KINDS[kind]
    ERR = [("class", ERRP + CLASSES[kind]), ("kind_name", kname), ("field", field),
           ("position", str((e.st >> 8) - 1)), ("reason", reason),
           ("message", f"{kname}: {field}: {reason}")]

rep = json.loads((ROOT / "docs/validation-report.json").read_text())
nrows = sum(r["rows"] for r in rep)
w64 = max(r["worst"] for r in rep if r["type"] == "f64")
w32 = max(r["worst"] for r in rep if r["type"] == "f32")

SPHERE_X = ("haider_levenspiel_shape_drag_coefficient", "ganser_drag_coefficient", "holzer_sommerfeld_drag_coefficient", "tran_cong_drag_coefficient", "hadamard_rybczynski_drag_coefficient", "drag_coefficient")
CATS = [
    ("Dimensionless numbers", ["particle_reynolds_number", "packed_bed_reynolds_number", "archimedes_number", "dimensionless_diameter", "dimensionless_velocity", "stokes_number", "ferguson_church_dimensionless_velocity"]),
    ("Drag of a sphere", [n for n in ORDER if n.endswith("_drag_coefficient") and n not in SPHERE_X] + ["hadamard_rybczynski_factor", "hadamard_rybczynski_drag_coefficient"]),
    ("Drag of a particle that is not round", list(SPHERE_X[:4])),
    ("Terminal velocity", ["terminal_reynolds_number", "terminal_velocity", "stokes_terminal_velocity", "hadamard_rybczynski_terminal_velocity"]),
    ("Settling over time", ["stokes_relaxation_time", "stokes_transient_velocity", "stokes_transient_distance"]),
    ("Hindered settling and bed expansion", ["richardson_zaki_exponent", "garside_al_dibouni_exponent", "rowe_exponent", "hindered_settling_velocity", "expanded_bed_voidage", "francis_wall_factor", "haberman_sayre_wall_factor", "munroe_wall_factor", "di_felice_wall_factor"]),
    ("Packed bed pressure drop", ["ergun_pressure_gradient", "kta_pressure_gradient", "kozeny_carman_pressure_gradient", "ergun_superficial_velocity"]),
    ("Minimum fluidization", ["ergun_minimum_fluidization_reynolds", "wen_yu_minimum_fluidization_reynolds", "chitester_minimum_fluidization_reynolds", "grace_minimum_fluidization_reynolds"]),
    ("Choose the drag law", ["drag_coefficient", "settling_velocity"]),
]
placed = [n for _, l in CATS for n in l]
assert sorted(placed) == sorted(ORDER), set(ORDER) ^ set(placed)

example = (ROOT / "perl/examples/example.pl").read_text()
expected = re.search(r"<!-- expected output of perl/examples/example.pl -->\n```text\n(.*?)```", old, re.S).group(1)
desc = re.search(r"## In plain words\n\n(.*?)\n\n", fn_text, re.S).group(1)

P = ["# Math::RiceMath::FluidParticles, for Perl\n", cp.LANG + "\n", desc + "\n",
     "This page is for Perl. The module `Math::RiceMath::FluidParticles` has 49 functions. Each function has a double precision form (f64) and a single precision form (f32). The f32 form has the suffix `_f32`.\n"]
P.append("""## Install

The module is not on CPAN. You build it from a checkout of the repository. These steps work today.

- **Supported versions:** Perl 5.20 or later. The module is version 0.1.1.
- **Platforms:** Linux and macOS. On Windows, you must supply a compatible DLL yourself (see below).
- **Needs:** Rust and Cargo (to build the C library), the Perl module `FFI::Platypus` 2.00 or later, and `Test2::V0` (for the tests only).

From the repository root, build the C library and run the example:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-fluid-particles-capi
perl -Iperl/lib perl/examples/example.pl
```

The module looks for `target/release/libricemath_fluid_particles_capi.so` (Linux) or the `.dylib` file (macOS) in the checkout. To use another library, set `RICEMATH_FLUID_PARTICLES_LIB` to its full path before the first call. If that path does not exist, the module uses the library of the checkout, if it exists.

To install the module on your machine, run `perl Makefile.PL`, `make` and `make install` in the `perl/` folder. Choose a prefix if you need one. The installed module does not contain the C library, so set the full path of the library in `RICEMATH_FLUID_PARTICLES_LIB`. The command `make dist` makes an archive. It uploads nothing.

**Import line.** Nothing is exported by default. Import the functions that you need:

```perl
use Math::RiceMath::FluidParticles qw(stokes_drag_coefficient);
```

You can also call a function with its full package name, for example `Math::RiceMath::FluidParticles::stokes_drag_coefficient(0.1)`.
""")
P.append("## Quick start\n")
P.append("This program prints five results and catches one error. It is the file `perl/examples/example.pl`.\n")
P.append("```perl\n" + example.rstrip("\n") + "\n```\n")
P.append("<!-- expected output of perl/examples/example.pl -->\n```text\n" + expected + "```\n")
P.append("This second program shows the error object in full. The input `10` is too large for the Stokes law.\n")
P.append("""```perl
use strict;
use warnings;
use Math::RiceMath::FluidParticles qw(stokes_drag_coefficient);

my $value = eval { stokes_drag_coefficient(10) };
my $error = $@;
if ( ref $error && $error->isa('Math::RiceMath::FluidParticles::Error') ) {
    print 'class: ',     ref $error,        "\\n";
    print 'kind_name: ', $error->kind_name, "\\n";
    print 'field: ',     $error->field,     "\\n";
    print 'position: ',  $error->position,  "\\n";
    print 'reason: ',    $error->reason,    "\\n";
    print "message: $error\\n";
}
```
""")
P.append("```text\n" + "\n".join(f"{k}: {v}" for k, v in ERR) + "\n```\n")
P.append("## Functions\n")
P.append("Use SI units in all inputs: metres, kilograms, seconds and pascals. Inputs must be finite and inside the range of the method. The functions never extrapolate. The unsuffixed name uses C `double`. The `_f32` name rounds the inputs to C `float`, computes in f32 and returns the result as a Perl number.\n")
P.append("| Function | Arguments | Result |\n|---|---|---|")
for n, a, r in rows:
    P.append(f"| [`{n}`](#{n}), `{n}_f32` | `({a})` | {r} |")
P.append("")
P.append("""**The `law` argument.** `drag_coefficient` and `settling_velocity` take a drag law. The `law` is a name, an integer code from 0 to 11, or an array reference `[name, sphericity]`. The codes in order are `stokes`, `oseen`, `schiller_naumann`, `clift_gauvin`, `haider_levenspiel`, `morrison`, `cheng`, `khan_richardson`, `swamee_ojha`, `rouse`, `haider_levenspiel_shape` and `ganser`. The last two need a sphericity, for example `['ganser', 0.8]`. A wrong law name throws an ordinary Perl exception.

**The `drag` argument.** `terminal_reynolds_number` and `terminal_velocity` take a Perl code reference as last argument. The code reference takes Re and returns Cd, for example `sub { stokes_drag_coefficient($_[0]) }`. It must be valid for every Re up to `re_max`. If the code reference dies, the module catches the exception at the library boundary and throws it again, unchanged, when the C call returns. For an f32 solve, give an f32 drag function if you want f32 arithmetic inside the callback.
""")
for cat, names in CATS:
    P.append(f"## {cat}\n")
    for n in names:
        P.append(section(n))
P.append("""## Errors

A failure in the C library throws an object. Its class is below `Math::RiceMath::FluidParticles::Error`. Catch it with `eval`. Save `$@` at once, because the next statement can change it. Then test it with `ref` and `isa`.

```perl
my $value = eval { stokes_drag_coefficient(10) };
my $error = $@;
if ( ref $error && $error->isa('Math::RiceMath::FluidParticles::Error::OutOfRange') ) {
    print 'out of range: ', $error->field, "\\n";
}
```

The classes are:

- `InvalidInput`: an input is not finite or not allowed (for example, 0 for a diameter).
- `OutOfRange`: an input is outside the range where the method is valid.
- `NoValue`: the result cannot be shown in the number type, for example when it is too large.
- `NoConvergence`: the solver did not find an answer.
- `NullPointer`, `Panic` and `UnknownError`: internal failures. You should not see them.
- `LibraryNotFound`: the C library is not found. Build it, or set `RICEMATH_FLUID_PARTICLES_LIB`.

The object has these fields. Call each one as a method.

| Field | Meaning |
|---|---|
| `status` | The status number of the C call. `LibraryNotFound` has none. |
| `kind` | The kind of error, 1 to 7. |
| `kind_name` | The kind as text, for example `out_of_range`. |
| `field` | The name of the input that caused the error. |
| `reason` | A sentence that says what is wrong. |
| `position` | The zero-based position of the input in the C call, or -1. |
| `expected`, `found`, `index`, `expected_value`, `found_value` | More detail. These are `undef` unless the library sets them. |

An error object turns into its message when you print it. Each call has its own error detail. The module stores no shared last error. A wrong argument count or an unknown law name throws an ordinary Perl exception (a string), not an error object. Do not assume that every caught exception is an error object.

## Number types

Every function has two forms.

- The unsuffixed name computes in C `double` (f64). Its result is a Perl number.
- The `_f32` name rounds each input to C `float`, computes in f32 and returns the f32 result as a Perl number. The result has about 7 correct digits.

Perl numbers are doubles. An f32 result is exact as a double, but it is only as close to the true value as f32 allows.

""")
P.append(f"""## Accuracy

The Perl module contains no formulas. It calls the C library, which is built from the Rust core. So the Perl numbers have the same bits as the Rust numbers.

The core was compared with reference values from an independent high-precision calculation. The report `docs/validation-report.json` lists {nrows} test rows in all. For each function and number type, it gives the largest error in units of `eps * scale`, where `eps` is the rounding step of the number type. The largest error over all functions is {w64:.3g} units for f64 and {w32:.3g} units for f32. The Perl tests also replay the reference values through the module and compare the results with the core.

[The full report](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/validation-report.json)

## Release notes

Newest first. This list holds only what a Perl user can see. The [full CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-particles/blob/main/CHANGELOG.md) has more.

### 0.1.1 (2026-12-13)

- The Perl module `Math::RiceMath::FluidParticles` 0.1.1 is in the `perl/` folder. It is not on CPAN. You build it from a checkout.
- It has 49 functions. Each has an f64 form and an f32 form.
- It calls the C library, which is built from the Rust core.

### 0.1.0 (2026-12-08)

- First release of the Rust crate on crates.io. The Perl module did not exist yet.

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-fluid-particles/issues).

## Technical notes

These notes are for people who work on the module.

- The module uses FFI::Platypus to call the shared C library in `capi/`. It has no replacement formulas. FFI::Platypus 2.00 or later is the only run-time dependency.
- The test `perl/t/20-docs.t` checks this page. It compares the first Perl block with `perl/examples/example.pl`, runs every Perl block that a text block follows and compares the output, and checks that the page names every export.
- Run `nice -n 10 tools/gate.sh` from the repository root. The gate builds the C library, checks every Perl source with `perl -c`, checks the POD with `podchecker -warnings -warnings`, runs perlcritic at severity 3 with `perl/.perlcriticrc`, and compares perltidy output using `perl/.perltidyrc`. A necessary lint exception uses the form `## no critic (Policy::Name) -- reason` on the smallest scope.
- The prove step runs every test under `perl/t/` with `-I perl/lib`. The gate supplies `RICEMATH_FLUID_PARTICLES_LIB` and `RICEMATH_FLUID_PARTICLES_RESULTS` for the replay test. The binding tests skip with a reason if FFI::Platypus or Test2::V0 is missing. To run the document and archive checks only, after you build the library:

```sh
prove -I perl/lib perl/t/20-docs.t perl/t/21-dist.t
```

- `21-dist.t` copies `perl/` to a temporary folder outside the checkout and runs `perl Makefile.PL`, `make distcheck` and `make dist`. It checks the archive for the example and both tests. It skips with a reason when `make` is missing. All build products stay in the temporary folder.
- See the [C API](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/c-api.md) and the files in `spec/` for the exact limits of each function.

""")
P.append(cp.FOOT + "\n")
(ROOT / "docs/perl.md").write_text("\n".join(P))
