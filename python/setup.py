"""Build a platform wheel that carries the C library of capi/ inside pyrmfluidparticles/_lib/."""

import os
import shutil
import subprocess
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.build_py import build_py

try:
    from setuptools.command.bdist_wheel import bdist_wheel
except ImportError:  # setuptools older than 70.1 keeps the command in the wheel package
    from wheel.bdist_wheel import bdist_wheel

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
PACKAGE = "pyrmfluidparticles"
CRATE = "ricemath-fluid-particles-capi"


def library_name() -> str:
    """Return the shared library file name that cargo writes for this platform."""
    if sys.platform == "darwin":
        return "libricemath_fluid_particles_capi.dylib"
    if sys.platform == "win32":
        return "ricemath_fluid_particles_capi.dll"
    return "libricemath_fluid_particles_capi.so"


class BuildPyWithLibrary(build_py):
    """Run cargo for the C library and copy it into the build copy of the package."""

    def run(self) -> None:
        """Build the Python files, then add the release C library to _lib/."""
        super().run()
        command = ["cargo", "build", "--release", "--locked", "-p", CRATE]
        subprocess.run(command, cwd=ROOT, check=True)
        triple = os.environ.get("CARGO_BUILD_TARGET")
        release = ROOT / "target" / triple / "release" if triple else ROOT / "target" / "release"
        source = release / library_name()
        if not source.is_file():
            raise FileNotFoundError(f"cargo did not write {source}")
        destination = Path(self.build_lib) / PACKAGE / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination / library_name())


class BinaryDistribution(Distribution):
    """A distribution with native content, so the wheel is never tagged -any."""

    def has_ext_modules(self) -> bool:
        """Report native content to get a platform wheel tag."""
        return True


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: ctypes needs no CPython ABI."""

    def finalize_options(self) -> None:
        """Mark the wheel as platform specific."""
        super().finalize_options()
        self.root_is_pure = False

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag and drop the interpreter and ABI tags."""
        _python, _abi, platform = super().get_tag()
        return "py3", "none", platform


setup(
    distclass=BinaryDistribution,
    cmdclass={"build_py": BuildPyWithLibrary, "bdist_wheel": PlatformWheel},
    # Build files go to target/, outside the source folder.
    options={"build": {"build_base": str(ROOT / "target" / "python-build")}},
)
