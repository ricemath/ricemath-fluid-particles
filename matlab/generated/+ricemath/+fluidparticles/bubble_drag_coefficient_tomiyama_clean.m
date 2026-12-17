function varargout = bubble_drag_coefficient_tomiyama_clean(re, eotvos)
%BUBBLE_DRAG_COEFFICIENT_TOMIYAMA_CLEAN Computes the Tomiyama bubble drag coefficient, clean liquid.
%   out = ricemath.fluidparticles.bubble_drag_coefficient_tomiyama_clean(re, eotvos)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     re: 1
%     eotvos: 1
%   Outputs:
%     out: see the C header; single when an input is single.
%   Errors: ricemath:fluidparticles:<kind> with the detail text; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(1, nargout)}] = ricemath_fluidparticles_call('bubble_drag_coefficient_tomiyama_clean', ...
    re, eotvos);
end
