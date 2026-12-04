function varargout = stokes_transient_velocity(time, tau, v0, v_terminal)
%STOKES_TRANSIENT_VELOCITY Computes stokes transient velocity (m/s).
%   out = ricemath.fluidparticles.stokes_transient_velocity(time, tau, v0, v_terminal)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     time: s
%     tau: s
%     v0: m/s
%     v_terminal: m/s
%   Outputs:
%     out: m/s; single when an input is single.
%     err: [] on success; C status and detail on failure (out is []).
%   Errors: ricemath:fluidparticles:<kind> with the detail text; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(1, nargout)}] = ricemath_fluidparticles_call('stokes_transient_velocity', ...
    time, tau, v0, v_terminal);
end
