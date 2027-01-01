function [out, err] = basset_history_force(varargin)
    % BASSET_HISTORY_FORCE One history vector gives one force.
    %   Inputs use SI units; single inputs select single precision.
    %   See README.md for the argument order and the input sizes.
    %   Outputs: out is the force or four-entry state; err is empty on success.
    %   With one output, a rejected call throws ricemath:fluidparticles:<kind>.
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        out = ricemath_fluidparticles_call('basset_history_force', varargin{:});
    else
        [out, err] = ricemath_fluidparticles_call('basset_history_force', varargin{:});
    end
end
