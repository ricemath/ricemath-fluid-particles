"""Concurrent native calls preserve serial result bits and independent errors."""

import ctypes as ct
import struct
import time
from concurrent.futures import ThreadPoolExecutor
from threading import Barrier

import ricemath_fluid_particles as fp
from ricemath_fluid_particles._native import LIB
from test_replay import FUNCTIONS, UNBOUND, read_fixture_rows


def outcome(row: list[str]) -> tuple[object, ...]:
    """Call one fixture case and retain its result bits or complete error identity."""
    suffix = "_f32" if row[1] == "f32" else ""
    function, decoder = FUNCTIONS[row[2]]
    if suffix:
        function = getattr(fp, row[2] + suffix)
    args = [
        struct.unpack("<d", int(bits, 16).to_bytes(8, "little"))[0] for bits in row[4].split(",")
    ]
    try:
        value = function(*decoder(args, suffix))
    except fp.FluidParticlesError as error:
        return (
            type(error),
            error.status,
            error.name,
            error.kind,
            error.status_name,
            error.position,
            error.reason,
        )
    return (struct.pack("<d", value),)


def test_concurrent_calls_equal_serial_bits() -> None:
    """Given all R rows, when eight threads replay four times, then serial bits agree."""
    started = time.monotonic()
    rows, end = read_fixture_rows()
    assert len(rows) == end == 4662
    rows = [row for row in rows if row[2] not in UNBOUND]
    assert len(rows) == 4322
    serial = [outcome(row) for row in rows]
    # docs/c-api.md, "Output, panic and thread rules": the C library keeps no state.
    # Each call owns its detail struct; ctypes releases the Python lock during C calls.
    with ThreadPoolExecutor(max_workers=8) as pool:
        assert list(pool.map(outcome, rows * 4)) == serial * 4
    assert time.monotonic() - started < 20.0


def test_status_decodes_on_another_thread_without_detail() -> None:
    """Given a detail-free failure, when another worker fails, then its code still decodes."""
    barrier = Barrier(2, timeout=5)

    def first_failure() -> int:
        out = ct.c_double()
        code = LIB.rm_fluidparticles_stokes_drag_coefficient(2.0, ct.byref(out), None)
        barrier.wait()
        return code

    with ThreadPoolExecutor(max_workers=2) as pool:
        first = pool.submit(first_failure)

        def decode_after_other_failure() -> tuple[int, int]:
            out = ct.c_double()
            other = LIB.rm_fluidparticles_particle_reynolds_number(
                1.0,
                0.0,
                1000.0,
                0.001,
                ct.byref(out),
                None,
            )
            assert (LIB.rm_fluidparticles_error_kind(other), (other >> 8) - 1) == (1, 1)
            barrier.wait()
            code = first.result(timeout=5)
            return LIB.rm_fluidparticles_error_kind(code), (code >> 8) - 1

        assert pool.submit(decode_after_other_failure).result(timeout=10) == (2, 0)
