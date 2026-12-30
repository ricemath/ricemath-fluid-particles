"""Print the state of the GIL before and after the import of the package, in a fresh process."""

import importlib
import sys


def gil_state() -> bool:
    """Return True when the GIL is on (always True for a Python that has no switch)."""
    check = getattr(sys, "_is_gil_enabled", None)
    return True if check is None else bool(check())


def compare(pair: tuple[bool, bool], *, free_threaded: bool) -> bool:
    """Return True when the two values are right for this Python."""
    before, after = pair
    if free_threaded:
        return not (before or after)
    return before is after


def main() -> None:
    """Read the state, import the package, read the state again, print both."""
    before = gil_state()
    importlib.import_module("pyrmathfluidparticles")

    print(before, gil_state())


if __name__ == "__main__":
    main()
