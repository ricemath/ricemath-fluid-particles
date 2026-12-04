function varargout = expanded_bed_voidage(velocity, v_terminal, n)
%EXPANDED_BED_VOIDAGE Computes expanded bed voidage (1).
%   out = ricemath.fluidparticles.expanded_bed_voidage(velocity, v_terminal, n)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     velocity: m/s
%     v_terminal: m/s
%     n: 1
%   Outputs:
%     out: 1; single when an input is single.
%     err: [] on success; C status and detail on failure (out is []).
%   Errors: ricemath:fluidparticles:<kind> with the detail text; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(1, nargout)}] = ricemath_fluidparticles_call('expanded_bed_voidage', velocity, ...
    v_terminal, n);
end
