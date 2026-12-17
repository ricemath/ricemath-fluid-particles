function varargout = power_law_drag_coefficient_amu(re, flow_index)
%POWER_LAW_DRAG_COEFFICIENT_AMU Computes the power-law drag coefficient (AMU form).
%   out = ricemath.fluidparticles.power_law_drag_coefficient_amu(re, flow_index)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     re: 1
%     flow_index: 1
%   Outputs:
%     out: AMU form; single when an input is single.
%   Errors: ricemath:fluidparticles:<kind> with the detail text; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(1, nargout)}] = ricemath_fluidparticles_call('power_law_drag_coefficient_amu', ...
    re, flow_index);
end
