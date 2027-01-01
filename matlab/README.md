# matlab binding

See the [user page](../docs/matlab.md) for installation, calls and errors.

`basset_history_force(relative_velocity, dt, diameter, rho_fluid, mu)` takes a
velocity history vector. `particle_trajectory_step(drag, state, diameter,
rho_particle, rho_fluid, mu, g, fluid_velocity, dt)` takes a four-entry state
and returns `[x, y, vx, vy]`. Both use the C library and support `single` inputs.
The drag callback uses the same deferred exception handling as terminal velocity.
Motion calls do not broadcast: material inputs are scalars, and fluid velocity has two entries.
