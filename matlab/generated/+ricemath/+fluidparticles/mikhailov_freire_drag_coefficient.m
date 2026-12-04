function varargout = mikhailov_freire_drag_coefficient(re)
%MIKHAILOV_FREIRE_DRAG_COEFFICIENT Computes the Mikhailov freire dimensionless result (1).
%   out = ricemath.fluidparticles.mikhailov_freire_drag_coefficient(re)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     re: 1
%   Outputs:
%     out: 1; single when an input is single.
%   Errors: ricemath:fluidparticles:<kind> with the detail text; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(1, nargout)}] = ricemath_fluidparticles_call('mikhailov_freire_drag_coefficient', ...
    re);
end
