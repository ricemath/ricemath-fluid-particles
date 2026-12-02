"""Native ABI declarations and deterministic shared library loading."""

import ctypes as ct
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The configured library or repository release library cannot be loaded."""


class ErrorDetail(ct.Structure):
    """Caller-owned error detail, matching the 208-byte C ABI."""

    _fields_ = list(
        zip(
            [
                "code",
                "set",
                "expected",
                "found",
                "index",
                "expected_value",
                "found_value",
                "field",
                "reason",
            ],
            (
                ct.c_int32,
                ct.c_uint32,
                ct.c_uint64,
                ct.c_uint64,
                ct.c_uint64,
                ct.c_double,
                ct.c_double,
                ct.c_char * 32,
                ct.c_char * 128,
            ),
            strict=True,
        )
    )


ERROR_DETAIL = ErrorDetail
rm_fluidparticles_drag_fn = ct.CFUNCTYPE(ct.c_double, ct.c_double, ct.c_void_p)
rm_fluidparticles_drag_fn_f32 = ct.CFUNCTYPE(ct.c_float, ct.c_float, ct.c_void_p)
# C argument names, excluding the common output and detail pointers.
PROTOTYPES = {
    "particle_reynolds_number": "velocity diameter rho_fluid mu",
    "packed_bed_reynolds_number": "velocity diameter rho_fluid mu voidage",
    "archimedes_number": "diameter rho_particle rho_fluid mu g",
    "stokes_drag_coefficient": "re",
    "oseen_drag_coefficient": "re",
    "schiller_naumann_drag_coefficient": "re",
    "clift_gauvin_drag_coefficient": "re",
    "haider_levenspiel_drag_coefficient": "re",
    "morrison_drag_coefficient": "re",
    "cheng_drag_coefficient": "re",
    "khan_richardson_drag_coefficient": "re",
    "swamee_ojha_drag_coefficient": "re",
    "rouse_drag_coefficient": "re",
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


def load() -> ct.CDLL:
    """Load the override or repository release library and declare every C signature."""
    filename = {
        "darwin": "libricemath_fluid_particles_capi.dylib",
        "win32": "ricemath_fluid_particles_capi.dll",
    }.get(sys.platform, "libricemath_fluid_particles_capi.so")
    fallback = Path(__file__).resolve().parents[2] / "target" / "release" / filename
    override = os.environ.get("RICEMATH_FLUID_PARTICLES_LIB")
    try:
        library = ct.CDLL(override if override is not None else str(fallback))
    except OSError as error:
        message = (
            f"Cannot load RICEMATH_FLUID_PARTICLES_LIB={override!r}; "
            f"repository release library: {fallback}: {error}"
        )
        raise LibraryNotFoundError(message) from error
    for name, parameters in PROTOTYPES.items():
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
