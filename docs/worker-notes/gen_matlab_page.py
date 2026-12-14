"""Helper of the task FPART-PAGES-8-MATLAB: writes docs/matlab.md from functions.md and the old page.

Example results come from the C library (same bits as the MEX gateway), never typed by hand.
Run: python3 -I docs/worker-notes/gen_matlab_page.py <work tree root>
"""
import ctypes as ct
import os
import re
import subprocess
import sys

ROOT = sys.argv[1]
os.chdir(ROOT)
os.environ["RICEMATH_FLUID_PARTICLES_LIB"] = ROOT + "/target/release/libricemath_fluid_particles_capi.so"
sys.path.insert(0, ROOT + "/python")
sys.path.insert(0, ROOT + "/tools")
import check_pages as cp  # noqa
import pyrmathfluidparticles as pyr  # noqa

LIB = ct.CDLL(os.environ["RICEMATH_FLUID_PARTICLES_LIB"])
LIB.rm_fluidparticles_version.restype = ct.c_char_p
BASE = cp.BASE
old = subprocess.run(["git", "show", "b2a72fa9:docs/matlab.md"], capture_output=True, text=True, check=True).stdout
fn_text = open("docs/pages/functions.md", encoding="utf-8").read()
names = subprocess.run(["python3", "-I", "tools/matlab/gen_mex.py", "--list"], capture_output=True, text=True, check=True).stdout.split()

secs = {}
for part in re.split(r"^### ", fn_text, flags=re.M)[1:]:
    head, _, body = part.partition("\n")
    body = re.split(r"^#{1,3} |^---$", body, flags=re.M)[0]
    n = head.strip("`").strip()
    d = {"plain": re.search(r"\*\*In plain words:\*\* (.*)", body).group(1)}
    ins = re.search(r"\*\*Inputs:\*\*\n((?:- .*\n)+)", body)
    d["inputs"] = re.findall(r"^- `(\w+)`: (.*)$", ins.group(1), re.M)
    d["result"] = re.search(r"\*\*Result:\*\* (.*)", body).group(1)
    fl = re.search(r"\*\*It fails when:\*\*\n((?:- .*\n?)+)", body)
    d["fails"] = [x[2:] for x in fl.group(1).strip().split("\n")]
    d["method"] = re.search(r"\*\*Method:\*\* (.*)", body).group(1)
    secs[n] = d

A = {
    "re": ("none", "particle Reynolds number", "finite and more than 0; inside the range of the method"),
    "ar": ("none", "Archimedes number", "finite and 0 or more"),
    "diameter": ("m", "particle diameter", "finite and more than 0"),
    "rho_particle": ("kg/m^3", "particle density", "finite and more than 0"),
    "rho_fluid": ("kg/m^3", "fluid density", "finite and more than 0"),
    "mu": ("Pa s", "fluid viscosity", "finite and more than 0"),
    "g": ("m/s^2", "gravity", "finite and more than 0"),
    "velocity": ("m/s", "speed", "finite"),
    "length": ("m", "length of the obstacle", "finite and more than 0"),
    "wall_ratio": ("none", "particle diameter divided by tube diameter", "finite, 0 or more, less than 1"),
    "viscosity_ratio": ("none", "particle viscosity divided by fluid viscosity", "finite and 0 or more"),
    "mu_particle": ("Pa s", "viscosity of the fluid inside the particle", "finite and 0 or more"),
    "sphericity": ("none", "sphericity", "finite, more than 0, 1 or less"),
    "crosswise_sphericity": ("none", "crosswise sphericity", "finite, more than 0, 1 or less"),
    "diameter_ratio": ("none", "area diameter divided by nominal diameter", "finite and more than 0"),
    "circularity": ("none", "circularity", "finite, more than 0, 1 or less"),
    "height": ("m", "bed height", "finite and more than 0"),
    "height0": ("m", "bed height at the start", "finite and more than 0"),
    "voidage0": ("none", "voidage at the start", "more than 0, less than 1"),
    "voidage": ("none", "voidage", "more than 0, less than 1"),
    "d_star": ("none", "dimensionless diameter", "finite and 0 or more"),
    "c1": ("none", "first coefficient", "finite and more than 0"),
    "c2": ("none", "second coefficient", "finite and more than 0"),
}
DRAG = "Gives the drag coefficient of a sphere with the fit of {0}. Use it to compare drag laws."
FLU = "Gives the Reynolds number at which a bed starts to fluidize, with the fit of {0}."
WALL = "Gives the factor by which a tube wall slows a falling sphere, with the formula of {0}. 1 means no effect."
CD = "The drag coefficient `Cd` (no unit)."
QF = "It solves Re = c2 Ar / (sqrt(c1^2 + c2 Ar) + c1) with the constants of {0}."
X = {
    "almedeij_drag_coefficient": (DRAG.format("Almedeij"), CD, "It evaluates a smooth blend of four fitted terms.", "re"),
    "ceylan_drag_coefficient": (DRAG.format("Ceylan"), CD, "It evaluates the fit of Ceylan, a sum of power and exponential terms.", "re2"),
    "engelund_hansen_drag_coefficient": (DRAG.format("Engelund and Hansen"), CD, "It computes 24/Re + 1.5.", "re"),
    "graf_drag_coefficient": (DRAG.format("Graf"), CD, "It computes 24/Re + 7.3/(1 + sqrt(Re)) + 0.25.", "re"),
    "mikhailov_freire_drag_coefficient": (DRAG.format("Mikhailov and Freire"), CD, "It evaluates a ratio of two polynomials in Re, divided by Re.", "re"),
    "hadamard_rybczynski_factor": ("Gives the factor by which a fluid sphere, such as a bubble or a drop, drags less than a solid sphere.", "The factor (no unit). It is 1 for a solid sphere.", "It computes (2 + 3 k) / (3 (1 + k)), with k the viscosity ratio.", "hr0"),
    "hadamard_rybczynski_drag_coefficient": ("Gives the drag coefficient of a fluid sphere in slow flow, such as a bubble or a drop.", CD, "It multiplies the Stokes value 24/Re by the Hadamard-Rybczynski factor.", "hr"),
    "hadamard_rybczynski_terminal_velocity": ("Gives the steady speed of a fluid sphere, such as a bubble or a drop, in slow flow.", "The steady speed, in m/s.", "It computes g d^2 |density difference| / (18 mu f), with f the Hadamard-Rybczynski factor.", "hr2"),
    "holzer_sommerfeld_drag_coefficient": ("Gives the drag coefficient of a particle that is not round, with the fit of Holzer and Sommerfeld.", CD, "It sums four terms of the Holzer-Sommerfeld fit, with the two sphericities.", "shape"),
    "tran_cong_drag_coefficient": ("Gives the drag coefficient of a particle that is not round, with the fit of Tran-Cong.", CD, "It evaluates the Tran-Cong fit with the area diameter and the circularity.", "shape2"),
    "richardson_minimum_fluidization_reynolds": (FLU.format("Richardson"), "The Reynolds number at minimum fluidization (no unit).", QF.format("Richardson"), "ar"),
    "saxena_vogel_minimum_fluidization_reynolds": (FLU.format("Saxena and Vogel"), "The Reynolds number at minimum fluidization (no unit).", QF.format("Saxena and Vogel"), "ar"),
    "babu_minimum_fluidization_reynolds": (FLU.format("Babu"), "The Reynolds number at minimum fluidization (no unit).", QF.format("Babu"), "ar"),
    "thonglimp_minimum_fluidization_reynolds": (FLU.format("Thonglimp"), "The Reynolds number at minimum fluidization (no unit).", QF.format("Thonglimp"), "ar"),
    "wen_yu_voidage_inertial": ("Gives the voidage of a bed at minimum fluidization when inertia rules the flow, with the Wen-Yu fit.", "The voidage (no unit).", "It computes (1.75 * 0.0408 / sphericity)^(1/3).", "sph"),
    "wen_yu_voidage_viscous": ("Gives the voidage of a bed at minimum fluidization when viscosity rules the flow, with the Wen-Yu fit.", "The voidage (no unit).", "It solves 150 (1 - e) 0.0408 = 2 * 33.7 * sphericity^2 * e^3 for the voidage e.", "sph"),
    "fluidized_bed_pressure_drop": ("Gives the pressure that a fluidized bed loses. The weight of the bed in the fluid sets this pressure.", "The pressure drop, in Pa.", "It computes height (1 - voidage) (rho_particle - rho_fluid) g.", "bed"),
    "bed_height_at_voidage": ("Gives the height of a bed after it expands to a new voidage. The mass of grains stays the same.", "The bed height, in m.", "It computes height0 (1 - voidage0) / (1 - voidage).", "bed2"),
    "francis_wall_factor": (WALL.format("Francis"), "The wall factor (no unit).", "It computes ((1 - l) / (1 - 0.475 l))^4, with l the wall ratio.", "wall"),
    "haberman_sayre_wall_factor": (WALL.format("Haberman and Sayre"), "The wall factor (no unit).", "It evaluates a polynomial in l divided by 1 - 0.75857 l^5, with l the wall ratio.", "wall"),
    "munroe_wall_factor": (WALL.format("Munroe"), "The wall factor (no unit).", "It computes 1 - l^1.5, with l the wall ratio.", "wall"),
    "di_felice_wall_factor": (WALL.format("Di Felice"), "The wall factor (no unit).", "It computes ((1 - l) / (1 - 0.33 l))^e, with e a function of Re.", "wall2"),
    "dimensionless_diameter": ("Gives the diameter of a particle as a number with no unit. It compares the particle with the flow that gravity makes.", "The dimensionless diameter (no unit).", "It computes d (g rho_fluid |density difference| / mu^2)^(1/3).", "set"),
    "dimensionless_velocity": ("Gives the speed of a particle as a number with no unit. It compares the speed with the flow that gravity makes.", "The dimensionless velocity (no unit).", "It computes |v| (rho_fluid^2 / (g mu |density difference|))^(1/3).", "set2"),
    "stokes_number": ("Tells you how well a particle follows the fluid around an obstacle. A small number means that it follows well.", "The Stokes number (no unit).", "It computes rho_particle d^2 |v| / (18 mu length).", "set"),
    "ferguson_church_dimensionless_velocity": ("Gives the settling speed of a particle as a number with no unit, with the law of Ferguson and Church.", "The dimensionless velocity (no unit).", "It computes d*^2 / (c1 + sqrt(0.75 c2 d*^3)).", "fc"),
}
ERR = {
    "InvalidInput": ("invalid_input", "Give a finite value that is inside the limits of the input."),
    "OutOfRange": ("out_of_range", "Use an input inside the range of the method."),
    "NoValue": ("no_value", "Use smaller values, so that the result fits the number type."),
}
NV = "The result is too large for the number type (`NoValue`)."
EXTRA_ERR = {
    "re": ["An input is not finite, or `re` is 0 or less (`InvalidInput`, named `re`).", "`re` is above the range of the method (`OutOfRange`).", NV],
    "re2": ["An input is not finite, or `re` is 0 or less (`InvalidInput`, named `re`).", "`re` is below 0.1 or above 1e6 (`OutOfRange`).", NV],
    "hr0": ["`viscosity_ratio` is not finite or is less than 0 (`InvalidInput`).", NV],
    "hr": ["An input is not finite, or `viscosity_ratio` or `re` is outside its limits (`InvalidInput`).", "`re` is above 1 (`OutOfRange`).", NV],
    "hr2": ["An input is not finite or is outside its limits (`InvalidInput`).", "The Reynolds number of the answer is above 1 (`OutOfRange`).", NV],
    "shape": ["An input is not finite, or a sphericity is outside its limits (`InvalidInput`).", "`re` is above 3e5 (`OutOfRange`).", NV],
    "shape2": ["An input is not finite, or `diameter_ratio` or `circularity` is outside its limits (`InvalidInput`).", "`re` is above 1500 (`OutOfRange`).", NV],
    "ar": ["`ar` is not finite or is less than 0 (`InvalidInput`, named `ar`).", NV],
    "sph": ["`sphericity` is not finite, or is outside its limits (`InvalidInput`, named `sphericity`).", NV],
    "bed": ["An input is not finite or is outside its limits, or `rho_particle` is not above `rho_fluid` (`InvalidInput`).", NV],
    "bed2": ["An input is not finite or is outside its limits (`InvalidInput`).", NV],
    "wall": ["`wall_ratio` is not finite, or is less than 0, or is 1 or more (`InvalidInput`, named `wall_ratio`)."],
    "wall2": ["`re` or `wall_ratio` is not finite or is outside its limits (`InvalidInput`)."],
    "set": ["An input is not finite, or is 0 or less (`InvalidInput`).", NV],
    "set2": ["An input is not finite, or is 0 or less (`InvalidInput`).", "The two densities are equal, so the result has no value (`NoValue`)."],
    "fc": ["An input is not finite, or `d_star` is less than 0, or a coefficient is 0 or less (`InvalidInput`).", NV],
}
VAL = {
    "re": "10", "ar": "1000", "diameter": "1e-4", "rho_particle": "2650", "rho_fluid": "1000", "mu": "1e-3",
    "g": "9.81", "velocity": "0.01", "length": "0.01", "wall_ratio": "0.1", "viscosity_ratio": "0.5",
    "mu_particle": "1e-5", "sphericity": "0.8", "crosswise_sphericity": "0.7", "diameter_ratio": "1",
    "circularity": "0.9", "height": "0.5", "height0": "0.5", "voidage0": "0.4", "voidage": "0.45",
    "d_star": "5", "c1": "18", "c2": "1", "v_terminal": "0.1", "n": "4.65", "time": "0.001", "tau": "0.002",
    "v0": "0", "gradient": "1000", "re_max": "1", "law": "2",
}
OVR = {
    "stokes_terminal_velocity": {"diameter": "2e-5"},
    "hadamard_rybczynski_drag_coefficient": {"re": "0.5"},
    "hadamard_rybczynski_terminal_velocity": {"diameter": "2e-5"},
    "drag_coefficient": {"sphericity": "1"},
    "settling_velocity": {"sphericity": "1", "diameter": "2e-5"},
    "terminal_reynolds_number": {"ar": "0.5"},
    "terminal_velocity": {"diameter": "2e-5"},
    "oseen_drag_coefficient": {"re": "0.5"},
    "stokes_drag_coefficient": {"re": "0.5"},
    "ergun_pressure_gradient": {"diameter": "1e-3"},
    "kta_pressure_gradient": {"diameter": "1e-3", "voidage": "0.4"},
    "kozeny_carman_pressure_gradient": {"diameter": "1e-3", "velocity": "0.001"},
    "ergun_superficial_velocity": {"diameter": "1e-3"},
    "packed_bed_reynolds_number": {"diameter": "1e-3"},
}
SPEC_DRAG = "@(re) 24 ./ re"


def fmt(x):
    return "%.12g" % x


def sig_of(name):
    s = re.search(r"`%s\(([^)]*)\)`" % name, old).group(1)
    return [a.strip() for a in s.split(",")] if s.strip() else []


def run_example(name):
    args = sig_of(name)
    ov = OVR.get(name, {})
    vals = {a: ov.get(a, VAL.get(a)) for a in args if a != "drag"}
    txt = [SPEC_DRAG if a == "drag" else vals[a] for a in args]
    if name in ("terminal_velocity", "terminal_reynolds_number"):
        py = [float(vals[a]) for a in args if a != "drag"]
        return ", ".join(txt), fmt(getattr(pyr, name)(lambda r: 24.0 / r, *py))
    if name in ("drag_coefficient", "settling_velocity"):
        py = [int(vals["law"])] + [float(vals[a]) for a in args[1:]]
        return ", ".join(txt), fmt(getattr(pyr, name)(*py))
    f = getattr(LIB, "rm_fluidparticles_" + name)
    f.restype = ct.c_int32
    f.argtypes = [ct.c_double] * len(args) + [ct.POINTER(ct.c_double), ct.c_void_p]
    out = ct.c_double()
    det = ct.create_string_buffer(256)
    st = f(*[float(vals[a]) for a in args], ct.byref(out), det)
    if st != 0:
        raise SystemExit("example fails: %s status %d args %s" % (name, st, txt))
    return ", ".join(txt), fmt(out.value)


def cap(s):
    return s[:1].upper() + s[1:]


def inputs_table(args, d):
    rows = ["| Name | Class and size | Unit | Meaning | Limits |", "|---|---|---|---|---|"]
    cls = "double or single, scalar or array"
    by = dict(d["inputs"]) if d else {}
    for a in args:
        if a == "drag":
            rows.append("| `drag` | function handle | none | Your drag function. It takes `re` and returns `Cd`. | It must return a real scalar. |")
        elif a == "law":
            rows.append("| `law` | double, scalar or array | none | The drag law code (see the list of codes above). | An integer from 0 to 11. |")
        elif a in by:
            first, _, rest = by[a].partition(". ")
            m = re.search(r",? in ([^.]*?)$", first)
            unit = "none"
            if m:
                unit = m.group(1)
                first = first[: m.start()]
            first = re.sub(r" \(no unit\)", "", first)
            rows.append("| `%s` | %s | %s | %s | %s |" % (a, cls, unit, cap(first.rstrip(".")), rest.rstrip(".") if rest else "none"))
        else:
            u, mean, lim = A[a]
            rows.append("| `%s` | %s | %s | %s | %s |" % (a, cls, u, cap(mean), lim))
    return "\n".join(rows)


def error_lines(d, key):
    out = []
    for ln in (d["fails"] if d else EXTRA_ERR[key]):
        ln = ln if ln.endswith(".") else ln + "."
        m = re.search(r"\(`?(InvalidInput|OutOfRange|NoValue)", ln)
        if m:
            ident, fix = ERR[m.group(1)]
            out.append("  - %s Identifier: `ricemath:fluidparticles:%s`. To fix it: %s" % (ln, ident, fix))
        else:
            out.append("  - %s The function rethrows the error of your function." % ln)
    return "\n".join(out)


def section(name):
    d = secs.get(name)
    args = sig_of(name)
    if d:
        plain, result, method, key = d["plain"], d["result"], d["method"], None
    else:
        plain, result, method, key = X[name]
    ex_args, ex_out = run_example(name)
    call = ", ".join(args)
    L = ["### `%s`" % name, "", "- **In plain words:** " + plain,
         "- **Call:** `out = ricemath.fluidparticles.%s(%s)` or `[out, err] = ricemath.fluidparticles.%s(%s)`" % (name, call, name, call),
         "- **Inputs:**", "", inputs_table(args, d), "",
         "- **Result:** `out` is a real array with the shape of the inputs. Its class is `double`, or `single` when an input is `single`. " + result,
         "- **Errors:** with one output, the call throws the error. With two outputs, the error is in `err` (see [Errors](#errors)).",
         error_lines(d, key),
         "- **Example:**", "", "```matlab",
         "fprintf('%%.12g\\n', ricemath.fluidparticles.%s(%s));" % (name, ex_args), "```", "", "```text", ex_out, "```", "",
         "- **Method:** " + method, ""]
    return "\n".join(L)


def section_version():
    v = LIB.rm_fluidparticles_version().decode()
    return "\n".join(["### `version`", "", "- **In plain words:** Tells you which version of the library you use.",
                      "- **Call:** `out = ricemath.fluidparticles.version()`", "- **Inputs:** none.",
                      "- **Result:** a char row vector, such as `0.1.1`.",
                      "- **Errors:** none. It accepts one output and has no error form.",
                      "- **Example:**", "", "```matlab", "disp(ricemath.fluidparticles.version())", "```", "", "```text", v, "```", "",
                      "- **Method:** It returns the version text of the C library.", ""])


order = [n for n in secs if n in names] + [n for n in names if n not in secs]
fsec = [section(n) for n in order] + [section_version()]
plain_para = re.search(r"## In plain words\n\n(.*?)\n\n", fn_text, re.S).group(1)
index_rows = ["| Function | What it does |", "|---|---|"]
for n in order + ["version"]:
    p = secs[n]["plain"] if n in secs else (X[n][0] if n in X else "Tells you which version of the library you use.")
    index_rows.append("| [`%s`](#%s) | %s |" % (n, n, p.split(". ")[0].rstrip(".") + "."))
law_text = old[old.index("`drag_coefficient` and `settling_velocity` take"): old.index("The C status helpers")].strip()
quick = old[old.index("```matlab"):].rstrip()

tech = "## Technical notes\n\n### Build and package\n\n"
tech += old[old.index("## Build with Octave"): old.index("## API")].replace("## Build with", "#### Build with").rstrip() + "\n\n"
tech += ("### How the binding works\n\nThe binding calls the Rust core through the C library and one MEX gateway. Each C export is named "
         "`rm_fluidparticles_<function>`, with `_f32` for single precision. The C status helpers `rm_fluidparticles_error_kind` and "
         "`rm_fluidparticles_error_kind_name` have no public MATLAB wrapper; use the `status` and `kind_name` fields of `err`. "
         "The list of numerical functions comes from `python3 -I tools/matlab/gen_mex.py --list`. Domains and ranges are in "
         "[the C API](%sdocs/c-api.md).\n\n" % BASE)
tech += ("The `ctx` pointer of the C callbacks is managed by the gateway and is not a MATLAB argument. Failed array calls return no "
         "partial result. Calls hold no shared error state. The status code holds the kind in its low byte and, when known, the C "
         "argument position in its high bits; see the [C error details](%sdocs/c-api.md#status-and-caller-owned-details).\n\n" % BASE)
tech += old[old.index("## Bits"): old.index("## Example")].replace("## Bits", "### Bits").replace("## Lint and tests", "### Lint and tests").rstrip() + "\n"
tech += "\nThe tests run each example of this page: `matlab/tests/test_docs.m` runs the code block and compares its output with the text block after it.\n"

page = f"""# ricemath.fluidparticles, for MATLAB and Octave

{cp.LANG}

{plain_para}

This page is for MATLAB and Octave. The functions are in the package `ricemath.fluidparticles`. Units are SI: metres, kilograms and seconds. In a table, `none` means that the value has no unit.

## Install

The package is not in a package registry. You build it from a checkout of this repository. These steps are for Linux. MATLAB on other platforms needs its own linker flags.

- **Supported versions:** Octave 8.0.0 or newer, or MATLAB (the build uses the `-R2018a` API).
- **You need:** a C compiler, Rust with Cargo, Python 3, and `mkoctfile` (Octave) or `mex` (MATLAB).
- **Tests:** the gate tests Octave. MATLAB needs a MATLAB licence that the gate does not have, so the MATLAB build and `checkcode` are steps for the owner.

Build the MEX file with Octave, from the repository root:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-fluid-particles-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_fluid_particles_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_fluidparticles_mex.mex
```

Then install the package in Octave and load it:

```octave
root = pwd();
addpath(fullfile(root, 'matlab/src'), fullfile(root, 'matlab/generated'), ...
        fullfile(root, 'target/matlab'));
addpath(fullfile(root, 'matlab/pkg'));
archive = build_pkg(tempname(), fullfile(root, 'target/matlab/ricemath_fluidparticles_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-fluidparticles');
```

In MATLAB, build the MEX file with `mex` (see Build with MATLAB in the Technical notes). Then use `addpath`. MATLAB does not use the package archive.

The import line is the call prefix. Write `ricemath.fluidparticles.` before each function name. In a new Octave session, run `pkg load ricemath-fluidparticles` first.

## Quick start

This program prints five results and one error. It is the file [matlab/examples/example.m]({BASE}matlab/examples/example.m).

{quick}

This program catches an error. A call with one output throws an error. The field `identifier` names the kind of error.

```matlab
try
    ricemath.fluidparticles.stokes_drag_coefficient(0);
catch err
    disp(err.identifier);
end
```

```text
ricemath:fluidparticles:invalid_input
```

## Functions

Each function has its own section. This index gives the first sentence of each description.

{chr(10).join(index_rows)}

### Calls, arrays and drag laws

- Write `ricemath.fluidparticles.` before each call. Give the arguments in the order of the **Call** line.
- Inputs are real, full numeric or logical arrays. A scalar broadcasts to the shape of the other inputs. Arrays must share exactly one shape, and the result has this shape. An empty array gives an empty array.
- `terminal_reynolds_number` and `terminal_velocity` take a function handle `drag(re)` that returns a real scalar drag coefficient. Choose `re_max` inside the valid range of your drag law. An exception in your function is thrown again after the C code returns, also with two outputs. A result of the wrong type gives the error `ricemath:fluidparticles:callback_error`.
- {law_text}
- Single precision: pass `single` values to get a `single` result from any function below. See [Number types](#number-types).

{chr(10).join(fsec)}
## Errors

A call has two forms.

- `out = ricemath.fluidparticles.<function>(...)` returns the value. On an error, it throws an error. The `identifier` is `ricemath:fluidparticles:<kind>`, and the `message` is the text of the Rust error. Catch it with `try` and `catch err`.
- `[out, err] = ricemath.fluidparticles.<function>(...)` returns `err = []` on success. On an error of the library, it returns `out = []` and the struct `err`.

Fields of `err`:

| Field | Meaning |
|---|---|
| `status`, `code` | The C status code. Both are equal. |
| `kind_name` | The name of the kind of error. |
| `set` | A mask. It tells which optional numeric fields are present. |
| `field` | The name of the input, or empty. |
| `reason` | The reason, from the core. |
| `message` | The complete text of the Rust error. |
| `expected`, `found`, `index` | `uint64` fields. They are present only when their mask bits are set. |
| `expected_value`, `found_value` | `double` fields. They are present only when their mask bits are set. |

The identifiers of errors from the library end with `invalid_input`, `out_of_range`, `no_value`, `no_convergence`, `null_pointer`, `panic` or `unknown_error`. The current errors of the core have no numeric fields.

Misuse of the binding throws an error in both forms:

- `invalid_argument`: an input of the wrong type, or the wrong number of arguments.
- `size_mismatch`: arrays with shapes that do not fit.
- `unknown_function`: a gateway name that does not exist.
- `callback_error`: your drag function returned a value of the wrong type.

All use the prefix `ricemath:fluidparticles:`. `version()` accepts one output and has no error form.

Difference between MATLAB and Octave: the calls and the error identifiers are the same. The package install (`pkg`) exists in Octave only. In MATLAB, you use `addpath`.

## Number types

- Inputs are `double` or `single`. Integer and logical inputs are accepted and count as `double`.
- If any input is `single`, the call uses single precision (`f32`) for all floating inputs, and the result is `single`. Otherwise, it uses `double` (`f64`).
- Complex, sparse and non-numeric inputs are rejected with `ricemath:fluidparticles:invalid_argument`.
- Each element calls the Rust core. The gateway keeps the bits of `double`. It widens `single` exactly, and it restores `single` for the result.

## Accuracy

The [validation report]({BASE}docs/validation-report.json) covers 36 functions, each in `f64` and in `f32`. It checks 4322 reference cases. 1196 of them are error cases. The largest error is 39.34, in units of `eps * scale` (`khan_richardson_drag_coefficient`, `f64`). Some coefficients come from the commonly quoted forms of the formulas. They are not yet checked against their papers.

The MATLAB and Octave tests replay the reference cases through the binding. They check both number types against the native Rust results, including error codes, fields and reasons.

## Release notes

Newest first. This list holds what a MATLAB or Octave user can see. The full list is in [CHANGELOG.md]({BASE}CHANGELOG.md).

### 0.1.1 (2026-12-13)

- The package `ricemath.fluidparticles` builds the archive `ricemath-fluidparticles-0.1.1.tar.gz`. You build it from a checkout. It is not in a package registry.
- The C library has a static and a shared build. Each function exists in `f64` and in `f32`. The package uses them through one MEX gateway.

### 0.1.0 (2026-12-08)

- First release of the Rust crate `ricemath-fluid-particles` on crates.io. The MATLAB and Octave package builds on it.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-fluid-particles/issues).

{tech}
{cp.FOOT}
"""
open("docs/matlab.md", "w", encoding="utf-8").write(page)
print("ok", len(page))
