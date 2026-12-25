"""Four threads give the serial result bits, and the module keeps the GIL state."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

from test_replay import UNBOUND, read_fixture_rows
from test_threads import outcome


def test_four_threads_equal_one_thread_bits() -> None:
    """Given the replay rows, when four threads run them, then each result equals the serial one."""
    rows, _end = read_fixture_rows()
    rows = [row for row in rows if row[2] not in UNBOUND]
    assert rows
    serial = [outcome(row) for row in rows]
    chunks = [rows[index::4] for index in range(4)]
    with ThreadPoolExecutor(max_workers=4) as pool:
        parts = list(pool.map(lambda chunk: [outcome(row) for row in chunk], chunks))
    for index, part in enumerate(parts):
        assert part == serial[index::4]


def test_import_keeps_gil_state() -> None:
    """Given sys._is_gil_enabled is False before the import, when the package loads, then it stays False."""
    code = (
        "import sys\n"
        "check = getattr(sys, '_is_gil_enabled', None)\n"
        "before = check() if check else None\n"
        "import pyrmathfluidparticles\n"
        "print(repr(before), repr(check() if check else None))\n"
    )
    out = subprocess.run(
        [sys.executable, "-c", code], capture_output=True, text=True, check=True, timeout=60
    ).stdout.split()
    before, after = out
    if before == "False":
        assert after == "False"
