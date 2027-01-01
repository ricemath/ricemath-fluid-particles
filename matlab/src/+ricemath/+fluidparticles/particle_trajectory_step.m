function [out, err] = particle_trajectory_step(drag, state, diameter, rho_particle, rho_fluid, mu, g, fluid_velocity, dt)
    % PARTICLE_TRAJECTORY_STEP One RK4 step; state is [x, y, vx, vy] and fluid_velocity has two entries.
    %   Inputs use SI units; single inputs select single precision.
    %   Outputs: out is the force or four-entry state; err is empty on success.
    %   With one output, a rejected call throws ricemath:fluidparticles:<kind>.
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        out = ricemath_fluidparticles_call('particle_trajectory_step', ...
                                          drag, state, diameter, rho_particle, rho_fluid, mu, g, fluid_velocity, dt);
    else
        [out, err] = ricemath_fluidparticles_call('particle_trajectory_step', ...
                                                 drag, state, diameter, rho_particle, rho_fluid, mu, g, fluid_velocity, dt);
    end
end
