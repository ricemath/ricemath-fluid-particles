function varargout = terminal_reynolds_number(drag, ar, re_max)
%TERMINAL_REYNOLDS_NUMBER Computes terminal Reynolds number with a C drag callback (1).
%   out = ricemath.fluidparticles.terminal_reynolds_number(drag, ar, re_max)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     drag: function handle returning a real scalar Cd
%     ar: 1
%     re_max: 1
%   Outputs:
%     out: 1; single when an input is single.
%     err: [] on success; C status and detail on failure (out is []).
%   Errors: ricemath:fluidparticles:<kind> with the detail text; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(1, nargout)}] = ricemath_fluidparticles_call('terminal_reynolds_number', drag, ...
    ar, re_max);
end
