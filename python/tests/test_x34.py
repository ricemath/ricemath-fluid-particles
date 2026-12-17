"""X34 functions in Python: each oracle row of tests/data/x34.tsv, f64 and f32, and the pyo3 layer.

This project has no pytest-bdd, so each Given / When / Then criterion is a plain pytest test.
"""

from pathlib import Path

import pyrmathfluidparticles as fp
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests" / "data" / "x34.tsv"
NAMES = {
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
# The relative tolerances of tests/x34.rs and wasm/tests/replay.mjs.
TOLERANCE = {"": 1e-13, "_f32": 3e-5}


def rows() -> list[tuple[str, list[float], float]]:
    """Read the scalar oracle rows."""
    found = []
    for line in DATA.read_text(encoding="utf-8").splitlines():
        if line and not line.startswith("#"):
            short, inputs, want = line.split("\t")[:3]
            if short in NAMES:
                found.append((NAMES[short], [float(x) for x in inputs.split(",")], float(want)))
    return found


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_oracle_rows_agree(suffix: str) -> None:
    """Given each X34 oracle row, when called, then the result is within the Rust tolerance."""
    seen = set()
    for name, args, want in rows():
        got = getattr(fp, name + suffix)(*args)
        assert abs(got - want) <= TOLERANCE[suffix] * max(abs(want), 1e-300) + 1e-300, (name, args)
        seen.add(name)
    assert seen == set(NAMES.values())


def test_pyo3_matches_ctypes(native_pyo3: object) -> None:
    """Given the pyo3 module, when it runs the oracle rows, then it gives the ctypes result."""
    for name, args, _want in rows():
        for suffix in ("", "_f32"):
            assert getattr(native_pyo3, name + suffix)(*args) == getattr(fp, name + suffix)(*args)


def test_out_of_range_raises() -> None:
    """Given a flow index of 2 or a ratio of 0.6, when called, then a library error is raised."""
    with pytest.raises(fp.FluidParticlesError):
        fp.power_law_drag_coefficient_amu(0.5, 2.0)
    with pytest.raises(fp.FluidParticlesError):
        fp.random_bed_voidage_dixon(0.6)
    with pytest.raises(fp.FluidParticlesError):
        fp.eotvos_number_f32(float("nan"), 1.0, 1.0, 1.0, 9.81)
