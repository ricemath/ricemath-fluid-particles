function varargout = hadamard_rybczynski_drag_coefficient(re, viscosity_ratio)
%HADAMARD_RYBCZYNSKI_DRAG_COEFFICIENT Computes the Hadamard-Rybczynski drag coefficient (1).
%   out = ricemath.fluidparticles.hadamard_rybczynski_drag_coefficient(re, viscosity_ratio)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     re: 1
%     viscosity_ratio: 1
%   Outputs:
%     out: 1; single when an input is single.
%     err: [] on success; C status and detail on failure (out is []).
%   Errors: ricemath:fluidparticles:<kind> with the detail text; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(1, nargout)}] = ricemath_fluidparticles_call('hadamard_rybczynski_drag_coefficient', ...
    re, viscosity_ratio);
end
