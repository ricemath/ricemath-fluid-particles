function [out, err] = particle_trajectory_step(varargin)
    % PARTICLE_TRAJECTORY_STEP Advance [x, y, vx, vy] by one RK4 step.
    %   Inputs use SI units; single inputs select single precision.
    %   See README.md for the argument order and the input sizes.
    %   Outputs: out is the force or four-entry state; err is empty on success.
    %   With one output, a rejected call throws ricemath:fluidparticles:<kind>.
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        out = ricemath_fluidparticles_call('particle_trajectory_step', varargin{:});
    else
        [out, err] = ricemath_fluidparticles_call('particle_trajectory_step', varargin{:});
    end
end
