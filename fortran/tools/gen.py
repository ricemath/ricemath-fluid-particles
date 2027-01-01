"""Generate the Fortran iso_c_binding package from the C header.

Run from the repository root:

    python3 -I fortran/tools/gen.py
    python3 -I fortran/tools/gen.py --check

The check writes the same sources to a temporary directory and compares them.
It does not rewrite fortran/README.md, which holds the example output.
"""

import importlib.util
import pathlib
import re
import sys
import tempfile
from typing import Any

ROOT = pathlib.Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi" / "include" / "ricemath_fluidparticles.h"
UNCERTAIN_HEADER = ROOT / "capi" / "include" / "ricemath_fluid_particles_uncertain.h"
FUNCTIONS = ROOT / "docs" / "pages" / "functions.md"

# The owner limit is 50 new functions per task. The measured layer covers the first
# MEASURED_LIMIT in-scope functions in header order (plus three shared helpers); the rest follow
# in a continuation task.
MEASURED_LIMIT = 44
# Functions after the first MEASURED_LIMIT that also have a measured form.
MEASURED_MORE = frozenset((
    "bubble_drag_coefficient_tomiyama_clean", "bubble_drag_coefficient_tomiyama_contaminated",
    "davies_taylor_bubble_velocity", "di_felice_wall_factor", "dimensionless_diameter",
    "dimensionless_velocity", "distorted_drag_coefficient_ishii_zuber", "eotvos_number",
    "ferguson_church_dimensionless_velocity", "francis_wall_factor", "grace_terminal_velocity",
    "gravity_yield_number", "haberman_sayre_wall_factor", "hadamard_rybczynski_drag_coefficient",
    "hadamard_rybczynski_factor", "hadamard_rybczynski_terminal_velocity",
    "holzer_sommerfeld_drag_coefficient", "mendelson_bubble_velocity", "morton_number",
    "munroe_wall_factor", "power_law_drag_coefficient_kmy", "power_law_particle_reynolds_number",
    "power_law_terminal_velocity_kmy", "random_bed_voidage_dixon", "random_bed_voidage_jeschar",
    "stokes_number", "thonglimp_minimum_fluidization_reynolds", "tran_cong_drag_coefficient",
    "power_law_drag_coefficient_amu", "power_law_terminal_velocity_amu",
))
MEASURED_OUTPUT = (
    "plain Stokes Cd: 48.0\n"
    "measured Stokes Cd: 48.0 +/- .48\n"
    "note: 0\n"
    "near the limit: 24.24 +/- .24\n"
    "near_limit: an input interval reaches a limit or a corner: re\n"
)

X34 = {
    "re_pl": "power_law_particle_reynolds_number",
    "cd_amu": "power_law_drag_coefficient_amu",
    "cd_kmy": "power_law_drag_coefficient_kmy",
    "vt_amu": "power_law_terminal_velocity_amu",
    "vt_kmy": "power_law_terminal_velocity_kmy",
    "yield": "gravity_yield_number",
    "eotvos": "eotvos_number",
    "morton": "morton_number",
    "mendelson": "mendelson_bubble_velocity",
    "davies_taylor": "davies_taylor_bubble_velocity",
    "tom_clean": "bubble_drag_coefficient_tomiyama_clean",
    "tom_dirty": "bubble_drag_coefficient_tomiyama_contaminated",
    "ishii_zuber": "distorted_drag_coefficient_ishii_zuber",
    "grace": "grace_terminal_velocity",
    "jeschar": "random_bed_voidage_jeschar",
    "dixon": "random_bed_voidage_dixon",
}

NOT_IN = (
    "stokes_drag_coefficient_batch",
    "oseen_drag_coefficient_batch",
    "rouse_drag_coefficient_batch",
    "batch_kernel",
)

OLD_FORTRAN = (
    "[Fortran (under construction)]"
    "(https://github.com/ricemath/ricemath-fluid-particles/blob/main/"
    "docs/pages/under-construction.md#fortran)"
)
NEW_FORTRAN = (
    "[Fortran]"
    "(https://github.com/ricemath/ricemath-fluid-particles/blob/main/fortran/README.md)"
)

FORTRAN_SECTION = """<a id="fortran"></a>

## Fortran

Under construction. The Fortran package will let you call the same functions as the other \
languages, with the same results. Until it is ready, use the [C \
page](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/c-api.md).

"""

GATE_BLOCK = r"""
step "Fortran: generated sources match the C header (fortran/)"
python3 -I fortran/tools/gen.py --check
step "Fortran: fpm build and fixture replay (fortran/)"
require_tool fpm
cargo build --offline --locked $J --release -p ricemath-fluid-particles-capi
export LIBRARY_PATH="$PWD/target/release${LIBRARY_PATH:+:$LIBRARY_PATH}"
export LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export RICEMATH_FLUIDPARTICLES_ROOT="$PWD"
nice -n 10 fpm test --compiler gfortran --build-dir "$PWD/target/fortran" \
  --flag "-std=f2018 -Wall -Wextra" \
  --link-flag "-L$PWD/target/release -Wl,-rpath,$PWD/target/release" \
  --directory fortran
"""


def parse_header(text: str) -> tuple[list[tuple[str, int]], list[dict[str, Any]]]:
    """Return law codes and C function prototypes."""
    laws = []
    for line in text.splitlines():
        match = re.match(r"#define RM_FLUIDPARTICLES_LAW_([A-Z0-9_]+) (\d+)", line)
        if match:
            laws.append((match.group(1).lower(), int(match.group(2))))
    functions = []
    for line in text.splitlines():
        match = re.match(
            r"^(int32_t|const char \*) (rm_fluidparticles_[A-Za-z0-9_]+)\((.*)\);$",
            line.strip(),
        )
        if not match:
            continue
        ret, c_name, args = match.group(1), match.group(2), match.group(3)
        name = c_name[len("rm_fluidparticles_") :]
        if name.endswith(("_ratio", "_i64")):
            continue  # the forms of this language come with its own task
        pieces = [piece.strip() for piece in args.split(",")]
        parsed = [classify_arg(piece) for piece in pieces if piece != "void"]
        functions.append(
            {"ret": ret, "c_name": c_name, "name": name, "args": parsed}
        )
    return laws, functions


_ARG_PREFIXES = (
    ("rm_fluidparticles_drag_fn_f32 ", "fun32"),
    ("rm_fluidparticles_drag_fn ", "fun64"),
    ("rm_fluidparticles_error_detail *", "detail"),
    ("void *", "ctx"),
    ("double *", "out64"),
    ("float *", "out32"),
    ("double ", "f64"),
    ("float ", "f32"),
    ("int32_t ", "i32"),
)


def classify_arg(raw: str) -> dict[str, str]:
    """Classify one C parameter."""
    for prefix, kind in _ARG_PREFIXES:
        if raw.startswith(prefix):
            name = "detail" if kind == "detail" else raw.rsplit(maxsplit=1)[-1].lstrip("*")
            return {"kind": kind, "name": name}
    msg = f"unparsed C argument: {raw}"
    raise SystemExit(msg)


def role(fn: dict[str, Any]) -> str:
    """Return scalar, law, callback or special."""
    kinds = [arg["kind"] for arg in fn["args"]]
    if fn["name"] in ("error_kind", "error_kind_name", "version"):
        return "special"
    if "fun64" in kinds or "fun32" in kinds:
        return "callback"
    if kinds and kinds[0] == "i32":
        return "law"
    return "scalar"


def base_name(name: str) -> str:
    """Drop a trailing _f32."""
    if name.endswith("_f32"):
        return name[: -len("_f32")]
    return name


def is_f32(name: str) -> bool:
    """Return true for a single-precision C function."""
    return name.endswith("_f32")


def inputs(fn: dict[str, Any]) -> list[dict[str, Any]]:
    """Return value arguments, excluding the output and the detail."""
    return [arg for arg in fn["args"] if arg["kind"] not in ("out64", "out32", "detail")]


def numeric_inputs(fn: dict[str, Any]) -> list[dict[str, Any]]:
    """Return floating inputs."""
    return [arg for arg in inputs(fn) if arg["kind"] in ("f64", "f32")]


def f64_functions(functions: list[dict[str, Any]]) -> list[dict[str, Any]]:
    """Return double-precision numeric functions in header order."""
    return [
        fn
        for fn in functions
        if role(fn) != "special" and not is_f32(fn["name"])
    ]


def wrap_call(prefix: str, items: list[str], suffix: str, indent: int = 4) -> str:
    """Join a call and break it so a line stays under 100 characters."""
    pad = " " * indent
    line = pad + prefix + ", ".join(items) + suffix
    if len(line) <= 100 or not items:
        return line
    parts = []
    current = pad + prefix
    for index, item in enumerate(items):
        piece = item + (", " if index + 1 < len(items) else "")
        if len(current) + len(piece) > 96:
            parts.append(current.rstrip() + " &")
            current = pad + "  " + piece
        else:
            current += piece
    parts.append(current + suffix)
    return "\n".join(parts)


_INTERFACE_KINDS = {
    "f64": ("c_double", "real(c_double), value :: {name}"),
    "f32": ("c_float", "real(c_float), value :: {name}"),
    "i32": ("", "integer(c_int32_t), value :: {name}"),
    "out64": ("c_double", "real(c_double), intent(out) :: {name}"),
    "out32": ("c_float", "real(c_float), intent(out) :: {name}"),
    "detail": ("", "type(rm_c_detail), intent(out) :: {name}"),
    "fun64": ("c_funptr", "type(c_funptr), value :: {name}"),
    "fun32": ("c_funptr", "type(c_funptr), value :: {name}"),
    "ctx": ("c_ptr", "type(c_ptr), value :: {name}"),
}


def c_interface(fn: dict[str, Any]) -> str:
    """Return the Fortran interface body of one C function."""
    imports = ["c_int32_t", "rm_c_detail"]
    decls = []
    for arg in fn["args"]:
        entry = _INTERFACE_KINDS.get(arg["kind"])
        if entry is None:
            continue
        needed, template = entry
        if needed:
            imports.append(needed)
        decls.append(template.format(name=arg["name"]))
    ordered = list(dict.fromkeys(imports))
    c_name = "c_" + fn["name"]
    lines = [
        f"function {c_name}({', '.join(arg['name'] for arg in fn['args'])}) &",
        f'    bind(C, name="{fn["c_name"]}") result(status)',
        f"  import {', '.join(ordered)}",
        "  implicit none",
    ]
    lines.extend(f"  {decl}" for decl in decls)
    lines.extend(("  integer(c_int32_t) :: status", "end function"))
    return "\n".join(lines)


def wrapper(fn: dict[str, Any]) -> str:
    """Return the Fortran wrapper of one numeric C function."""
    name = fn["name"]
    result = "rm_result32" if is_f32(name) else "rm_result"
    real = "c_float" if is_f32(name) else "c_double"
    zero = "0.0_c_float" if is_f32(name) else "0.0_c_double"
    pack = "pack32" if is_f32(name) else "pack64"
    args = inputs(fn)
    arg_names = [arg["name"] for arg in args if arg["kind"] != "ctx"]
    if any(arg["kind"] == "ctx" for arg in args):
        arg_names.append("ctx")
    decls = []
    c_args = []
    for arg in args:
        kind = arg["kind"]
        aname = arg["name"]
        if kind in ("f64", "f32"):
            decls.append(f"real({real}), intent(in) :: {aname}")
            c_args.append(aname)
        elif kind == "i32":
            decls.append(f"integer(c_int32_t), intent(in) :: {aname}")
            c_args.append(aname)
        elif kind in ("fun64", "fun32"):
            decls.append(f"type(c_funptr), intent(in) :: {aname}")
            c_args.append(aname)
        elif kind == "ctx":
            decls.append(f"type(c_ptr), intent(in), optional :: {aname}")
            c_args.append("ctx_c")
    lines = [f"function {name}({', '.join(arg_names)}) result(res)"]
    lines.extend(f"  {decl}" for decl in decls)
    lines.extend(
        (
            f"  type({result}) :: res",
            "  type(rm_c_detail) :: detail",
            f"  real({real}) :: out",
            "  integer(c_int32_t) :: status",
        )
    )
    if any(arg["kind"] == "ctx" for arg in args):
        lines.extend(
            (
                "  type(c_ptr) :: ctx_c",
                "  if (present(ctx)) then",
                "    ctx_c = ctx",
                "  else",
                "    ctx_c = c_null_ptr",
                "  end if",
            )
        )
    lines.extend((f"  out = {zero}", "  call clear_detail(detail)"))
    call = wrap_call(
        f"status = c_{name}(",
        [*c_args, "out", "detail"],
        ")",
        indent=2,
    )
    lines.extend((call, f"  res = {pack}(status, out, detail)"))
    lines.append("end function")
    return "\n".join(lines)



def measured_functions() -> list[dict[str, Any]]:
    """Return the in-scope double-precision functions with a C _propagate entry."""
    text = UNCERTAIN_HEADER.read_text(encoding="utf-8")
    found = []
    for line in text.splitlines():
        match = re.match(
            r"^int32_t rm_fluidparticles_([a-z0-9_]+)_u\((.*), rm_measured_out \*out, ", line
        )
        if not match or match.group(1).endswith("_f32"):
            continue
        names = [piece.split()[-1] for piece in match.group(2).split(",")]
        found.append({"name": match.group(1), "args": names})
    more = [fn for fn in found[MEASURED_LIMIT:] if fn["name"] in MEASURED_MORE]
    return [*found[:MEASURED_LIMIT], *more]


def measured_interface(fn: dict[str, Any]) -> str:
    """Return the Fortran interface body of one C _propagate function."""
    name = fn["name"]
    return "\n".join(
        (
            f"function c_{name}_propagate(values, std_devs, correlation, out, gradient, detail) &",
            f'    bind(C, name="rm_fluidparticles_{name}_propagate") result(status)',
            "  import c_int32_t, c_double, c_ptr, rm_c_detail, rm_c_measured_out",
            "  implicit none",
            "  real(c_double), intent(in) :: values(*), std_devs(*)",
            "  type(c_ptr), value :: correlation",
            "  type(rm_c_measured_out), intent(out) :: out",
            "  real(c_double), intent(out) :: gradient(*)",
            "  type(rm_c_detail), intent(out) :: detail",
            "  integer(c_int32_t) :: status",
            "end function",
        )
    )


def measured_wrapper(fn: dict[str, Any]) -> str:
    """Return the measured Fortran procedure of one function."""
    name, args = fn["name"], fn["args"]
    n = len(args)
    head = f"function {name}_measured({', '.join(args)}, correlation) result(res)"
    if len(head) > 100:
        head = wrap_call(f"function {name}_measured(", [*args, "correlation"], ") result(res)", 0)
    width = max(16, *(len(a) for a in args))
    lines = [head]
    lines.append(f"  type(rm_measured), intent(in) :: {', '.join(args)}")
    lines.extend(
        (
            "  real(c_double), intent(in), optional :: correlation(:,:)",
            "  type(rm_measured_result) :: res",
            f"  real(c_double) :: values({n}), std_devs({n}), grad({n})",
            wrap_call(
                f"character(len={width}), parameter :: names({n}) = [character(len={width}) :: ",
                [f'"{a}"' for a in args],
                "]",
                indent=2,
            ),
            f"  real(c_double), target :: corr({n * n})",
            "  type(c_ptr) :: corr_ptr",
            "  type(rm_c_measured_out) :: out",
            "  type(rm_c_detail) :: detail",
            "  integer(c_int32_t) :: status",
            "  logical :: ok",
            "  call clear_detail(detail)",
            "  out = rm_c_measured_out(0.0_c_double, 0.0_c_double, 0_c_int32_t)",
            "  grad = 0.0_c_double",
            wrap_call("values = [", [f"{a}%value" for a in args], "]", indent=2),
            wrap_call("std_devs = [", [f"{a}%std_dev" for a in args], "]", indent=2),
            f"  call load_correlation({n}, correlation, corr, corr_ptr, detail, ok)",
            "  if (ok) then",
            f"    status = c_{name}_propagate(values, std_devs, corr_ptr, out, grad, detail)",
            "  else",
            "    status = RM_FLUIDPARTICLES_BAD_CORRELATION",
            "  end if",
            f"  res = pack_measured(status, out, grad, detail, {n})",
            "  if (res%note_position >= 0) res%note_input = names(res%note_position + 1)",
            "end function",
        )
    )
    return "\n".join(lines)


def measured_generics(functions: list[dict[str, Any]]) -> str:
    """Return the generic interfaces that keep each plain procedure."""
    blocks = []
    for fn in functions:
        name = fn["name"]
        blocks.append(
            f"interface {name}\n  module procedure {name}\n  module procedure {name}_measured\n"
            f"end interface {name}"
        )
    return "\n".join(blocks)


MEASURED_TYPES = """
  integer(c_int32_t), parameter :: RM_FLUIDPARTICLES_BAD_STD_DEV = 8
  integer(c_int32_t), parameter :: RM_FLUIDPARTICLES_BAD_CORRELATION = 9
  integer(c_int32_t), parameter :: RM_FLUIDPARTICLES_UNAVAILABLE = 10
  integer(c_int32_t), parameter :: RM_FLUIDPARTICLES_NOTE_NEAR_LIMIT = 1
  integer(c_int32_t), parameter :: RM_FLUIDPARTICLES_NOTE_UNAVAILABLE = 2

  type, bind(C) :: rm_c_measured_out
    real(c_double) :: value
    real(c_double) :: std_dev
    integer(c_int32_t) :: note
  end type rm_c_measured_out

  ! A measured input: a value and its standard deviation (zero for an exact input).
  type :: rm_measured
    real(c_double) :: value = 0.0_c_double
    real(c_double) :: std_dev = 0.0_c_double
  end type rm_measured

  ! The result of a measured call: status, value, standard deviation, the note and the gradient.
  type :: rm_measured_result
    integer(c_int32_t) :: status = 0
    real(c_double) :: value = 0.0_c_double
    real(c_double) :: std_dev = 0.0_c_double
    integer(c_int32_t) :: note = 0
    integer(c_int32_t) :: note_kind = 0
    integer(c_int32_t) :: note_position = -1
    character(len=32) :: note_input = ""
    integer(c_int32_t) :: kind = 0
    integer(c_int32_t) :: position = -1
    character(len=32) :: field = ""
    character(len=128) :: reason = ""
    real(c_double), allocatable :: gradient(:)
  end type rm_measured_result
"""

MEASURED_HELPERS = """
  function c_note_text_ptr(note) bind(C, name="rm_fluidparticles_note_text") result(ptr)
    import c_int32_t, c_ptr
    implicit none
    integer(c_int32_t), value :: note
    type(c_ptr) :: ptr
  end function c_note_text_ptr
"""

MEASURED_BODY = """
  function note_text(note) result(text)
    integer(c_int32_t), intent(in) :: note
    character(len=160) :: text
    text = text_from_ptr(c_note_text_ptr(note), 160)
  end function note_text

  subroutine load_correlation(n, correlation, corr, corr_ptr, detail, ok)
    integer, intent(in) :: n
    real(c_double), intent(in), optional :: correlation(:,:)
    real(c_double), intent(inout), target :: corr(*)
    type(c_ptr), intent(out) :: corr_ptr
    type(rm_c_detail), intent(inout) :: detail
    logical, intent(out) :: ok
    character(len=*), parameter :: field = "correlation"
    character(len=*), parameter :: reason = "correlation must be n by n"
    integer :: i, j
    ok = .true.
    corr_ptr = c_null_ptr
    if (.not. present(correlation)) return
    if (size(correlation, 1) /= n .or. size(correlation, 2) /= n) then
      ok = .false.
      detail%field = c_null_char
      detail%reason = c_null_char
      do i = 1, len(field)
        detail%field(i) = field(i:i)
      end do
      do i = 1, len(reason)
        detail%reason(i) = reason(i:i)
      end do
      return
    end if
    do i = 1, n
      do j = 1, n
        corr((i - 1) * n + j) = correlation(i, j)
      end do
    end do
    corr_ptr = c_loc(corr(1))
  end subroutine load_correlation

  function pack_measured(status, out, grad, detail, n) result(res)
    integer(c_int32_t), intent(in) :: status
    type(rm_c_measured_out), intent(in) :: out
    real(c_double), intent(in) :: grad(*)
    type(rm_c_detail), intent(in) :: detail
    integer, intent(in) :: n
    type(rm_measured_result) :: res
    res%status = status
    res%kind = iand(status, 255_c_int32_t)
    allocate(res%gradient(n))
    res%gradient = 0.0_c_double
    if (status == 0_c_int32_t) then
      res%value = out%value
      res%std_dev = out%std_dev
      res%note = out%note
      if (out%note /= 0_c_int32_t) then
        res%note_kind = iand(out%note, 255_c_int32_t)
        res%note_position = out%note / 256 - 1
      end if
      res%gradient = grad(1:n)
    else
      res%position = status / 256 - 1
      res%field = chars_to_text(detail%field, 32)
      res%reason = chars_to_text(detail%reason, 128)
    end if
  end function pack_measured
"""


def motion_parts() -> tuple[str, str, str]:
    """Generate array inputs and four-component results without changing scalar wrappers."""
    types, interfaces, bodies = [], [], []
    for suffix, real, result, pack in (("", "c_double", "rm_result", "pack64"),
                                       ("_f32", "c_float", "rm_result32", "pack32")):
        vector = "rm_trajectory_result" + suffix
        basset = "basset_history_force" + suffix
        step = "particle_trajectory_step" + suffix
        types.append(f"""  public :: {basset}, {step}, {vector}
  type :: {vector}
    type({result}) :: error
    real({real}) :: state(4) = 0
  end type
""")
        interfaces.append(f"""    function c_{basset}(history, n, dt, diameter, rho_fluid, mu, out, detail) &
        bind(C, name="rm_fluidparticles_{basset}") result(status)
      import c_int32_t, c_size_t, {real}, rm_c_detail
      real({real}), intent(in) :: history(*)
      integer(c_size_t), value :: n
      real({real}), value :: dt, diameter, rho_fluid, mu
      real({real}), intent(out) :: out
      type(rm_c_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function
    function c_{step}(drag, ctx, state, diameter, rho_particle, rho_fluid, mu, g, &
        fluid_velocity, dt, out, detail) bind(C, name="rm_fluidparticles_{step}") result(status)
      import c_int32_t, c_funptr, c_ptr, {real}, rm_c_detail
      type(c_funptr), value :: drag
      type(c_ptr), value :: ctx
      real({real}), intent(in) :: state(4), fluid_velocity(2)
      real({real}), value :: diameter, rho_particle, rho_fluid, mu, g, dt
      real({real}), intent(out) :: out(4)
      type(rm_c_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function
""")
        bodies.append(f"""  function {basset}(history, dt, diameter, rho_fluid, mu) result(res)
    real({real}), intent(in) :: history(:), dt, diameter, rho_fluid, mu
    type({result}) :: res
    type(rm_c_detail) :: detail
    real({real}) :: out
    integer(c_int32_t) :: status
    out = 0
    call clear_detail(detail)
    status = c_{basset}(history, size(history, kind=c_size_t), dt, diameter, rho_fluid, mu, out, detail)
    res = {pack}(status, out, detail)
  end function

  function {step}(drag, state, diameter, rho_particle, rho_fluid, mu, g, fluid_velocity, dt, ctx) result(res)
    type(c_funptr), intent(in) :: drag
    real({real}), intent(in) :: state(4), diameter, rho_particle, rho_fluid, mu, g, fluid_velocity(2), dt
    type(c_ptr), intent(in), optional :: ctx
    type({vector}) :: res
    type(rm_c_detail) :: detail
    type(c_ptr) :: context
    real({real}) :: out(4)
    integer(c_int32_t) :: status
    context = c_null_ptr
    if (present(ctx)) context = ctx
    out = 0
    call clear_detail(detail)
    status = c_{step}(drag, context, state, diameter, rho_particle, rho_fluid, mu, g, &
        fluid_velocity, dt, out, detail)
    res%error = {pack}(status, out(1), detail)
    if (status == 0) res%state = out
  end function
""")
    return "\n".join(types), "\n".join(interfaces), "\n".join(bodies)


def module_text(laws: list[tuple[str, int]], functions: list[dict[str, Any]]) -> str:
    """Return the library module source."""
    motion_types, motion_interfaces, motion_body = motion_parts()
    numeric = [fn for fn in functions if role(fn) != "special"]
    names = [fn["name"] for fn in numeric]
    law_params = "\n".join(
        f"  integer(c_int32_t), parameter :: RM_FLUIDPARTICLES_LAW_{code.upper()} = {value}"
        for code, value in laws
    )
    publics = ", &\n    ".join(names)
    interfaces = "\n\n".join(c_interface(fn) for fn in numeric)
    wrappers = "\n\n".join(wrapper(fn) for fn in numeric)
    measured = measured_functions()
    m_interfaces = "\n\n".join(measured_interface(fn) for fn in measured)
    m_wrappers = "\n\n".join(measured_wrapper(fn) for fn in measured)
    m_generics = measured_generics(measured)
    return f"""! Generated by fortran/tools/gen.py from capi/include/ricemath_fluidparticles.h.
! Do not edit by hand. The module calls the C library. It holds no error state.
module ricemath_fluidparticles
  use, intrinsic :: iso_c_binding, only: c_int32_t, c_int64_t, c_double, c_float, &
    c_char, c_ptr, c_funptr, c_null_char, c_null_ptr, c_associated, c_f_pointer, c_loc, c_size_t
  implicit none
  private
  public :: rm_result, rm_result32, rm_measured, rm_measured_result, note_text
  public :: RM_FLUIDPARTICLES_BAD_STD_DEV, RM_FLUIDPARTICLES_BAD_CORRELATION
  public :: RM_FLUIDPARTICLES_UNAVAILABLE, RM_FLUIDPARTICLES_NOTE_NEAR_LIMIT
  public :: RM_FLUIDPARTICLES_NOTE_UNAVAILABLE
  public :: rm_drag_fn, rm_drag_fn_f32
  public :: error_kind, error_kind_name, version
  public :: RM_FLUIDPARTICLES_OK, RM_FLUIDPARTICLES_INVALID_INPUT
  public :: RM_FLUIDPARTICLES_OUT_OF_RANGE, RM_FLUIDPARTICLES_NO_VALUE
  public :: RM_FLUIDPARTICLES_NO_CONVERGENCE, RM_FLUIDPARTICLES_NULL_POINTER
  public :: RM_FLUIDPARTICLES_PANIC, RM_FLUIDPARTICLES_UNKNOWN_ERROR
  public :: {", &\n    ".join(f"RM_FLUIDPARTICLES_LAW_{code.upper()}" for code, _value in laws)}
  public :: {publics}

  integer(c_int32_t), parameter :: RM_FLUIDPARTICLES_OK = 0
  integer(c_int32_t), parameter :: RM_FLUIDPARTICLES_INVALID_INPUT = 1
  integer(c_int32_t), parameter :: RM_FLUIDPARTICLES_OUT_OF_RANGE = 2
  integer(c_int32_t), parameter :: RM_FLUIDPARTICLES_NO_VALUE = 3
  integer(c_int32_t), parameter :: RM_FLUIDPARTICLES_NO_CONVERGENCE = 4
  integer(c_int32_t), parameter :: RM_FLUIDPARTICLES_NULL_POINTER = 5
  integer(c_int32_t), parameter :: RM_FLUIDPARTICLES_PANIC = 6
  integer(c_int32_t), parameter :: RM_FLUIDPARTICLES_UNKNOWN_ERROR = 7
{law_params}

  type, bind(C) :: rm_c_detail
    integer(c_int32_t) :: code
    integer(c_int32_t) :: bits
    integer(c_int64_t) :: expected
    integer(c_int64_t) :: found
    integer(c_int64_t) :: item_index
    real(c_double) :: expected_value
    real(c_double) :: found_value
    character(kind=c_char, len=1) :: field(32)
    character(kind=c_char, len=1) :: reason(128)
  end type rm_c_detail

{MEASURED_TYPES}
  type :: rm_result
    integer(c_int32_t) :: status = 0
    real(c_double) :: value = 0.0_c_double
    integer(c_int32_t) :: kind = 0
    integer(c_int32_t) :: position = -1
    character(len=32) :: field = ""
    character(len=128) :: reason = ""
  end type rm_result

  type :: rm_result32
    integer(c_int32_t) :: status = 0
    real(c_float) :: value = 0.0_c_float
    integer(c_int32_t) :: kind = 0
    integer(c_int32_t) :: position = -1
    character(len=32) :: field = ""
    character(len=128) :: reason = ""
  end type rm_result32

{motion_types}
  abstract interface
    function rm_drag_fn(re, ctx) bind(C) result(cd)
      import c_double, c_ptr
      real(c_double), value :: re
      type(c_ptr), value :: ctx
      real(c_double) :: cd
    end function rm_drag_fn
    function rm_drag_fn_f32(re, ctx) bind(C) result(cd)
      import c_float, c_ptr
      real(c_float), value :: re
      type(c_ptr), value :: ctx
      real(c_float) :: cd
    end function rm_drag_fn_f32
  end interface

  interface
    function c_error_kind(code) bind(C, name="rm_fluidparticles_error_kind") result(kind)
      import c_int32_t
      implicit none
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: kind
    end function c_error_kind
    function c_error_kind_name(code) bind(C, name="rm_fluidparticles_error_kind_name") &
        result(ptr)
      import c_int32_t, c_ptr
      implicit none
      integer(c_int32_t), value :: code
      type(c_ptr) :: ptr
    end function c_error_kind_name
    function c_version() bind(C, name="rm_fluidparticles_version") result(ptr)
      import c_ptr
      implicit none
      type(c_ptr) :: ptr
    end function c_version
{motion_interfaces}
{indent_block(interfaces, 4)}
{indent_block(MEASURED_HELPERS.strip("\n"), 4)}
{indent_block(m_interfaces, 4)}
  end interface

{indent_block(m_generics, 2)}

contains

  subroutine clear_detail(detail)
    type(rm_c_detail), intent(out) :: detail
    detail%code = 0
    detail%bits = 0
    detail%expected = 0
    detail%found = 0
    detail%item_index = 0
    detail%expected_value = 0.0_c_double
    detail%found_value = 0.0_c_double
    detail%field = c_null_char
    detail%reason = c_null_char
  end subroutine clear_detail

  function chars_to_text(chars, n) result(text)
    character(kind=c_char), intent(in) :: chars(:)
    integer, intent(in) :: n
    character(len=n) :: text
    integer :: i
    text = ""
    do i = 1, min(n, size(chars))
      if (chars(i) == c_null_char) exit
      text(i:i) = chars(i)
    end do
  end function chars_to_text

  function text_from_ptr(ptr, n) result(text)
    type(c_ptr), intent(in) :: ptr
    integer, intent(in) :: n
    character(len=n) :: text
    character(kind=c_char), pointer :: chars(:)
    if (.not. c_associated(ptr)) then
      text = ""
      return
    end if
    call c_f_pointer(ptr, chars, [n])
    text = chars_to_text(chars, n)
  end function text_from_ptr

  function pack64(status, out, detail) result(res)
    integer(c_int32_t), intent(in) :: status
    real(c_double), intent(in) :: out
    type(rm_c_detail), intent(in) :: detail
    type(rm_result) :: res
    res%status = status
    res%kind = iand(status, 255_c_int32_t)
    if (status == 0_c_int32_t) then
      res%value = out
      res%position = -1
      res%field = ""
      res%reason = ""
    else
      res%value = 0.0_c_double
      res%position = status / 256 - 1
      res%field = chars_to_text(detail%field, 32)
      res%reason = chars_to_text(detail%reason, 128)
    end if
  end function pack64

  function pack32(status, out, detail) result(res)
    integer(c_int32_t), intent(in) :: status
    real(c_float), intent(in) :: out
    type(rm_c_detail), intent(in) :: detail
    type(rm_result32) :: res
    res%status = status
    res%kind = iand(status, 255_c_int32_t)
    if (status == 0_c_int32_t) then
      res%value = out
      res%position = -1
      res%field = ""
      res%reason = ""
    else
      res%value = 0.0_c_float
      res%position = status / 256 - 1
      res%field = chars_to_text(detail%field, 32)
      res%reason = chars_to_text(detail%reason, 128)
    end if
  end function pack32

  function error_kind(code) result(kind)
    integer(c_int32_t), intent(in) :: code
    integer(c_int32_t) :: kind
    kind = c_error_kind(code)
  end function error_kind

  function error_kind_name(code) result(text)
    integer(c_int32_t), intent(in) :: code
    character(len=32) :: text
    text = text_from_ptr(c_error_kind_name(code), 32)
  end function error_kind_name

  function version() result(text)
    character(len=32) :: text
    text = text_from_ptr(c_version(), 32)
  end function version

{motion_body}
{wrappers}

{m_wrappers}
{MEASURED_BODY}
end module ricemath_fluidparticles
"""


def indent_block(text: str, spaces: int) -> str:
    """Indent a block that is already indented for an interface body."""
    pad = " " * spaces
    return "\n".join(pad + line if line else line for line in text.splitlines())


def call_case(fn: dict[str, Any], prec: int) -> str:
    """Return one select-case arm that calls a wrapper."""
    name = base_name(fn["name"])
    src = "args" if prec == 64 else "a"
    res = "res64" if prec == 64 else "res32"
    seen = "seen64" if prec == 64 else "seen32"
    nums = numeric_inputs(fn)
    kind = role(fn)
    mark = f"{seen}(fun_index('{name}')) = .true."
    if kind == "callback":
        drag = "seed_drag_f64" if prec == 64 else "seed_drag_f32"
        passed = ", ".join(f"{src}({i})" for i in range(1, len(nums)))
        # The last numeric of the C function is re_max, supplied from the law.
        body = [
            "call select_seed(variant)",
            "if (re_max_of(variant) < 0.0_c_double) then",
            "  known = .false.",
            "  return",
            "end if",
        ]
        items = [f"c_funloc({drag})"]
        if passed:
            items.append(passed)
        items.append("re_max_of(variant)" if prec == 64 else "real(re_max_of(variant), c_float)")
        body.extend((wrap_call(f"{res} = {fn['name']}(", items, ")"), mark))
    elif kind == "law":
        shape = "shape_of(variant)" if prec == 64 else "real(shape_of(variant), c_float)"
        items = ["law_code_of(variant)", shape]
        items.extend(f"{src}({i})" for i in range(1, len(nums)))
        body = [
            "if (law_code_of(variant) < 0_c_int32_t) then",
            "  known = .false.",
            "  return",
            "end if",
            wrap_call(f"{res} = {fn['name']}(", items, ")"),
            mark,
        ]
    else:
        items = [f"{src}({i})" for i in range(1, len(nums) + 1)]
        body = [wrap_call(f"{res} = {fn['name']}(", items, ")"), mark]
    "\n".join("      " + line if not line.startswith(" ") else "    " + line for line in body)
    # body lines from wrap_call already have indent 4. Rebuild simply.
    rebuilt = "\n".join("    " + line for line in body)
    return f'  case ("{name}")\n{rebuilt}'


def support_text(laws: list[tuple[str, int]], functions: list[dict[str, Any]]) -> str:
    """Return the test module that dispatches fixture rows."""
    bases = f64_functions(functions)
    f32s = {fn["name"]: fn for fn in functions if is_f32(fn["name"])}
    names = [fn["name"] for fn in bases]
    name_array = ", &\n    ".join(f'"{name}"' for name in names)
    arms64 = "\n".join(call_case(fn, 64) for fn in bases)
    arms32 = "\n".join(call_case(f32s[fn["name"] + "_f32"], 32) for fn in bases)
    arity_arms = "\n".join(
        f'  case ("{fn["name"]}"); n = {len(numeric_inputs(fn))}' for fn in bases
    )
    law_arms = "\n".join(
        f'  case ("{code}"); code = {value}_c_int32_t' for code, value in laws
    )
    alias_arms = "\n".join(
        f'  case ("{alias}"); out = "{full}"' for alias, full in X34.items()
    )
    index_arms = "\n".join(f'  case ("{name}"); k = {i}' for i, name in enumerate(names, 1))
    return f"""! Generated by fortran/tools/gen.py. Do not edit by hand.
! Fixture dispatch for the Fortran bindings. The callbacks keep the chosen
! drag law in this module only for the duration of one test call.
module replay_support
  use, intrinsic :: iso_c_binding, only: c_double, c_float, c_int32_t, c_ptr, c_funloc, &
    c_associated
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan, ieee_positive_inf, &
    ieee_negative_inf
  use ricemath_fluidparticles
  implicit none
  integer, parameter :: nfun = {len(names)}
  character(len=64), parameter :: fun_names(nfun) = [character(len=64) :: &
    {name_array}]
  logical :: seen64(nfun) = .false.
  logical :: seen32(nfun) = .false.
  integer(c_int32_t), volatile :: seed_which = 0_c_int32_t
contains

  function fun_index(name) result(k)
    character(len=*), intent(in) :: name
    integer :: k
    select case (trim(name))
{index_arms}
    case default
      k = 0
    end select
  end function fun_index

  function canonical(name) result(out)
    character(len=*), intent(in) :: name
    character(len=64) :: out
    select case (trim(name))
{alias_arms}
    case default
      out = name
    end select
  end function canonical

  function arity_of(name) result(n)
    character(len=*), intent(in) :: name
    integer :: n
    select case (trim(name))
{arity_arms}
    case default
      n = -1
    end select
  end function arity_of

  function law_code_of(variant) result(code)
    character(len=*), intent(in) :: variant
    integer(c_int32_t) :: code
    character(len=64) :: name
    integer :: slash
    slash = index(variant, "/")
    if (slash > 0) then
      name = variant(1:slash - 1)
    else
      name = variant
    end if
    select case (trim(name))
{law_arms}
    case default
      code = -1_c_int32_t
    end select
  end function law_code_of

  function shape_of(variant) result(shape)
    character(len=*), intent(in) :: variant
    real(c_double) :: shape
    integer :: slash, ios
    slash = index(variant, "/")
    if (slash == 0) then
      shape = ieee_value(shape, ieee_quiet_nan)
      return
    end if
    read(variant(slash + 1:), *, iostat=ios) shape
    if (ios /= 0) shape = ieee_value(shape, ieee_quiet_nan)
  end function shape_of

  subroutine select_seed(variant)
    character(len=*), intent(in) :: variant
    select case (trim(variant))
    case ("stokes")
      seed_which = 1_c_int32_t
    case ("oseen")
      seed_which = 2_c_int32_t
    case ("schiller_naumann")
      seed_which = 3_c_int32_t
    case default
      seed_which = 0_c_int32_t
    end select
  end subroutine select_seed

  function re_max_of(variant) result(re_max)
    character(len=*), intent(in) :: variant
    real(c_double) :: re_max
    ! The ends match STOKES_RE_MAX, OSEEN_RE_MAX and SCHILLER_NAUMANN_RE_MAX.
    select case (trim(variant))
    case ("stokes")
      re_max = 1.0_c_double
    case ("oseen")
      re_max = 5.0_c_double
    case ("schiller_naumann")
      re_max = 1000.0_c_double
    case default
      re_max = -1.0_c_double
    end select
  end function re_max_of

  function seed_drag_f64(re, ctx) bind(C) result(cd)
    real(c_double), value :: re
    type(c_ptr), value :: ctx
    real(c_double) :: cd
    type(rm_result) :: res
    logical :: ignored
    ignored = c_associated(ctx)
    if (ignored) then
      res%status = 1_c_int32_t
    else if (seed_which == 1_c_int32_t) then
      res = stokes_drag_coefficient(re)
    else if (seed_which == 2_c_int32_t) then
      res = oseen_drag_coefficient(re)
    else if (seed_which == 3_c_int32_t) then
      res = schiller_naumann_drag_coefficient(re)
    else
      res%status = 1_c_int32_t
    end if
    if (res%status == 0_c_int32_t) then
      cd = res%value
    else
      cd = ieee_value(cd, ieee_quiet_nan)
    end if
  end function seed_drag_f64

  function seed_drag_f32(re, ctx) bind(C) result(cd)
    real(c_float), value :: re
    type(c_ptr), value :: ctx
    real(c_float) :: cd
    type(rm_result32) :: res
    logical :: ignored
    ignored = c_associated(ctx)
    if (ignored) then
      res%status = 1_c_int32_t
    else if (seed_which == 1_c_int32_t) then
      res = stokes_drag_coefficient_f32(re)
    else if (seed_which == 2_c_int32_t) then
      res = oseen_drag_coefficient_f32(re)
    else if (seed_which == 3_c_int32_t) then
      res = schiller_naumann_drag_coefficient_f32(re)
    else
      res%status = 1_c_int32_t
    end if
    if (res%status == 0_c_int32_t) then
      cd = res%value
    else
      cd = ieee_value(cd, ieee_quiet_nan)
    end if
  end function seed_drag_f32

  subroutine call_named(name, prec, variant, args, res64, res32, known)
    character(len=*), intent(in) :: name, variant
    integer, intent(in) :: prec
    real(c_double), intent(in) :: args(8)
    type(rm_result), intent(out) :: res64
    type(rm_result32), intent(out) :: res32
    logical, intent(out) :: known
    real(c_float) :: a(8)
    integer :: i
    known = .true.
    res64%status = -1_c_int32_t
    res32%status = -1_c_int32_t
    do i = 1, 8
      a(i) = real(args(i), c_float)
    end do
    if (prec == 64) then
      select case (trim(name))
{arms64}
      case default
        known = .false.
      end select
    else
      select case (trim(name))
{arms32}
      case default
        known = .false.
      end select
    end if
  end subroutine call_named

end module replay_support
"""


def replay_program() -> str:
    """Return the fixture replay program."""
    return r"""! Given each function of the header, when it is called from fortran/,
! then its result agrees with the repository fixtures.
program replay
  use, intrinsic :: iso_c_binding, only: c_double, c_float
  use, intrinsic :: iso_fortran_env, only: error_unit
  use replay_support
  implicit none
  character(len=512) :: root
  integer :: rows, faults
  rows = 0
  faults = 0
  call find_root(root)
  call replay_file(root, "tests/fixtures/values.tsv", "standard", 64, rows, faults)
  call replay_file(root, "tests/fixtures/values_f32.tsv", "standard", 32, rows, faults)
  call replay_file(root, "tests/data/drag_more_curve.tsv", "arity", 64, rows, faults)
  call replay_file(root, "tests/data/drag_more_curve_f32.tsv", "arity", 32, rows, faults)
  call replay_file(root, "tests/data/drag_more_simple.tsv", "arity", 64, rows, faults)
  call replay_file(root, "tests/data/drag_more_simple_f32.tsv", "arity", 32, rows, faults)
  call replay_file(root, "tests/data/drag_more_shape.tsv", "arity", 64, rows, faults)
  call replay_file(root, "tests/data/drag_more_shape_f32.tsv", "arity", 32, rows, faults)
  call replay_file(root, "tests/data/fluidization_more.tsv", "arity", 64, rows, faults)
  call replay_file(root, "tests/data/fluidization_more_f32.tsv", "arity", 32, rows, faults)
  call replay_file(root, "tests/data/settling_numbers.tsv", "five", 64, rows, faults)
  call replay_file(root, "tests/data/settling_numbers_f32.tsv", "five", 32, rows, faults)
  call replay_file(root, "tests/data/wall_factor.tsv", "wall", 64, rows, faults)
  call replay_file(root, "tests/data/wall_factor_f32.tsv", "wall", 32, rows, faults)
  call replay_file(root, "tests/data/bed_voidage.tsv", "bed", 64, rows, faults)
  call replay_file(root, "tests/data/bed_voidage_f32.tsv", "bed", 32, rows, faults)
  call replay_file(root, "tests/data/fluid_sphere.tsv", "sphere", 64, rows, faults)
  call replay_file(root, "tests/data/fluid_sphere_f32.tsv", "sphere", 32, rows, faults)
  call replay_file(root, "tests/data/x34.tsv", "x34", 64, rows, faults)
  call replay_file(root, "tests/data/x34.tsv", "x34", 32, rows, faults)
  call require_seen(faults)
  if (rows < 4000) then
    write(error_unit, "(a, i0)") "too few fixture rows: ", rows
    faults = faults + 1
  end if
  if (faults /= 0) then
    write(error_unit, "(a, i0)") "replay faults ", faults
    error stop 1
  end if
  write(*, "(a, i0)") "replay ok ", rows
contains

  subroutine find_root(root)
    character(len=*), intent(out) :: root
    character(len=512) :: env
    integer :: n
    call get_environment_variable("RICEMATH_FLUIDPARTICLES_ROOT", env, length=n)
    if (n > 0) then
      root = env(1:n)
      if (root_ok(root)) return
    end if
    if (root_ok("..")) then
      root = ".."
      return
    end if
    if (root_ok(".")) then
      root = "."
      return
    end if
    error stop "cannot find tests/fixtures/values.tsv"
  end subroutine find_root

  function root_ok(root) result(ok)
    character(len=*), intent(in) :: root
    logical :: ok
    inquire(file=trim(root)//"/tests/fixtures/values.tsv", exist=ok)
  end function root_ok

  subroutine replay_file(root, rel, kind, prec, rows, faults)
    character(len=*), intent(in) :: root, rel, kind
    integer, intent(in) :: prec
    integer, intent(inout) :: rows, faults
    character(len=8192) :: line
    character(len=512) :: path
    integer :: unit, ios
    path = trim(root)//"/"//rel
    open(newunit=unit, file=trim(path), status="old", action="read", iostat=ios)
    if (ios /= 0) then
      write(error_unit, "(a)") "cannot open "//trim(path)
      error stop 1
    end if
    do
      read(unit, "(A)", iostat=ios) line
      if (ios /= 0) exit
      if (len_trim(line) == 0) cycle
      if (line(1:1) == "#") cycle
      if (line(1:9) == "function"//achar(9)) cycle
      call replay_line(trim(line), kind, prec, rel, rows, faults)
      if (faults >= 8) exit
    end do
    close(unit)
  end subroutine replay_file

  subroutine replay_line(line, kind, prec, rel, rows, faults)
    character(len=*), intent(in) :: line, kind, rel
    integer, intent(in) :: prec
    integer, intent(inout) :: rows, faults
    character(len=512) :: fields(16)
    integer :: nfields
    call split_on(line, achar(9), fields, nfields)
    if (kind == "standard") then
      call play_standard(fields, nfields, prec, line, rows, faults)
    else if (kind == "arity") then
      call play_arity(fields, nfields, prec, line, rows, faults)
    else if (kind == "five") then
      call play_five(fields, nfields, prec, line, rows, faults)
    else if (kind == "wall") then
      call play_wall(fields, nfields, prec, line, rows, faults)
    else if (kind == "bed") then
      call play_bed(fields, nfields, prec, line, rows, faults)
    else if (kind == "sphere") then
      call play_sphere(fields, nfields, prec, line, rows, faults)
    else if (kind == "x34") then
      call play_x34(fields, nfields, prec, line, rows, faults)
    else
      write(error_unit, "(a)") "unknown kind "//kind//" in "//rel
      faults = faults + 1
    end if
  end subroutine replay_line

  subroutine play_standard(fields, nfields, prec, line, rows, faults)
    character(len=512), intent(in) :: fields(16)
    integer, intent(in) :: nfields, prec
    character(len=*), intent(in) :: line
    integer, intent(inout) :: rows, faults
    real(c_double) :: args(8), oracle, scale, kval
    integer :: i, n
    character(len=64) :: name, variant
    if (nfields < 12) then
      call fault(line, "short row", faults)
      return
    end if
    name = fields(1)(1:len(name))
    variant = fields(2)(1:len(variant))
    n = 0
    args = 0.0_c_double
    do i = 3, 7
      if (trim(fields(i)) == "-") cycle
      n = n + 1
      if (.not. parse_real(fields(i), args(n))) then
        call fault(line, "bad number", faults)
        return
      end if
    end do
    if (trim(fields(8)) == "-") then
      if (.not. parse_real(fields(9), oracle)) then
        call fault(line, "bad oracle", faults)
        return
      end if
      if (.not. parse_real(fields(11), scale)) then
        call fault(line, "bad scale", faults)
        return
      end if
      if (.not. parse_real(fields(12), kval)) then
        call fault(line, "bad k", faults)
        return
      end if
      call check_value(name, prec, variant, args, oracle, scale, kval, .false., line, rows, faults)
    else
      call check_error(name, prec, variant, args, fields(8), line, rows, faults)
    end if
  end subroutine play_standard

  subroutine play_arity(fields, nfields, prec, line, rows, faults)
    character(len=512), intent(in) :: fields(16)
    integer, intent(in) :: nfields, prec
    character(len=*), intent(in) :: line
    integer, intent(inout) :: rows, faults
    real(c_double) :: args(8), oracle, kval
    integer :: n, i
    character(len=64) :: name
    name = fields(1)(1:len(name))
    n = arity_of(name)
    if (n < 0 .or. nfields < n + 4) then
      call fault(line, "arity row", faults)
      return
    end if
    args = 0.0_c_double
    do i = 1, n
      if (.not. parse_real(fields(i + 1), args(i))) then
        call fault(line, "bad number", faults)
        return
      end if
    end do
    if (trim(fields(n + 2)) == "-") then
      if (.not. parse_real(fields(n + 3), oracle)) then
        call fault(line, "bad oracle", faults)
        return
      end if
      if (.not. parse_real(fields(n + 4), kval)) then
        call fault(line, "bad k", faults)
        return
      end if
      call check_value(name, prec, "-", args, oracle, abs(oracle), kval, .false., @LRF@
    else
      call check_error(name, prec, "-", args, fields(n + 2), line, rows, faults)
    end if
  end subroutine play_arity

  subroutine play_five(fields, nfields, prec, line, rows, faults)
    character(len=512), intent(in) :: fields(16)
    integer, intent(in) :: nfields, prec
    character(len=*), intent(in) :: line
    integer, intent(inout) :: rows, faults
    real(c_double) :: args(8), oracle, kval
    integer :: i
    if (nfields < 9) then
      call fault(line, "five row", faults)
      return
    end if
    args = 0.0_c_double
    do i = 1, 5
      if (.not. parse_real(fields(i + 1), args(i))) then
        call fault(line, "bad number", faults)
        return
      end if
    end do
    if (trim(fields(7)) == "-") then
      if (.not. parse_real(fields(8), oracle) .or. .not. parse_real(fields(9), kval)) then
        call fault(line, "bad oracle", faults)
        return
      end if
      call check_value(fields(1), prec, "-", args, oracle, abs(oracle), kval, .false., @LRF@
    else
      call check_error(fields(1), prec, "-", args, fields(7), line, rows, faults)
    end if
  end subroutine play_five

  subroutine play_wall(fields, nfields, prec, line, rows, faults)
    character(len=512), intent(in) :: fields(16)
    integer, intent(in) :: nfields, prec
    character(len=*), intent(in) :: line
    integer, intent(inout) :: rows, faults
    real(c_double) :: args(8), re, wall, oracle, kval
    integer :: n
    if (nfields < 6) then
      call fault(line, "wall row", faults)
      return
    end if
    if (.not. parse_real(fields(2), re) .or. .not. parse_real(fields(3), wall)) then
      call fault(line, "bad number", faults)
      return
    end if
    n = arity_of(fields(1))
    args = 0.0_c_double
    if (n == 1) then
      args(1) = wall
    else
      args(1) = re
      args(2) = wall
    end if
    if (trim(fields(4)) == "-") then
      if (.not. parse_real(fields(5), oracle) .or. .not. parse_real(fields(6), kval)) then
        call fault(line, "bad oracle", faults)
        return
      end if
      call check_value(fields(1), prec, "-", args, oracle, abs(oracle), kval, .false., @LRF@
    else
      call check_error(fields(1), prec, "-", args, fields(4), line, rows, faults)
    end if
  end subroutine play_wall

  subroutine play_bed(fields, nfields, prec, line, rows, faults)
    character(len=512), intent(in) :: fields(16)
    integer, intent(in) :: nfields, prec
    character(len=*), intent(in) :: line
    integer, intent(inout) :: rows, faults
    real(c_double) :: args(8), oracle, kval, scale
    integer :: n, i
    n = arity_of(fields(1))
    if (n < 0 .or. nfields < n + 3) then
      call fault(line, "bed row", faults)
      return
    end if
    args = 0.0_c_double
    do i = 1, n
      if (.not. parse_real(fields(i + 1), args(i))) then
        call fault(line, "bad number", faults)
        return
      end if
    end do
    if (.not. parse_real(fields(n + 2), oracle) .or. .not. parse_real(fields(n + 3), kval)) then
      call fault(line, "bad oracle", faults)
      return
    end if
    scale = max(abs(oracle), 1.0_c_double)
    call check_value(fields(1), prec, "-", args, oracle, scale, kval, .false., line, rows, faults)
  end subroutine play_bed

  subroutine play_sphere(fields, nfields, prec, line, rows, faults)
    character(len=512), intent(in) :: fields(16)
    integer, intent(in) :: nfields, prec
    character(len=*), intent(in) :: line
    integer, intent(inout) :: rows, faults
    real(c_double) :: args(8), oracle, kval, scale, rp, rf
    integer :: i
    character(len=64) :: name
    name = fields(1)(1:len(name))
    args = 0.0_c_double
    if (trim(name) == "hadamard_rybczynski_terminal_velocity") then
      if (nfields < 9) then
        call fault(line, "terminal row", faults)
        return
      end if
      do i = 1, 6
        if (.not. parse_real(fields(i + 1), args(i))) then
          call fault(line, "bad number", faults)
          return
        end if
      end do
      if (.not. parse_real(fields(8), oracle) .or. .not. parse_real(fields(9), kval)) then
        call fault(line, "bad oracle", faults)
        return
      end if
      rp = args(2)
      rf = args(3)
      if (abs(rp - rf) <= 0.0_c_double) then
        scale = max(abs(oracle), 1.0_c_double)
      else
        scale = abs(oracle) + abs(oracle) * (abs(rp) + abs(rf)) / abs(rp - rf)
      end if
      call check_value(name, prec, "-", args, oracle, scale, kval, .false., line, rows, faults)
      return
    end if
    if (nfields < 7) then
      call fault(line, "sphere row", faults)
      return
    end if
    if (trim(fields(4)) == "X") return
    if (trim(name) == "hadamard_rybczynski_factor") then
      if (.not. parse_real(fields(2), args(1))) then
        call fault(line, "bad number", faults)
        return
      end if
    else
      if (.not. parse_real(fields(2), args(1)) .or. .not. parse_real(fields(3), args(2))) then
        call fault(line, "bad number", faults)
        return
      end if
    end if
    if (trim(fields(5)) == "-") then
      if (.not. parse_real(fields(6), oracle) .or. .not. parse_real(fields(7), kval)) then
        call fault(line, "bad oracle", faults)
        return
      end if
      call check_value(name, prec, "-", args, oracle, abs(oracle), kval, .false., @LRF@
    else
      call check_error(name, prec, "-", args, fields(5), line, rows, faults)
    end if
  end subroutine play_sphere

  subroutine play_x34(fields, nfields, prec, line, rows, faults)
    character(len=512), intent(in) :: fields(16)
    integer, intent(in) :: nfields, prec
    character(len=*), intent(in) :: line
    integer, intent(inout) :: rows, faults
    character(len=512) :: parts(8)
    character(len=64) :: name
    real(c_double) :: args(8), want, tol
    integer :: nparts, i, k
    if (nfields < 3) return
    name = canonical(fields(1))
    k = fun_index(name)
    if (k == 0) return
    call split_on(fields(2), ",", parts, nparts)
    if (nparts > 8) then
      call fault(line, "too many args", faults)
      return
    end if
    args = 0.0_c_double
    do i = 1, nparts
      if (.not. parse_real(parts(i), args(i))) then
        call fault(line, "bad number", faults)
        return
      end if
    end do
    if (.not. parse_real(fields(3), want)) then
      call fault(line, "bad oracle", faults)
      return
    end if
    if (prec == 64) then
      tol = 1.0e-13_c_double
    else
      tol = 3.0e-5_c_double
    end if
    call check_value(name, prec, "-", args, want, max(abs(want), 1.0e-12_c_double), &
      tol, .true., line, rows, faults)
  end subroutine play_x34

  subroutine check_value(name, prec, variant, args, oracle, scale, kval, direct, line, rows, faults)
    character(len=*), intent(in) :: name, variant, line
    integer, intent(in) :: prec
    real(c_double), intent(in) :: args(8), oracle, scale, kval
    logical, intent(in) :: direct
    integer, intent(inout) :: rows, faults
    type(rm_result) :: res64
    type(rm_result32) :: res32
    real(c_double) :: got, eps, bound
    integer :: status, kind
    logical :: known
    call call_named(name, prec, variant, args, res64, res32, known)
    rows = rows + 1
    if (.not. known) then
      call fault(line, "unknown function", faults)
      return
    end if
    if (prec == 64) then
      status = res64%status
      got = res64%value
      eps = epsilon(1.0_c_double)
    else
      status = res32%status
      got = real(res32%value, c_double)
      eps = real(epsilon(1.0_c_float), c_double)
    end if
    if (status /= 0) then
      call fault(line, "unexpected status", faults)
      return
    end if
    if (direct) then
      bound = kval * scale
    else if (scale <= 0.0_c_double) then
      if (.not. (got <= oracle .and. got >= oracle)) call fault(line, "not exact", faults)
      return
    else
      bound = kval * eps * scale
    end if
    if (abs(got - oracle) > bound) call fault(line, "outside bound", faults)
    kind = status
  end subroutine check_value

  subroutine check_error(name, prec, variant, args, expect, line, rows, faults)
    character(len=*), intent(in) :: name, variant, expect, line
    integer, intent(in) :: prec
    real(c_double), intent(in) :: args(8)
    integer, intent(inout) :: rows, faults
    type(rm_result) :: res64
    type(rm_result32) :: res32
    character(len=64) :: label, field, got_field
    integer :: status, kind, slash
    logical :: known
    call call_named(name, prec, variant, args, res64, res32, known)
    rows = rows + 1
    if (.not. known) then
      call fault(line, "unknown function", faults)
      return
    end if
    if (prec == 64) then
      status = res64%status
      kind = res64%kind
      got_field = res64%field
    else
      status = res32%status
      kind = res32%kind
      got_field = res32%field
    end if
    if (status == 0) then
      call fault(line, "missing error", faults)
      return
    end if
    slash = index(expect, ":")
    if (slash == 0 .and. trim(expect) /= "NoValue" .and. trim(expect) /= "NoConvergence" &
        .and. trim(expect) /= "InvalidInput" .and. trim(expect) /= "OutOfRange") then
      label = "InvalidInput"
      field = expect
    else if (slash == 0) then
      label = expect
      field = ""
    else
      label = expect(1:slash - 1)
      field = expect(slash + 1:)
    end if
    if (kind_label(kind) /= trim(label)) then
      call fault(line, "wrong kind", faults)
      return
    end if
    if (field /= "" .and. trim(got_field) /= trim(field)) then
      call fault(line, "wrong field "//trim(got_field), faults)
    end if
  end subroutine check_error

  function kind_label(kind) result(label)
    integer, intent(in) :: kind
    character(len=16) :: label
    select case (kind)
    case (1)
      label = "InvalidInput"
    case (2)
      label = "OutOfRange"
    case (3)
      label = "NoValue"
    case (4)
      label = "NoConvergence"
    case default
      label = "Other"
    end select
  end function kind_label

  subroutine require_seen(faults)
    integer, intent(inout) :: faults
    integer :: i
    do i = 1, nfun
      if (.not. seen64(i) .or. .not. seen32(i)) then
        write(error_unit, "(a)") "function not replayed: "//trim(fun_names(i))
        faults = faults + 1
      end if
    end do
  end subroutine require_seen

  subroutine fault(line, why, faults)
    character(len=*), intent(in) :: line, why
    integer, intent(inout) :: faults
    faults = faults + 1
    if (faults <= 8) write(error_unit, "(a)") trim(why)//": "//line(1:min(len_trim(line), 240))
  end subroutine fault

  subroutine split_on(line, sep, fields, nfields)
    character(len=*), intent(in) :: line, sep
    character(len=*), intent(out) :: fields(:)
    integer, intent(out) :: nfields
    integer :: i, start, n, cap
    cap = size(fields)
    n = len_trim(line)
    nfields = 0
    start = 1
    do i = 1, n
      if (line(i:i) == sep) then
        nfields = nfields + 1
        if (nfields <= cap) fields(nfields) = line(start:i - 1)
        start = i + 1
      end if
    end do
    nfields = nfields + 1
    if (nfields <= cap) fields(nfields) = line(start:n)
    if (nfields > cap) nfields = cap
  end subroutine split_on

  function parse_real(text, x) result(ok)
    character(len=*), intent(in) :: text
    real(c_double), intent(out) :: x
    logical :: ok
    character(len=128) :: buf
    integer :: ios
    buf = adjustl(text)
    ok = .false.
    if (buf == "" .or. trim(buf) == "-") return
    if (lower(trim(buf)) == "nan") then
      x = ieee_quiet(x)
      ok = .true.
      return
    end if
    if (lower(trim(buf)) == "inf" .or. lower(trim(buf)) == "+inf") then
      x = ieee_positive_inf_value(x)
      ok = .true.
      return
    end if
    if (lower(trim(buf)) == "-inf") then
      x = ieee_negative_inf_value(x)
      ok = .true.
      return
    end if
    read(buf, *, iostat=ios) x
    ok = ios == 0
  end function parse_real

  function lower(text) result(out)
    character(len=*), intent(in) :: text
    character(len=len(text)) :: out
    integer :: i, c
    out = text
    do i = 1, len(text)
      c = iachar(text(i:i))
      if (c >= iachar("A") .and. c <= iachar("Z")) out(i:i) = achar(c + 32)
    end do
  end function lower

  function ieee_quiet(x) result(y)
    real(c_double), intent(in) :: x
    real(c_double) :: y
    y = ieee_value(x, ieee_quiet_nan)
  end function ieee_quiet

  function ieee_positive_inf_value(x) result(y)
    real(c_double), intent(in) :: x
    real(c_double) :: y
    y = ieee_value(x, ieee_positive_inf)
  end function ieee_positive_inf_value

  function ieee_negative_inf_value(x) result(y)
    real(c_double), intent(in) :: x
    real(c_double) :: y
    y = ieee_value(x, ieee_negative_inf)
  end function ieee_negative_inf_value

end program replay
""".replace("@LRF@", "line, rows, faults)")


def errors_program() -> str:
    """Return the error-status program."""
    return """! Given input the C library rejects, when a function is called, then the
! caller gets a status and the process does not stop.
program errors
  use, intrinsic :: iso_c_binding, only: c_double, c_float, c_int32_t
  use, intrinsic :: iso_fortran_env, only: error_unit
  use ricemath_fluidparticles
  implicit none
  type(rm_result) :: bad, good, later
  type(rm_result32) :: bad32, good32
  character(len=32) :: text

  bad = stokes_drag_coefficient(10.0_c_double)
  if (bad%status == 0_c_int32_t) call die("stokes 10 returned a value")
  if (bad%kind /= RM_FLUIDPARTICLES_OUT_OF_RANGE) call die("stokes 10 kind")
  if (trim(bad%field) /= "re") call die("stokes 10 field")
  if (trim(error_kind_name(bad%status)) /= "out_of_range") call die("kind name")
  if (error_kind(bad%status) /= RM_FLUIDPARTICLES_OUT_OF_RANGE) call die("error_kind")
  good = stokes_drag_coefficient(0.5_c_double)
  if (good%status /= 0_c_int32_t) call die("call after out_of_range failed")

  bad32 = stokes_drag_coefficient_f32(10.0_c_float)
  if (bad32%status == 0_c_int32_t) call die("f32 stokes 10 returned a value")
  if (bad32%kind /= RM_FLUIDPARTICLES_OUT_OF_RANGE) call die("f32 kind")
  good32 = stokes_drag_coefficient_f32(0.5_c_float)
  if (good32%status /= 0_c_int32_t) call die("f32 call after error failed")

  later = particle_reynolds_number(1.0_c_double, -1.0_c_double, 1000.0_c_double, 0.001_c_double)
  if (later%kind /= RM_FLUIDPARTICLES_INVALID_INPUT) call die("invalid kind")
  if (trim(later%field) /= "diameter") call die("invalid field")
  good = particle_reynolds_number(0.0_c_double, 1.0e-4_c_double, 1000.0_c_double, 0.001_c_double)
  if (good%status /= 0_c_int32_t) call die("call after invalid input failed")

  text = version()
  if (index(text, ".") == 0) call die("version")
  write(*, "(a)") "errors ok"
contains
  subroutine die(msg)
    character(len=*), intent(in) :: msg
    write(error_unit, "(a)") msg
    error stop 1
  end subroutine die
end program errors
"""


def example_program() -> str:
    """Return the user example."""
    return """program example
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
  use ricemath_fluidparticles
  implicit none
  type(rm_result) :: speed, re, bad, good
  speed = settling_velocity(RM_FLUIDPARTICLES_LAW_SCHILLER_NAUMANN, 1.0_c_double, &
    0.0001_c_double, 2650.0_c_double, 1000.0_c_double, 0.001_c_double, 9.80665_c_double)
  re = particle_reynolds_number(speed%value, 0.0001_c_double, 1000.0_c_double, 0.001_c_double)
  if (speed%status == 0_c_int32_t .and. re%status == 0_c_int32_t) then
    write(*, "(a, f8.6, a)") "settling speed: ", speed%value, " m/s"
    write(*, "(a, f6.4)") "Reynolds number: ", re%value
  else
    write(*, "(a)") "error"
  end if
  bad = stokes_drag_coefficient(10.0_c_double)
  write(*, "(a, a, a, a)") trim(error_kind_name(bad%status)), " ", trim(bad%field), &
    " "//trim(bad%reason)
  good = stokes_drag_coefficient(0.5_c_double)
  write(*, "(a, f0.1)") "Stokes Cd: ", good%value
end program example
"""


def measured_example_program() -> str:
    """Return the example of the optional measured calls."""
    return """program measured
  use, intrinsic :: iso_c_binding, only: c_double
  use ricemath_fluidparticles
  implicit none
  type(rm_result) :: plain
  type(rm_measured_result) :: r
  plain = stokes_drag_coefficient(0.5_c_double)
  write(*, "(a, f0.1)") "plain Stokes Cd: ", plain%value
  r = stokes_drag_coefficient(rm_measured(0.5_c_double, 0.005_c_double))
  write(*, "(a, f0.1, a, f0.2)") "measured Stokes Cd: ", r%value, " +/- ", r%std_dev
  write(*, "(a, i0)") "note: ", r%note
  r = stokes_drag_coefficient(rm_measured(0.99_c_double, 0.01_c_double))
  write(*, "(a, f0.2, a, f0.2)") "near the limit: ", r%value, " +/- ", r%std_dev
  write(*, "(a)") trim(note_text(r%note))//": "//trim(r%note_input)
end program measured
"""


def page_program() -> str:
    """Return the program that checks the README example block."""
    return r"""program page
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
  use, intrinsic :: iso_fortran_env, only: error_unit
  use ricemath_fluidparticles
  implicit none
  type(rm_result) :: speed, re, bad, good
  character(len=512) :: root, path
  character(len=8192) :: text
  character(len=160) :: line1, line2, line3, line4
  integer :: unit, ios, n
  character(len=512) :: env
  call get_environment_variable("RICEMATH_FLUIDPARTICLES_ROOT", env, length=n)
  if (n > 0) then
    root = env(1:n)
  else
    root = ".."
  end if
  path = trim(root)//"/fortran/README.md"
  open(newunit=unit, file=trim(path), status="old", action="read", iostat=ios)
  if (ios /= 0) then
    write(error_unit, "(a)") "cannot open "//trim(path)
    error stop 1
  end if
  text = ""
  do
    read(unit, "(A)", iostat=ios) line1
    if (ios /= 0) exit
    if (len_trim(text) + len_trim(line1) + 1 < len(text)) then
      text = trim(text)//new_line("a")//trim(line1)
    end if
  end do
  close(unit)
  speed = settling_velocity(RM_FLUIDPARTICLES_LAW_SCHILLER_NAUMANN, 1.0_c_double, &
    0.0001_c_double, 2650.0_c_double, 1000.0_c_double, 0.001_c_double, 9.80665_c_double)
  re = particle_reynolds_number(speed%value, 0.0001_c_double, 1000.0_c_double, 0.001_c_double)
  write(line1, "(a, f8.6, a)") "settling speed: ", speed%value, " m/s"
  write(line2, "(a, f6.4)") "Reynolds number: ", re%value
  bad = stokes_drag_coefficient(10.0_c_double)
  write(line3, "(a, a, a, a)") trim(error_kind_name(bad%status)), " ", trim(bad%field), &
    " "//trim(bad%reason)
  good = stokes_drag_coefficient(0.5_c_double)
  write(line4, "(a, f0.1)") "Stokes Cd: ", good%value
  if (index(text, trim(line1)) == 0) call missing(line1)
  if (index(text, trim(line2)) == 0) call missing(line2)
  if (index(text, trim(line3)) == 0) call missing(line3)
  if (index(text, trim(line4)) == 0) call missing(line4)
  if (speed%status /= 0_c_int32_t .or. good%status /= 0_c_int32_t) error stop 1
  if (bad%status == 0_c_int32_t) error stop 1
  write(*, "(a)") "page ok"
contains
  subroutine missing(line)
    character(len=*), intent(in) :: line
    write(error_unit, "(a)") "README is missing: "//trim(line)
    error stop 1
  end subroutine missing
end program page
"""


def fpm_toml() -> str:
    """Return fpm.toml."""
    return """name = "ricemath_fluidparticles"
version = "0.1.2"
license = "MIT"
author = "Kevin J. Rice"
copyright = "Copyright (c) 2026 Kevin J. Rice"
description = "Particles in a fluid: drag, settling, packed beds and fluidization."

[library]
source-dir = "src"

[build]
auto-executables = true
auto-tests = true
auto-examples = true
link = ["ricemath_fluid_particles_capi"]
"""


def function_sections(md: str) -> list[tuple[str, str]]:
    """Return (name, body) for each ### section, body without Method."""
    found = []
    for part in re.split(r"^### ", md, flags=re.MULTILINE)[1:]:
        head, _, body = part.partition("\n")
        body = re.split(r"^## ", body, flags=re.MULTILINE)[0]
        name = re.split(r"[\s(]", head.replace("`", "").strip())[0]
        body = re.split(r"^\*\*Method:\*\*", body, flags=re.MULTILINE)[0].strip()
        found.append((name, body))
    return found


def fortran_sig(fn: dict[str, Any]) -> str:
    """Return a short Fortran call for the README."""
    name = fn["name"]
    args = []
    for arg in inputs(fn):
        if arg["kind"] == "ctx":
            continue
        if arg["kind"] in ("fun64", "fun32"):
            args.append("drag")
        else:
            args.append(arg["name"])
    result = "rm_result32" if is_f32(name) else "rm_result"
    return f"`{name}({', '.join(args)})` returns `{result}`."


def readme_text(
    laws: list[tuple[str, int]],
    functions: list[dict[str, Any]],
    lang: str,
    foot: str,
    intro: str,
) -> str:
    """Return the user page. Example numbers are filled after the example runs."""
    sections = dict(function_sections(FUNCTIONS.read_text(encoding="utf-8")))
    by_name = {fn["name"]: fn for fn in functions}
    documented = []
    for name, _body in function_sections(FUNCTIONS.read_text(encoding="utf-8")):
        if name in NOT_IN or name not in by_name:
            continue
        fn = by_name[name]
        if is_f32(name) or role(fn) == "special":
            continue
        documented.append(name)
    chunks = []
    for name in documented:
        fn = by_name[name]
        f32 = by_name[name + "_f32"]
        chunks.extend(
            (
                f"### `{name}`\n\n{sections[name]}\n\n**Fortran:** {fortran_sig(fn)}\n",
                f"The single precision form is {fortran_sig(f32)}\n",
            )
        )
    extra = []
    for fn in f64_functions(functions):
        if fn["name"] in documented:
            continue
        comment = fn.get("comment") or "Gives the result of this function."
        args = "\n".join(
            f"- `{arg['name']}`: input, in SI units (m, kg/m^3, Pa s, m/s, m/s^2, s or Pa/m) "
            "or with no unit."
            for arg in inputs(fn)
            if arg["kind"] not in ("ctx", "fun64", "fun32")
        )
        if any(arg["kind"] in ("fun64", "fun32") for arg in inputs(fn)):
            args = (
                "- `drag`: a `bind(C)` function of the Reynolds number. Pass it with `c_funloc`.\n"
                + args
            )
        extra.append(
            f"### `{fn['name']}`\n\n**In plain words:** {comment}\n\n"
            f"**Inputs:**\n{args}\n\n**Result:** One number. "
            "A status other than 0 means the input was rejected.\n\n"
            f"**Fortran:** {fortran_sig(fn)}\n\n"
            f"The single precision form is {fortran_sig(by_name[fn['name'] + '_f32'])}\n"
        )
    law_line = ", ".join(f"`{code}` = {value}" for code, value in laws)
    not_in = ", ".join(NOT_IN)
    return f"""# Fluid and particle calculations for Fortran

{lang}

{intro}

This page tells you how to call the library from Fortran. The package calls the ricemath C \
library. You give sizes, densities and fluid properties in SI units (metres, kilograms, seconds). \
Each function returns a result. When the input is not valid, the status is not zero and your \
program keeps running.

## Install

You need gfortran, the Fortran Package Manager (`fpm`) and a C toolchain. Build the C library, \
then test this package.

```sh
git clone https://github.com/ricemath/ricemath-fluid-particles
cd ricemath-fluid-particles
cargo build --release -p ricemath-fluid-particles-capi
export RICEMATH_LIB="$PWD/target/release"
export LIBRARY_PATH="$RICEMATH_LIB${{LIBRARY_PATH:+:$LIBRARY_PATH}}"
export LD_LIBRARY_PATH="$RICEMATH_LIB${{LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}}"
cd fortran
fpm test --link-flag "-L$RICEMATH_LIB -Wl,-rpath,$RICEMATH_LIB"
```

To use the module in your own fpm project, add `fortran/` as a path dependency and link \
`ricemath_fluid_particles_capi` from the same `RICEMATH_LIB` directory. The shared library is \
`libricemath_fluid_particles_capi.so`. The static library is `libricemath_fluid_particles_capi.a`.

## Example

How fast does a sand grain of 0.1 mm settle in water?

```fortran
program sand
  use iso_c_binding, only: c_double
  use ricemath_fluidparticles, only: rm_result, settling_velocity, &
    particle_reynolds_number, RM_FLUIDPARTICLES_LAW_SCHILLER_NAUMANN
  implicit none
  type(rm_result) :: speed, re
  speed = settling_velocity(RM_FLUIDPARTICLES_LAW_SCHILLER_NAUMANN, 1.0_c_double, &
    0.0001_c_double, 2650.0_c_double, 1000.0_c_double, 0.001_c_double, 9.80665_c_double)
  re = particle_reynolds_number(speed%value, 0.0001_c_double, 1000.0_c_double, 0.001_c_double)
  if (speed%status == 0 .and. re%status == 0) then
    write(*, "(a, f8.6, a)") "settling speed: ", speed%value, " m/s"
    write(*, "(a, f6.4)") "Reynolds number: ", re%value
  else
    write(*, "(a)") "error"
  end if
end program
```

Output:

```text
settling speed: 0.007967 m/s
Reynolds number: 0.7967
```

## Errors

Each function returns `rm_result`. The `_f32` form returns `rm_result32`. `status` is 0 when the \
call worked, and `value` then holds the number. When `status` is not 0, the call failed, `value` \
is 0, and your program keeps running. `kind` is the error class. `field` is the name of the \
input. `reason` is a short explanation. `position` is the zero-based input index.

| kind | name | meaning |
|---|---|---|
| 0 | ok | The call worked. |
| 1 | invalid_input | An input is not allowed. |
| 2 | out_of_range | The input is outside the range of the method. |
| 3 | no_value | The result is not a finite number. |
| 4 | no_convergence | The solver did not finish. |

`error_kind(status)` returns the kind. `error_kind_name(status)` returns the name. `version()` \
returns the version text.

```fortran
bad = stokes_drag_coefficient(10.0_c_double)
write(*, "(a, a, a, a)") trim(error_kind_name(bad%status)), " ", trim(bad%field), &
  " "//trim(bad%reason)
good = stokes_drag_coefficient(0.5_c_double)
write(*, "(a, f0.1)") "Stokes Cd: ", good%value
```

Output:

```text
out_of_range re above the upper end of the stated range of the correlation
Stokes Cd: 48.0
```

The second call runs after the rejected call. The process does not stop.

## Optional uncertainty

Everything above is unchanged: a plain call such as `stokes_drag_coefficient(0.5_c_double)` takes \
real numbers and returns an `rm_result`. This section is for inputs that come from a measurement.

Each double precision function in the list of this page has a second form with the same name. \
Give each input as `rm_measured(value, std_dev)`, with the standard deviation in the unit of the \
input (for a temperature, a difference). An input with no `std_dev` is exact. The result is an \
`rm_measured_result` with `value`, `std_dev`, `gradient`, `note`, `note_input`, and the same \
`status`, `kind`, `field` and `reason` as a plain result. An optional last argument \
`correlation` is an n by n \
matrix; leave it out and the inputs are independent. A negative, infinite or NaN `std_dev` is \
rejected with `std_dev` in the reason. Read `note`: 0 means nothing to report, and \
`note_text(note)` gives the text.

```fortran
{measured_example_program()}```

Output:

```text
{MEASURED_OUTPUT}```

| Call | Result |
|---|---|
| `stokes_drag_coefficient(0.5_c_double)` | `rm_result`, as before |
| `stokes_drag_coefficient(rm_measured(0.5_c_double, 0.005_c_double))` | `rm_measured_result` |

The value of the measured call is bit for bit the value of the plain call. The plain calls do not \
change: their signatures, errors, results and speed are the same, and they need no new argument. \
Measured forms exist for all 74 functions of the in-scope list in \
`docs/uncertainty-scope.md`; the single precision forms follow.

## Particle motion

`basset_history_force(history, dt, diameter, rho_fluid, mu)` returns `rm_result`.
The history is a vector of at least two uniformly spaced relative velocities.
`particle_trajectory_step(drag, state, diameter, rho_particle, rho_fluid, mu, g,
fluid_velocity, dt, ctx)` returns `rm_trajectory_result`: `state` holds the four
components `[x, y, vx, vy]`, and `error` holds the usual status and detail fields.
The callback is a C function pointer and `ctx` is optional, as for terminal velocity.
The `_f32` forms use `rm_result32` and `rm_trajectory_result_f32`. All material
inputs are scalars; `fluid_velocity` has two entries. Inputs are unchanged and
failed trajectory results have zero state. Motion functions have no measured form
in the C header. The replay test is `fortran/test/motion.f90`.

## Functions

Each function below has a double precision form and a form whose name ends in `_f32`. Inputs and \
results use SI units: metre, kilogram, second and pascal. A velocity is in m/s. A density is in \
kg/m^3. A viscosity is in Pa s. Gravity is in m/s^2. A pressure gradient is in Pa/m. A time is in \
s. A number with no unit is a pure number.

A drag law is an integer code: {law_line}. For a sphere law, pass a quiet NaN as `sphericity`. \
For `haider_levenspiel_shape` and `ganser`, pass the sphericity. A function that takes `drag` \
wants `c_funloc` of a `bind(C)` function. That function takes the Reynolds number by value and a \
`type(c_ptr)` context, and it returns the drag coefficient. `ctx` is optional and defaults to a \
null pointer.

{chr(10).join(chunks)}

## More functions

These functions use the same result type and the same units.

{chr(10).join(extra)}

Not in this language: {not_in}.

## Release notes

- 0.1.1: first Fortran package. It calls the C library. Each function has a double precision form \
and an `_f32` form.

## Source

The source of this package is in [the fortran folder](https://github.com/ricemath/ricemath-fluid-particles/tree/main/fortran).

{foot}
"""


def attach_comments(header: str, functions: list[dict[str, Any]]) -> None:
    """Copy the C comment above each prototype onto the function."""
    lines = header.splitlines()
    pending = ""
    for line in lines:
        if line.startswith("/*") and line.endswith("*/"):
            pending = line.strip()[2:-2].strip()
        match = re.match(r"^(int32_t|const char \*) (rm_fluidparticles_[A-Za-z0-9_]+)\(", line)
        if not match:
            continue
        name = match.group(2)[len("rm_fluidparticles_") :]
        for fn in functions:
            if fn["name"] == name and not is_f32(name):
                fn["comment"] = pending.rstrip(".") + "."
        if not line.startswith("/*"):
            pending = ""


def reference_rows() -> dict[str, tuple[list[str], list[str], str, list[str], str]]:
    """Return the _propagate rows of tests/data/uncertain_reference.tsv by function name."""
    rows = {}
    path = ROOT / "tests" / "data" / "uncertain_reference.tsv"
    for line in path.read_text(encoding="utf-8").splitlines():
        if line.startswith("#"):
            continue
        cells = line.split("\t")
        if len(cells) != 6 or not cells[0].endswith("_propagate"):
            continue
        rows.setdefault(cells[0][: -len("_propagate")], (cells[1].split(","), cells[2].split(","),
                                                        cells[3], cells[4].split(","), cells[5]))
    return rows


def fnum(text: str) -> str:
    """Return a double literal from a reference cell (read from the file, never typed)."""
    return f"{float(text)!r}_c_double"


def uncertain_program(functions: list[dict[str, Any]]) -> str:
    """Return the program that checks every measured generic against the reference file."""
    rows = reference_rows()
    body = []
    for fn in functions:
        name = fn["name"]
        if name not in rows:
            message = f"no reference row for {name}"
            raise SystemExit(message)
        values, devs, value, grad, sd = rows[name]
        n = len(values)
        measured = [f"rm_measured({fnum(v)}, {fnum(s)})" for v, s in zip(values, devs, strict=True)]
        plain = [fnum(v) for v in values]
        body.extend((
            wrap_call(f"p = {name}(", plain, ")", indent=2),
            wrap_call(f"r = {name}(", measured, ")", indent=2),
            wrap_call(f'call expect(r, p, "{name}", {fnum(value)}, [', [fnum(g) for g in grad],
                      f"], {fnum(sd)})", indent=2),
            wrap_call(f"r = {name}(", [*measured, f"correlation=eye({n})"], ")", indent=2),
            wrap_call(f'call expect(r, p, "{name}", {fnum(value)}, [', [fnum(g) for g in grad],
                      f"], {fnum(sd)})", indent=2),
            wrap_call(
                f"r = {name}(",
                [
                    m.replace(f", {fnum(s)})", ", 0.0_c_double)")
                    for m, s in zip(measured, devs, strict=True)
                ],
                ")",
                indent=2,
            ),
            (
                "  if (r%status /= 0_c_int32_t .or. abs(r%std_dev) > 0.0_c_double) "
                f'call die("{name} exact")'
            ),
        ))
    calls = "\n".join(body)
    return (
        f"""! Given the reference file of the C layer, when each measured"""
f""" generic runs with the correlation
! omitted and supplied, then value, deviation and gradient agree and the nominal value is the plain
! result bit for bit. Exact inputs give zero deviation; a bad deviation names std_dev.
program uncertain
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t, c_int64_t
  use, intrinsic :: iso_fortran_env, only: error_unit
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_positive_inf, ieee_quiet_nan
  use ricemath_fluidparticles
  implicit none
  type(rm_result) :: p
  type(rm_measured_result) :: r
{calls}
  r = stokes_drag_coefficient(rm_measured(0.5_c_double, -1.0_c_double))
  if (r%status == 0_c_int32_t .or. trim(r%field) /= "std_dev") call die("negative std_dev")
  r = stokes_drag_coefficient(rm_measured(0.5_c_double, ieee_value(1.0_c_double,"""
f""" ieee_positive_inf)))
  if (r%status == 0_c_int32_t .or. trim(r%field) /= "std_dev") call die("infinite std_dev")
  r = stokes_drag_coefficient(rm_measured(0.5_c_double, ieee_value(1.0_c_double, ieee_quiet_nan)))
  if (r%status == 0_c_int32_t .or. trim(r%field) /= "std_dev") call die("nan std_dev")
  r = stokes_drag_coefficient(rm_measured(10.0_c_double, 0.0_c_double))
  if (r%status == 0_c_int32_t .or. r%kind /= RM_FLUIDPARTICLES_OUT_OF_RANGE) call"""
f""" die("nominal error")
  r = stokes_drag_coefficient(rm_measured(0.99_c_double, 0.01_c_double))
  if (r%status /= 0_c_int32_t .or. r%note_kind /= RM_FLUIDPARTICLES_NOTE_NEAR_LIMIT) call"""
f""" die("near_limit")
  if (index(note_text(r%note), "near_limit") == 0 .or. trim(r%note_input) /= "re") call"""
f""" die("note text")
  write(*, "(a)") "uncertain ok"
contains
  function eye(n) result(m)
    integer, intent(in) :: n
    real(c_double) :: m(n, n)
    integer :: i
    m = 0.0_c_double
    do i = 1, n
      m(i, i) = 1.0_c_double
    end do
  end function eye

  subroutine expect(r, p, label, value, gradient, sd)
    type(rm_measured_result), intent(in) :: r
    type(rm_result), intent(in) :: p
    character(len=*), intent(in) :: label
    real(c_double), intent(in) :: value, gradient(:), sd
    integer :: i
    if (r%status /= 0_c_int32_t) call die(label // " status")
    if (transfer(r%value, 0_c_int64_t) /= transfer(p%value, 0_c_int64_t)) call die(label"""
f""" // " nominal bits")
    if (.not. close(r%value, value)) call die(label // " value")
    if (.not. close(r%std_dev, sd)) call die(label // " std_dev")
    if (size(r%gradient) /= size(gradient)) call die(label // " gradient size")
    if (any(.not. [(close(r%gradient(i), gradient(i)), i = 1, size(gradient))])) call"""
f""" die(label // " gradient")
  end subroutine expect

  logical function close(a, b)
    real(c_double), intent(in) :: a, b
    close = abs(a - b) <= 1.0e-9_c_double * max(abs(b), 1.0e-300_c_double) + 1.0e-300_c_double
  end function close

  subroutine die(msg)
    character(len=*), intent(in) :: msg
    write(error_unit, "(a)") msg
    error stop 1
  end subroutine die
end program uncertain
"""
    )


def sources(laws: list[tuple[str, int]], functions: list[dict[str, Any]]) -> dict[str, str]:
    """Return the generated Fortran files, relative to fortran/."""
    return {
        "fpm.toml": fpm_toml(),
        "src/ricemath_fluidparticles.f90": module_text(laws, functions),
        "test/replay_support.f90": support_text(laws, functions),
        "test/replay.f90": replay_program(),
        "test/errors.f90": errors_program(),
        "test/page.f90": page_program(),
        "test/uncertain.f90": uncertain_program(measured_functions()),
        "example/example.f90": example_program(),
        "example/measured.f90": measured_example_program(),
        ".gitignore": "build/\n",
    }


def measured_coverage() -> None:
    """Fail, naming the function, when a _u function of the C header has no measured form."""
    text = UNCERTAIN_HEADER.read_text(encoding="utf-8")
    wanted = {
        match.group(1)
        for match in re.finditer(r"^int32_t rm_fluidparticles_([a-z0-9_]+)_u\(", text, re.MULTILINE)
        if not match.group(1).endswith("_f32")
    }
    missing = sorted(wanted - {fn["name"] for fn in measured_functions()})
    if missing:
        raise SystemExit("no measured form for: " + ", ".join(missing))


def coverage(functions: list[dict[str, Any]]) -> None:
    """Fail if a header function has no fixture file."""
    covered64 = set()
    covered32 = set()

    def take(path: pathlib.Path, dest: set[str], *, aliases: bool = False) -> None:
        for line in path.read_text(encoding="utf-8").splitlines():
            if not line or line.startswith(("#", "function\t")):
                continue
            name = line.split("\t", 1)[0]
            if aliases:
                if name not in X34:
                    continue
                name = X34[name]
            dest.add(name)

    pairs = [
        ("tests/fixtures/values.tsv", "tests/fixtures/values_f32.tsv", False),
        ("tests/data/drag_more_curve.tsv", "tests/data/drag_more_curve_f32.tsv", False),
        ("tests/data/drag_more_simple.tsv", "tests/data/drag_more_simple_f32.tsv", False),
        ("tests/data/drag_more_shape.tsv", "tests/data/drag_more_shape_f32.tsv", False),
        ("tests/data/fluidization_more.tsv", "tests/data/fluidization_more_f32.tsv", False),
        ("tests/data/settling_numbers.tsv", "tests/data/settling_numbers_f32.tsv", False),
        ("tests/data/wall_factor.tsv", "tests/data/wall_factor_f32.tsv", False),
        ("tests/data/bed_voidage.tsv", "tests/data/bed_voidage_f32.tsv", False),
        ("tests/data/fluid_sphere.tsv", "tests/data/fluid_sphere_f32.tsv", False),
    ]
    for left, right, _alias in pairs:
        take(ROOT / left, covered64)
        take(ROOT / right, covered32)
    take(ROOT / "tests/data/x34.tsv", covered64, aliases=True)
    take(ROOT / "tests/data/x34.tsv", covered32, aliases=True)
    missing = [
        fn["name"]
        for fn in f64_functions(functions)
        if fn["name"] not in covered64 or fn["name"] not in covered32
    ]
    if missing:
        raise SystemExit("no fixture for: " + ", ".join(missing))


def patch_tree() -> None:
    """Update the gate, the page check and the Languages lines."""
    pages = ROOT / "tools" / "check_pages.py"
    text = pages.read_text(encoding="utf-8")
    text2 = text.replace("Fortran|#fortran|", "Fortran|fortran/README.md|")
    text2 = text2.replace(
        'NAMES = ("README.md", "python/README.md", "wasm/js/README.md", "go/README.md", '
        '"r/README.md")',
        'NAMES = ("README.md", "python/README.md", "wasm/js/README.md", "go/README.md", '
        '"r/README.md", "fortran/README.md")',
    )
    if text2 != text:
        pages.write_text(text2, encoding="utf-8")
    under = ROOT / "docs" / "pages" / "under-construction.md"
    body = under.read_text(encoding="utf-8")
    if FORTRAN_SECTION in body:
        under.write_text(body.replace(FORTRAN_SECTION, ""), encoding="utf-8")
    for path in ROOT.rglob("*.md"):
        if ".git" in path.parts:
            continue
        body = path.read_text(encoding="utf-8")
        if OLD_FORTRAN in body:
            path.write_text(body.replace(OLD_FORTRAN, NEW_FORTRAN), encoding="utf-8")
    agents = ROOT / "AGENTS.md"
    agents_text = agents.read_text(encoding="utf-8")
    marker = "12. Fortran rows edit only `fortran/`"
    if marker not in agents_text:
        agents_text = agents_text.replace(
            "\n## 7. Where things are\n",
            "\n12. Fortran rows edit only `fortran/` (this foundation row also edits this file, "
            "`PLAN.md`, `tools/gate.sh`, `tools/check_pages.py` and the Languages line of the "
            "user pages). "
            "The package is an `iso_c_binding` module over `capi/` with `fpm` and no other "
            "dependency. "
            "Keep the Fortran steps of `tools/gate.sh` green. "
            "Link the C library; do not copy its code.\n"
            "\n## 7. Where things are\n",
        )
        agents.write_text(agents_text, encoding="utf-8")
    plan = ROOT / "PLAN.md"
    plan_text = plan.read_text(encoding="utf-8")
    old = "they and the C library `capi/` are not published."
    new = (
        "they and the C library `capi/` are not published. "
        "The Fortran package `fortran/` calls that C library through `iso_c_binding`."
    )
    if old in plan_text and "The Fortran package `fortran/`" not in plan_text:
        plan.write_text(plan_text.replace(old, new), encoding="utf-8")
    gate = ROOT / "tools" / "gate.sh"
    gate_text = gate.read_text(encoding="utf-8")
    gate_text = gate_text.replace(
        'export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:'
        '$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"',
        'export PATH="$HOME/.local/rlang/bin:$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:'
        '$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"',
    )
    if 'step "Fortran: generated sources match the C header (fortran/)"' not in gate_text:
        gate_text = gate_text.replace(
            "bash r/tools/test.sh\n",
            "bash r/tools/test.sh\n" + GATE_BLOCK,
        )
    gate.write_text(gate_text, encoding="utf-8")


def load_pages() -> tuple[str, str]:
    """Load LANG and FOOT from tools/check_pages.py."""
    spec = importlib.util.spec_from_file_location("check_pages", ROOT / "tools" / "check_pages.py")
    if spec is None or spec.loader is None:
        message = "cannot load tools/check_pages.py"
        raise SystemExit(message)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.LANG, module.FOOT


def intro_paragraph() -> str:
    """Return the plain description from functions.md."""
    text = FUNCTIONS.read_text(encoding="utf-8")
    match = re.search(r"## In plain words\n\n(.+?)\n\n## ", text, re.DOTALL)
    if not match:
        msg = "functions.md has no plain-words introduction"
        raise SystemExit(msg)
    return match.group(1).strip()


def emit(
    directory: pathlib.Path, laws: list[tuple[str, int]], functions: list[dict[str, Any]]
) -> None:
    """Write generated sources under directory (a fortran/ folder)."""
    for rel, text in sources(laws, functions).items():
        path = directory / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")


def check(laws: list[tuple[str, int]], functions: list[dict[str, Any]]) -> None:
    """Compare generated sources with the files on disk."""
    with tempfile.TemporaryDirectory() as tmp:
        emit(pathlib.Path(tmp), laws, functions)
        failed = False
        for rel in sources(laws, functions):
            got = (ROOT / "fortran" / rel).read_text(encoding="utf-8")
            want = (pathlib.Path(tmp) / rel).read_text(encoding="utf-8")
            if got != want:
                sys.stderr.write(f"fortran/{rel} does not match the generator\n")
                failed = True
        if failed:
            raise SystemExit(1)
    sys.stdout.write("fortran generator check ok\n")


def main() -> None:
    """Generate the package, or check that the sources match."""
    header = re.sub((
        r"(?m)^(?:/\* [^\n]*\*/\n)?int32_t rm_fluidparticles_"
        r"(?:basset_history_force|particle_trajectory_step)(?:_f32)?\([^\n]*\n"
    ), "", HEADER.read_text(encoding="utf-8"))
    laws, functions = parse_header(header)
    attach_comments(header, functions)
    coverage(functions)
    measured_coverage()
    if "--check" in sys.argv:
        check(laws, functions)
        return
    patch_tree()
    emit(ROOT / "fortran", laws, functions)
    lang, foot = load_pages()
    readme = readme_text(laws, functions, lang, foot, intro_paragraph())
    readme_path = ROOT / "fortran" / "README.md"
    readme_path.write_text(readme, encoding="utf-8")
    sys.stdout.write(f"generated {len(f64_functions(functions))} functions\n")


if __name__ == "__main__":
    main()
