function varargout = ferguson_church_dimensionless_velocity(d_star, c1, c2)
%FERGUSON_CHURCH_DIMENSIONLESS_VELOCITY Computes the Ferguson-Church dimensionless velocity (1).
%   out = ricemath.fluidparticles.ferguson_church_dimensionless_velocity(d_star, c1, c2)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     d_star: 1
%     c1: 1
%     c2: 1
%   Outputs:
%     out: 1; single when an input is single.
%     err: [] on success; C status and detail on failure (out is []).
%   Errors: ricemath:fluidparticles:<kind> with the detail text; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(1, nargout)}] = ricemath_fluidparticles_call('ferguson_church_dimensionless_velocity', ...
    d_star, c1, c2);
end
