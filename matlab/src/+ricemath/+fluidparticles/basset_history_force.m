function [out, err] = basset_history_force(relative_velocity, dt, diameter, rho_fluid, mu)
    % BASSET_HISTORY_FORCE History force from one uniformly sampled velocity vector.
    %   Inputs use SI units; single inputs select single precision.
    %   Outputs: out is the force or four-entry state; err is empty on success.
    %   With one output, a rejected call throws ricemath:fluidparticles:<kind>.
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        out = ricemath_fluidparticles_call('basset_history_force', ...
                                          relative_velocity, dt, diameter, rho_fluid, mu);
    else
        [out, err] = ricemath_fluidparticles_call('basset_history_force', ...
                                                 relative_velocity, dt, diameter, rho_fluid, mu);
    end
end
