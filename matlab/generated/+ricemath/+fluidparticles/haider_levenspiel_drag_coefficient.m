function varargout = haider_levenspiel_drag_coefficient(re)
%HAIDER_LEVENSPIEL_DRAG_COEFFICIENT Computes the dimensionless Haider-Levenspiel drag coefficient.
%   out = ricemath.fluidparticles.haider_levenspiel_drag_coefficient(re)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     re: 1
%   Outputs:
%     out: see the C header; single when an input is single.
%     err: [] on success; C status and detail on failure (out is []).
%   Errors: ricemath:fluidparticles:<kind> with the detail text; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(1, nargout)}] = ricemath_fluidparticles_call('haider_levenspiel_drag_coefficient', ...
    re);
end
