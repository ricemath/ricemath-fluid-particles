function varargout = hindered_settling_velocity(v_terminal, voidage, n)
%HINDERED_SETTLING_VELOCITY Computes hindered settling velocity (m/s).
%   out = ricemath.fluidparticles.hindered_settling_velocity(v_terminal, voidage, n)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     v_terminal: m/s
%     voidage: 1
%     n: 1
%   Outputs:
%     out: m/s; single when an input is single.
%     err: [] on success; C status and detail on failure (out is []).
%   Errors: ricemath:fluidparticles:<kind> with the detail text; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(1, nargout)}] = ricemath_fluidparticles_call('hindered_settling_velocity', ...
    v_terminal, voidage, n);
end
