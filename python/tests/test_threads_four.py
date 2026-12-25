"""Four threads give the serial result bits, and the module keeps the GIL state."""

import importlib
import sys
from concurrent.futures import ThreadPoolExecutor

from test_replay import UNBOUND, read_fixture_rows
from test_threads import outcome


def test_four_threads_equal_one_thread_bits() -> None:
    """Given the replay rows, when four threads run them, then each result equals the serial one."""
    rows, _ = read_fixture_rows()
    rows = [row for row in rows if row[2] not in UNBOUND]
    assert rows
    serial = [outcome(row) for row in rows]
    chunks = [rows[index::4] for index in range(4)]
    with ThreadPoolExecutor(max_workers=4) as pool:
        parts = list(pool.map(lambda chunk: [outcome(row) for row in chunk], chunks))
    for index, part in enumerate(parts):
        assert part == serial[index::4]


def test_import_keeps_gil_state() -> None:
    """Given the GIL is off before the import, when the module loads, then it stays off."""
    check = getattr(sys, "_is_gil_enabled", None)
    before = check() if check else None
    importlib.import_module("pyrmathfluidparticles._native_pyo3")
    if before is False and check is not None:
        assert check() is False
