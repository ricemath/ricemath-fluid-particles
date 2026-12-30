"""Given a fresh process, when the package is imported, then the GIL state is as the build says."""

import os
import subprocess
import sys
import sysconfig
from pathlib import Path

import gil_probe

PROBE = Path(__file__).with_name("gil_probe.py")


def test_probe_in_fresh_process() -> None:
    """The two values from a fresh process are right for this Python."""
    env = {**os.environ, "PYTHONPATH": os.pathsep.join(sys.path)}
    done = subprocess.run(  # noqa: S603
        [sys.executable, str(PROBE)], capture_output=True, text=True, check=True, env=env
    )
    pair = tuple(word == "True" for word in done.stdout.split())
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    assert gil_probe.compare(pair, free_threaded=free)


def test_compare_rejects_wrong_pairs() -> None:
    """The compare function refuses a wrong pair."""
    assert not gil_probe.compare((False, True), free_threaded=False)
    assert not gil_probe.compare((False, True), free_threaded=True)
    assert not gil_probe.compare((True, True), free_threaded=True)
    assert gil_probe.compare((False, False), free_threaded=True)
    assert gil_probe.compare((True, True), free_threaded=False)
