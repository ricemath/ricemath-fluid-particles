function [out, err] = hadamard_rybczynski_drag_coefficient(re, viscosity_ratio)
%HADAMARD_RYBCZYNSKI_DRAG_COEFFICIENT Computes the Hadamard-Rybczynski drag coefficient (1).
%   out = ricemath.fluidparticles.hadamard_rybczynski_drag_coefficient(re, viscosity_ratio)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     re: 1
%     viscosity_ratio: 1
%   Outputs:
%     out: 1; single when an input is single.
%     err: empty on success; C status and detail on failure (out is empty).
%   Errors: one output throws ricemath:fluidparticles:<kind>; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_fluidparticles_call('hadamard_rybczynski_drag_coefficient', re, ...
    viscosity_ratio);
if nargout < 2 && ~isempty(err)
    error(['ricemath:fluidparticles:' err.kind_name], '%s', err.message);
end
end
