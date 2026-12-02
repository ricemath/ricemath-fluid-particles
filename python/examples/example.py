"""Sand-grain settling in water, matching the C library example."""

import math
import sys

import ricemath_fluid_particles as fp


def schiller_naumann(re: float) -> float:
    """Return the built-in Cd, or NaN if the native correlation fails."""
    try:
        return fp.schiller_naumann_drag_coefficient(re)
    except fp.FluidParticlesError:
        return math.nan


def main() -> None:
    """Write the same values, formats, and error fields as the C example."""
    diameter, rho_particle, rho_fluid, mu, g = 1e-4, 2650.0, 1000.0, 1e-3, 9.81
    physical = (diameter, rho_particle, rho_fluid, mu, g)
    sys.stdout.write(f"Stokes Cd: {fp.stokes_drag_coefficient(0.5):.15g}\n")
    sys.stdout.write(f"Archimedes number: {fp.archimedes_number(*physical):.15g}\n")
    velocity = fp.settling_velocity(fp.DragLaw.SCHILLER_NAUMANN, 1.0, *physical)
    sys.stdout.write(f"Settling velocity: {velocity:.15g} m/s\n")
    sys.stdout.write(
        f"Stokes terminal velocity: {fp.stokes_terminal_velocity(*physical):.15g} m/s\n"
    )
    velocity = fp.terminal_velocity(schiller_naumann, *physical, re_max=1000.0)
    sys.stdout.write(f"Callback terminal velocity: {velocity:.15g} m/s\n")
    gradient = fp.ergun_pressure_gradient(1e-3, 0.4, 0.01, 1000.0, 1e-3)
    sys.stdout.write(f"Ergun pressure gradient: {gradient:.15g} Pa/m\n")
    velocity_f32 = fp.settling_velocity_f32(fp.DragLaw.SCHILLER_NAUMANN, 1.0, *physical)
    sys.stdout.write(f"Settling velocity f32: {velocity_f32:.6g} m/s\n")
    try:
        fp.stokes_drag_coefficient(2.0)
    except fp.OutOfRangeError as error:
        sys.stdout.write(
            f"Stokes at Re=2: status={error.status} kind={error.kind} "
            f"name={error.status_name} position={error.position} "
            f"field={error.name} reason={error.reason}\n",
        )


if __name__ == "__main__":
    main()
