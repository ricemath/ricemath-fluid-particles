function varargout = richardson_zaki_exponent(re, wall_ratio)
%RICHARDSON_ZAKI_EXPONENT Computes richardson zaki exponent (1).
%   out = ricemath.fluidparticles.richardson_zaki_exponent(re, wall_ratio)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     re: 1
%     wall_ratio: 1
%   Outputs:
%     out: 1; single when an input is single.
%     err: [] on success; C status and detail on failure (out is []).
%   Errors: ricemath:fluidparticles:<kind> with the detail text; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(1, nargout)}] = ricemath_fluidparticles_call('richardson_zaki_exponent', re, ...
    wall_ratio);
end
