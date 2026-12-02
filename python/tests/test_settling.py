"""Given settling inputs, verify native bindings and callback error handling."""

import math
import os
import struct
from pathlib import Path

import pytest
import ricemath_fluid_particles as fp


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("name", ["drag_coefficient", "settling_velocity"])
def test_invalid_law(suffix: str, name: str) -> None:
    """Given law 12, when dispatched, then the C error identifies law."""
    with pytest.raises(fp.InvalidInputError) as caught:
        args = (0.5,) if name == "drag_coefficient" else (1e-4, 2650, 1000, 1e-3, 9.81)
        getattr(fp, name + suffix)(12, 1.0, *args)
    assert (caught.value.status, caught.value.name) == (257, "law")


# Hex patterns captured from one run of the Rust core fixture_results example.
BITS = (
    ("terminal_reynolds_number", "0000000000000000 3972075fff0a741d 00000000 0b903b00"),
    ("terminal_velocity", "3eae29dc6110e004 3f1790b42bd52f04 35714ee1 38bc859e"),
    ("stokes_terminal_velocity", "3eae29dc6110e005 3f1790b42bd52f05 35714ee2 38bc859f"),
    ("stokes_relaxation_time", "3e83c2845c920107 3ee12712e5b08473 341e1422 37093896"),
    ("stokes_transient_velocity", "0000000000000000 3d3c25c268496708 00000000 29e12e13"),
    ("stokes_transient_distance", "0000000000000000 3a0fb0f6be50547b 00000000 107d87b7"),
    ("richardson_zaki_exponent", "401299999999999a 401299999999999a 4094cccd 4094cccd"),
    ("garside_al_dibouni_exponent", "4014666666666666 401466662647c6d3 40a33333 40a33331"),
    ("rowe_exponent", "4012cccccccccccd 4012ccc9616908d5 40966666 4096664b"),
    ("hindered_settling_velocity", "3f847ae147ae147b 3f847ae147ae147b 3c23d70a 3c23d70a"),
    ("expanded_bed_voidage", "0000000000000000 3f50624dd2f1a9fc 00000000 3a83126e"),
    ("ergun_pressure_gradient", "0000000000000000 406075ffdc0a64fe 00000000 4303afff"),
    ("kta_pressure_gradient", "417060942fd1e92e 41b72c68e62af785 4b8304a3 4db96347"),
    ("kozeny_carman_pressure_gradient", "0000000000000000 4063c0ca4587e6b6 00000000 431e0653"),
    ("ergun_superficial_velocity", "0000000000000000 3eb0c6f7a0b5ed8e 00000000 358637bd"),
    ("ergun_minimum_fluidization_reynolds", "0000000000000000 3e086effde13a6f6 00000000 30437800"),
    ("wen_yu_minimum_fluidization_reynolds", "0000000000000000 3e04cca34e3be45a 00000000 3026651a"),
    (
        "chitester_minimum_fluidization_reynolds",
        "0000000000000000 3e0d92281e4d6f18 00000000 306c9141",
    ),
    ("grace_minimum_fluidization_reynolds", "0000000000000000 3e09c511dc38bb3d 00000000 304e288e"),
    ("drag_coefficient", "40a2c00000000000 4038000000000000 45160000 41c00000"),
    ("settling_velocity", "3f82690cc23e8cbb 3f800d2e88e42afb 3c134865 3c006973"),
)


@pytest.mark.parametrize(("name", "bits"), BITS)
@pytest.mark.parametrize("precision", ["f64", "f32"])
def test_core_bits(name: str, bits: str, precision: str) -> None:
    """Given two Rust inputs per precision, when bound, then all 84 results match bits."""
    suffix, fmt, offset = ("", "d", 0) if precision == "f64" else ("_f32", "f", 2)
    records = Path(os.environ["RICEMATH_FLUID_PARTICLES_RESULTS"]).read_text().splitlines()
    cases = [r.split("\t") for r in records if r.startswith(f"R\t{precision}\t{name}\t")]
    valid = [r for r in cases if r[5] == "0"][:2]
    for row, want in zip(valid, bits.split()[offset : offset + 2], strict=True):
        args = [struct.unpack(">d", bytes.fromhex(a))[0] for a in row[4].split(",")]
        if name in ("terminal_reynolds_number", "terminal_velocity"):
            law, shape, *args = args
            args.insert(0, getattr(fp, "drag_law" + suffix)(int(law), shape))
        elif name in ("drag_coefficient", "settling_velocity"):
            args[0] = int(args[0])
        value = getattr(fp, name + suffix)(*args)
        assert struct.pack("<" + fmt, value) == bytes.fromhex(want)[::-1]


def test_examples() -> None:
    """Given the C example inputs, when called, then documented formatting agrees."""
    args = (1e-4, 2650.0, 1000.0, 1e-3, 9.81)
    law = fp.DragLaw.SCHILLER_NAUMANN
    assert format(fp.settling_velocity(law, math.nan, *args), ".15g") == "0.00796963582293183"
    assert format(fp.stokes_terminal_velocity(*args), ".15g") == "0.0089925"

    def callback(re: float) -> float:
        return (24.0 / re) * (1.0 + 0.15 * re**0.687)

    assert format(fp.terminal_velocity(callback, *args, 1000.0), ".15g") == "0.00796963582293183"
    assert format(fp.ergun_pressure_gradient(0.005, 0.4, 0.1, 1000.0, 0.001), ".15g") == "10078.125"
    assert format(fp.settling_velocity_f32(law, math.nan, *args), ".6g") == "0.00796964"


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("name", ["terminal_reynolds_number", "terminal_velocity"])
@pytest.mark.parametrize("bad", [math.nan, math.inf, -math.inf])
def test_nonfinite_callback(suffix: str, name: str, bad: float) -> None:
    """Given a nonfinite callback, when solved, then the native reason survives."""
    args = (16.0, 1000.0) if name.endswith("number") else (1e-4, 2650, 1000, 1e-3, 9.81, 1000)
    with pytest.raises(fp.NoValueError) as caught:
        getattr(fp, name + suffix)(lambda _re: bad, *args)
    assert caught.value.reason == "the drag callback gave a value that is not finite"


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("name", ["terminal_reynolds_number", "terminal_velocity"])
@pytest.mark.parametrize("error_type", [KeyError, KeyboardInterrupt])
def test_callback_exception(suffix: str, name: str, error_type: type[BaseException]) -> None:
    """Given a raising callback, when solved, then the original exception chains C's error."""
    original = error_type("callback failed")
    calls = []

    def drag(_re: float) -> float:
        calls.append(_re)
        raise original

    args = (16.0, 1000.0) if name.endswith("number") else (1e-4, 2650, 1000, 1e-3, 9.81, 1000)
    with pytest.raises(error_type) as caught:
        getattr(fp, name + suffix)(drag, *args)
    assert caught.value is original
    assert isinstance(caught.value.__cause__, fp.NoValueError)
    assert len(calls) == 1
    assert getattr(fp, name + suffix)(getattr(fp, "drag_law" + suffix)(0), *args[:-1], 1) > 0


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_stokes_range(suffix: str) -> None:
    """Given Stokes settling above Re 1, when called, then diameter is out of range."""
    with pytest.raises(fp.OutOfRangeError) as caught:
        getattr(fp, "stokes_terminal_velocity" + suffix)(0.001, 2650, 1000, 0.001, 9.81)
    assert caught.value.name == "diameter"


@pytest.mark.parametrize("law", list(range(12)))
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_laws(law: int, suffix: str) -> None:
    """Given each header code, when wrapped, then enum and integer dispatch agree."""
    shape = 0.8 if law >= 10 else math.inf
    drag = getattr(fp, "drag_coefficient" + suffix)
    assert drag(law, shape, 0.5) == drag(fp.DragLaw(law), shape, 0.5)
    assert getattr(fp, "drag_law" + suffix)(law, shape)(0.5) == drag(law, shape, 0.5)
