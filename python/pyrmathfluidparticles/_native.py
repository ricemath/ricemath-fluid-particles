"""Native ABI declarations and deterministic shared library loading."""

import ctypes as ct
import importlib.util
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The configured library or repository release library cannot be loaded."""


class ErrorDetail(ct.Structure):
    """Caller-owned error detail, matching the 208-byte C ABI."""

    _fields_ = [
        ("code", ct.c_int32),
        ("set", ct.c_uint32),
        ("expected", ct.c_uint64),
        ("found", ct.c_uint64),
        ("index", ct.c_uint64),
        ("expected_value", ct.c_double),
        ("found_value", ct.c_double),
        ("field", ct.c_char * 32),
        ("reason", ct.c_char * 128),
    ]


ERROR_DETAIL = ErrorDetail
rm_fluidparticles_drag_fn = ct.CFUNCTYPE(ct.c_double, ct.c_double, ct.c_void_p)
rm_fluidparticles_drag_fn_f32 = ct.CFUNCTYPE(ct.c_float, ct.c_float, ct.c_void_p)
SPHERE_NAMES = """stokes oseen schiller_naumann clift_gauvin haider_levenspiel
morrison cheng khan_richardson swamee_ojha rouse"""
PROTOTYPES = {
    "particle_reynolds_number": "velocity diameter rho_fluid mu",
    "packed_bed_reynolds_number": "velocity diameter rho_fluid mu voidage",
    "archimedes_number": "diameter rho_particle rho_fluid mu g",
    **dict.fromkeys((f"{name}_drag_coefficient" for name in SPHERE_NAMES.split()), "re"),
    "haider_levenspiel_shape_drag_coefficient": "re sphericity",
    "ganser_drag_coefficient": "re sphericity",
    "ergun_minimum_fluidization_reynolds": "ar voidage sphericity",
    "wen_yu_minimum_fluidization_reynolds": "ar",
    "chitester_minimum_fluidization_reynolds": "ar",
    "grace_minimum_fluidization_reynolds": "ar",
    "richardson_zaki_exponent": "re wall_ratio",
    "garside_al_dibouni_exponent": "re",
    "rowe_exponent": "re",
    "hindered_settling_velocity": "v_terminal voidage n",
    "expanded_bed_voidage": "velocity v_terminal n",
    "ergun_pressure_gradient": "diameter voidage velocity rho_fluid mu",
    "kta_pressure_gradient": "diameter voidage velocity rho_fluid mu",
    "kozeny_carman_pressure_gradient": "diameter voidage velocity rho_fluid mu",
    "ergun_superficial_velocity": "diameter voidage gradient rho_fluid mu",
    "stokes_relaxation_time": "diameter rho_particle mu",
    "stokes_transient_velocity": "time tau v0 v_terminal",
    "stokes_transient_distance": "time tau v0 v_terminal",
    "stokes_terminal_velocity": "diameter rho_particle rho_fluid mu g",
    "drag_coefficient": "law sphericity re",
    "settling_velocity": "law sphericity diameter rho_particle rho_fluid mu g",
    "terminal_reynolds_number": "drag ctx ar re_max",
    "terminal_velocity": "drag ctx diameter rho_particle rho_fluid mu g re_max",
}
X34_PROTOTYPES = {
    "power_law_particle_reynolds_number": "velocity diameter rho_fluid consistency flow_index",
    "power_law_drag_coefficient_amu": "re flow_index",
    "power_law_drag_coefficient_kmy": "re flow_index",
    "power_law_terminal_velocity_amu": "diameter rho_particle rho_fluid consistency flow_index g",
    "power_law_terminal_velocity_kmy": "diameter rho_particle rho_fluid consistency flow_index g",
    "gravity_yield_number": "yield_stress diameter rho_particle rho_fluid g",
    "eotvos_number": "diameter rho_particle rho_fluid surface_tension g",
    "morton_number": "rho_particle rho_fluid mu surface_tension g",
    "mendelson_bubble_velocity": "diameter rho_fluid surface_tension g",
    "davies_taylor_bubble_velocity": "curvature_radius g",
    "bubble_drag_coefficient_tomiyama_clean": "re eotvos",
    "bubble_drag_coefficient_tomiyama_contaminated": "re eotvos",
    "distorted_drag_coefficient_ishii_zuber": "eotvos",
    "grace_terminal_velocity": "diameter rho_particle rho_fluid mu surface_tension g",
    "random_bed_voidage_jeschar": "diameter_ratio",
    "random_bed_voidage_dixon": "diameter_ratio",
}

MISSING_PROTOTYPES = {
    "di_felice_wall_factor": "re wall_ratio",
    "dimensionless_diameter": "diameter rho_particle rho_fluid mu g",
    "dimensionless_velocity": "velocity rho_particle rho_fluid mu g",
    "ferguson_church_dimensionless_velocity": "d_star c1 c2",
    "francis_wall_factor": "wall_ratio",
    "haberman_sayre_wall_factor": "wall_ratio",
    "hadamard_rybczynski_drag_coefficient": "re viscosity_ratio",
    "hadamard_rybczynski_factor": "viscosity_ratio",
    "hadamard_rybczynski_terminal_velocity": "diameter rho_particle rho_fluid mu mu_particle g",
    "holzer_sommerfeld_drag_coefficient": "re sphericity crosswise_sphericity",
    "munroe_wall_factor": "wall_ratio",
    "stokes_number": "velocity diameter rho_particle mu length",
    "tran_cong_drag_coefficient": "re diameter_ratio circularity",
}


def module_file() -> Path | None:
    """Return the file of the pyo3 module without importing it, or None when it is not found."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    return Path(spec.origin) if spec is not None and spec.origin else None


def load() -> ct.CDLL:
    """Load the override, wheel or repository release library and declare every C signature.

    The order is: ``RICEMATH_FLUID_PARTICLES_LIB`` when set (used alone), else the
    ``_lib/`` copy inside an installed wheel, else ``target/release/`` of this checkout, else the
    file of the pyo3 module (a source package keeps the C functions there; the module is not imported).
    """
    filename = {
        "darwin": "libricemath_fluid_particles_capi.dylib",
        "win32": "ricemath_fluid_particles_capi.dll",
    }.get(sys.platform, "libricemath_fluid_particles_capi.so")
    here = Path(__file__).resolve().parent
    bundled = here / "_lib" / filename
    fallback = here.parents[1] / "target" / "release" / filename
    override = os.environ.get("RICEMATH_FLUID_PARTICLES_LIB")
    if override:
        candidates = [override]
    else:
        candidates = [str(path) for path in (bundled, fallback) if path.is_file()]
        candidates = candidates or [str(fallback)]
        module = module_file()
        if module is not None:
            candidates.append(str(module))
    library = None
    errors = []
    for candidate in candidates:
        try:
            library = ct.CDLL(candidate)
            break
        except OSError as error:
            errors.append(f"{candidate}: {error}")
    if library is None:
        message = (
            f"RICEMATH_FLUID_PARTICLES_LIB={override!r}; wheel={bundled}; "
            f"fallback={fallback}; module file={module_file()}: {'; '.join(errors)}"
        )
        raise LibraryNotFoundError(message)
    for name, parameters in (PROTOTYPES | X34_PROTOTYPES | MISSING_PROTOTYPES).items():
        for suffix, scalar, callback in (
            ("", ct.c_double, rm_fluidparticles_drag_fn),
            ("_f32", ct.c_float, rm_fluidparticles_drag_fn_f32),
        ):
            function = getattr(library, "rm_fluidparticles_" + name + suffix)
            types = {"law": ct.c_int32, "ctx": ct.c_void_p, "drag": callback}
            function.argtypes = [types.get(arg, scalar) for arg in parameters.split()] + [
                ct.POINTER(scalar),
                ct.POINTER(ERROR_DETAIL),
            ]
            function.restype = ct.c_int32
    for name, args, result in (
        ("error_kind", [ct.c_int32], ct.c_int32),
        ("error_kind_name", [ct.c_int32], ct.c_char_p),
        ("version", [], ct.c_char_p),
    ):
        function = getattr(library, "rm_fluidparticles_" + name)
        function.argtypes, function.restype = args, result
    return library


LIB = load()
