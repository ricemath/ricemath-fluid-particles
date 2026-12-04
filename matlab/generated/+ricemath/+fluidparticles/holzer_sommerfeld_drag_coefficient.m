function varargout = holzer_sommerfeld_drag_coefficient(re, sphericity, crosswise_sphericity)
%HOLZER_SOMMERFELD_DRAG_COEFFICIENT Computes the Holzer-Sommerfeld drag coefficient (1).
%   out = ricemath.fluidparticles.holzer_sommerfeld_drag_coefficient(re, sphericity,
%       crosswise_sphericity)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     re: 1
%     sphericity: 1
%     crosswise_sphericity: 1
%   Outputs:
%     out: 1; single when an input is single.
%     err: [] on success; C status and detail on failure (out is []).
%   Errors: ricemath:fluidparticles:<kind> with the detail text; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(1, nargout)}] = ricemath_fluidparticles_call('holzer_sommerfeld_drag_coefficient', ...
    re, sphericity, crosswise_sphericity);
end
