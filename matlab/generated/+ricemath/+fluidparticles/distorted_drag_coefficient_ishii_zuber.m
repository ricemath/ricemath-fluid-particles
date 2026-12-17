function varargout = distorted_drag_coefficient_ishii_zuber(eotvos)
%DISTORTED_DRAG_COEFFICIENT_ISHII_ZUBER Computes the Ishii-Zuber distorted-bubble drag coefficient.
%   out = ricemath.fluidparticles.distorted_drag_coefficient_ishii_zuber(eotvos)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     eotvos: 1
%   Outputs:
%     out: see the C header; single when an input is single.
%   Errors: ricemath:fluidparticles:<kind> with the detail text; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(1, nargout)}] = ricemath_fluidparticles_call('distorted_drag_coefficient_ishii_zuber', ...
    eotvos);
end
