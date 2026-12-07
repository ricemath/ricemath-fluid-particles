"""Replay every native fixture through the Python package with identical bits and errors."""

import os
import struct
from collections import Counter
from collections.abc import Callable
from inspect import signature
from pathlib import Path

import pytest
import ricemath_fluid_particles as fp
from ricemath_fluid_particles._native import ERROR_DETAIL


def _plain(args: list[float], _suffix: str) -> list[object]:
    return list[object](args)


def _law(args: list[float], _suffix: str) -> list[object]:
    code, shape, *rest = args
    return [fp.DragLaw(int(code)), shape, *rest]


def _terminal(args: list[float], suffix: str) -> list[object]:
    code, shape, *rest = args
    return [getattr(fp, "drag_law" + suffix)(int(code), shape), *rest]


# Each entry records the public f64 function and its fixture argument decoder.
FUNCTIONS: dict[str, tuple[Callable[..., float], Callable[..., list[object]]]] = {
    "particle_reynolds_number": (fp.particle_reynolds_number, _plain),
    "packed_bed_reynolds_number": (fp.packed_bed_reynolds_number, _plain),
    "archimedes_number": (fp.archimedes_number, _plain),
    "stokes_drag_coefficient": (fp.stokes_drag_coefficient, _plain),
    "oseen_drag_coefficient": (fp.oseen_drag_coefficient, _plain),
    "schiller_naumann_drag_coefficient": (fp.schiller_naumann_drag_coefficient, _plain),
    "clift_gauvin_drag_coefficient": (fp.clift_gauvin_drag_coefficient, _plain),
    "haider_levenspiel_drag_coefficient": (fp.haider_levenspiel_drag_coefficient, _plain),
    "morrison_drag_coefficient": (fp.morrison_drag_coefficient, _plain),
    "cheng_drag_coefficient": (fp.cheng_drag_coefficient, _plain),
    "khan_richardson_drag_coefficient": (fp.khan_richardson_drag_coefficient, _plain),
    "swamee_ojha_drag_coefficient": (fp.swamee_ojha_drag_coefficient, _plain),
    "rouse_drag_coefficient": (fp.rouse_drag_coefficient, _plain),
    "haider_levenspiel_shape_drag_coefficient": (
        fp.haider_levenspiel_shape_drag_coefficient,
        _plain,
    ),
    "ganser_drag_coefficient": (fp.ganser_drag_coefficient, _plain),
    "ergun_minimum_fluidization_reynolds": (fp.ergun_minimum_fluidization_reynolds, _plain),
    "wen_yu_minimum_fluidization_reynolds": (fp.wen_yu_minimum_fluidization_reynolds, _plain),
    "chitester_minimum_fluidization_reynolds": (fp.chitester_minimum_fluidization_reynolds, _plain),
    "grace_minimum_fluidization_reynolds": (fp.grace_minimum_fluidization_reynolds, _plain),
    "richardson_zaki_exponent": (fp.richardson_zaki_exponent, _plain),
    "garside_al_dibouni_exponent": (fp.garside_al_dibouni_exponent, _plain),
    "rowe_exponent": (fp.rowe_exponent, _plain),
    "hindered_settling_velocity": (fp.hindered_settling_velocity, _plain),
    "expanded_bed_voidage": (fp.expanded_bed_voidage, _plain),
    "ergun_pressure_gradient": (fp.ergun_pressure_gradient, _plain),
    "kta_pressure_gradient": (fp.kta_pressure_gradient, _plain),
    "kozeny_carman_pressure_gradient": (fp.kozeny_carman_pressure_gradient, _plain),
    "ergun_superficial_velocity": (fp.ergun_superficial_velocity, _plain),
    "stokes_relaxation_time": (fp.stokes_relaxation_time, _plain),
    "stokes_transient_velocity": (fp.stokes_transient_velocity, _plain),
    "stokes_transient_distance": (fp.stokes_transient_distance, _plain),
    "stokes_terminal_velocity": (fp.stokes_terminal_velocity, _plain),
    "drag_coefficient": (fp.drag_coefficient, _law),
    "settling_velocity": (fp.settling_velocity, _law),
    "terminal_reynolds_number": (fp.terminal_reynolds_number, _terminal),
    "terminal_velocity": (fp.terminal_velocity, _terminal),
}

# The expanded wasm stream also covers these functions, not yet bound by Python.
UNBOUND = {
    "almedeij_drag_coefficient",
    "ceylan_drag_coefficient",
    "engelund_hansen_drag_coefficient",
    "graf_drag_coefficient",
    "mikhailov_freire_drag_coefficient",
    "wen_yu_voidage_inertial",
    "wen_yu_voidage_viscous",
    "fluidized_bed_pressure_drop",
    "bed_height_at_voidage",
    "richardson_minimum_fluidization_reynolds",
    "saxena_vogel_minimum_fluidization_reynolds",
    "babu_minimum_fluidization_reynolds",
    "thonglimp_minimum_fluidization_reynolds",
}


def read_fixture_rows() -> tuple[list[list[str]], int]:
    """Read the native result file, requiring its path and one final END record."""
    path = os.environ.get("RICEMATH_FLUID_PARTICLES_RESULTS")
    assert path, "RICEMATH_FLUID_PARTICLES_RESULTS must name the native fixture results"
    rows = []
    end = None
    for line in Path(path).read_text(encoding="utf-8").splitlines():
        assert end is None, "record after END"
        if line.startswith("END "):
            end = int(line.removeprefix("END "))
        else:
            cells = line.split("\t")
            assert len(cells) == 8, f"invalid fixture column count: {line}"
            assert cells[0] == "R", f"invalid fixture record: {line}"
            assert cells[1] in ("f64", "f32"), f"unknown precision: {cells[1]}"
            rows.append(cells)
    assert end is not None, "missing END count"
    return rows, end


def compare_row(row: list[str]) -> None:
    """Assert one parsed R record matches; also usable by concurrent replay tests."""
    _tag, precision, name, _row_id, encoded, status, result, field = row
    function, decoder = FUNCTIONS[name]
    suffix = "_f32" if precision == "f32" else ""
    if suffix:
        function = getattr(fp, name + suffix)
    args = [
        struct.unpack("<d", int(bits, 16).to_bytes(8, "little"))[0] for bits in encoded.split(",")
    ]
    expected_status = int(status)
    actual_bits = None
    try:
        value = function(*decoder(args, suffix))
    except fp.FluidParticlesError as error:
        actual_status, actual_name = error.status, error.name
    else:
        actual_status, actual_name = 0, ""
        # Both precisions use f64 encoding; an f32 result is widened without rounding.
        actual_bits = struct.pack("<d", value).hex()
    assert actual_status == expected_status, f"status {actual_status} != {expected_status}"
    if expected_status == 0:
        expected = int(result, 16).to_bytes(8, "little").hex()
        assert actual_bits == expected, f"result bits {actual_bits} != {expected}"
    else:
        expected_name = "" if field == "-" else field
        assert actual_name == expected_name, f"name {actual_name!r} != {expected_name!r}"


def test_fixture_rows_replay() -> None:
    """Given native R rows, when replayed, then all result bits and error fields agree."""
    rows, _end = read_fixture_rows()
    differences = []
    for row in rows:
        if row[2] in UNBOUND:
            continue
        try:
            compare_row(row)
        except (AssertionError, KeyError, ValueError, TypeError) as error:
            differences.append(f"{row[1]} {row[2]} {row[3]}: {error}")
    assert not differences, f"{len(differences)} fixture differences:\n" + "\n".join(
        differences[:10],
    )


def test_every_function_covered() -> None:
    """Given the file, when counted, then 49 functions and 4662 R rows occur."""
    rows, end = read_fixture_rows()
    assert len(FUNCTIONS) == 36
    assert len(UNBOUND) == 13
    assert not UNBOUND.intersection(FUNCTIONS)
    assert {row[2] for row in rows} == set(FUNCTIONS) | UNBOUND
    assert len(rows) == end == 4662
    assert Counter(row[1] for row in rows) == {"f64": 2332, "f32": 2330}
    for precision in ("f64", "f32"):
        assert {row[2] for row in rows if row[1] == precision} == set(FUNCTIONS) | UNBOUND
    assert sum(row[2] not in UNBOUND for row in rows) == 4322


def test_independent_fresh_points() -> None:
    """Given present declarations, when fresh O/X rows run, then independent bounds hold."""
    path = Path(__file__).resolve().parents[2] / "tests/sverif/generated/fresh_points.tsv"
    seen: set[tuple[str, str]] = set()
    for line in path.read_text().splitlines()[2:]:
        precision, name, *cells = line.split("\t")
        if name not in FUNCTIONS:
            # SKIPPED: absent declarations; pending-row evidence is unavailable locally.
            continue
        suffix = "_f32" if precision == "f32" else ""
        args = [float(v) for v in cells[:6] if v != "-"]
        if name in ("drag_coefficient", "settling_velocity"):
            args = [fp.DragLaw.STOKES, 1.0, *args]
        elif name in ("terminal_reynolds_number", "terminal_velocity"):
            args = [lambda re: 24.0 / re, *args, 1.0]
        value = getattr(fp, name + suffix)(*args)
        oracle, scale, k = map(float, cells[6:9])
        bound = scale * k * (2**-23 if suffix else 2**-52)
        assert abs(value - oracle) <= bound, (precision, name, args)
        if cells[9] != "-":
            external = float(cells[9])
            assert abs(value - external) <= bound + abs(external - oracle)
        seen.add((precision, name))
    assert seen == {(p, name) for p in ("f32", "f64") for name in FUNCTIONS}
    declared = set(fp.__all__) - {
        "DragLaw",
        "FluidParticlesError",
        "InvalidInputError",
        "LibraryNotFoundError",
        "NoConvergenceError",
        "NoValueError",
        "OutOfRangeError",
        "__version__",
        "drag_law",
        "drag_law_f32",
    }
    assert declared == set(FUNCTIONS) | {name + "_f32" for name in FUNCTIONS}


def test_live_callback_no_convergence() -> None:
    """Given a failing closure, when each inverse calls it, then its exact error survives."""
    detail = ERROR_DETAIL(code=4, reason=b"independent callback convergence probe")
    error = fp.NoConvergenceError(4, detail)

    def fail(_re: float) -> float:
        raise error

    for suffix in ("", "_f32"):
        for name, args in (
            ("terminal_reynolds_number", (fail, 1.0, 1.0)),
            ("terminal_velocity", (fail, 0.01, 2.0, 1.0, 1.0, 1.0, 1.0)),
        ):
            with pytest.raises(fp.NoConvergenceError) as caught:
                getattr(fp, name + suffix)(*args)
            assert caught.value is error
            assert (error.kind, error.position, error.name, error.reason) == (
                4,
                -1,
                "",
                "independent callback convergence probe",
            )


def test_each_argument_nonfinite_payload() -> None:
    """Given each bound argument, when nonfinite, then its exact named error survives."""
    path = Path(__file__).resolve().parents[2] / "tests/sverif/generated/fresh_points.tsv"
    seen: set[tuple[str, str]] = set()
    for line in path.read_text().splitlines()[2:]:
        precision, name, *cells = line.split("\t")
        if name not in FUNCTIONS or (precision, name) in seen:
            continue
        seen.add((precision, name))
        suffix = "_f32" if precision == "f32" else ""
        args: list[object] = [float(v) for v in cells[:6] if v != "-"]
        if name in ("drag_coefficient", "settling_velocity"):
            args = [fp.DragLaw.STOKES, 1.0, *args]
        elif name in ("terminal_reynolds_number", "terminal_velocity"):
            args = [lambda re: 24.0 / re, *args, 1.0]
        function = getattr(fp, name + suffix)
        for index, parameter in enumerate(signature(function).parameters):
            if parameter in ("law", "drag") or (
                parameter == "sphericity" and name in ("drag_coefficient", "settling_velocity")
            ):
                # Law selection and ignored sphere shape are exercised by existing binding tests.
                continue
            saved = args[index]
            for bad in (float("nan"), float("inf"), float("-inf")):
                args[index] = bad
                with pytest.raises(fp.InvalidInputError) as caught:
                    function(*args)
                error = caught.value
                position = index + (1 if "drag" in signature(function).parameters else 0)
                assert (error.kind, error.position, error.name, error.reason) == (
                    1,
                    position,
                    parameter,
                    "must be finite, greater than 0 and at most 1"
                    if parameter == "sphericity"
                    and name
                    in ("haider_levenspiel_shape_drag_coefficient", "ganser_drag_coefficient")
                    else "must be finite",
                )
            args[index] = saved
    assert len(seen) == 72
