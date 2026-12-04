function varargout = saxena_vogel_minimum_fluidization_reynolds(ar)
%SAXENA_VOGEL_MINIMUM_FLUIDIZATION_REYNOLDS Computes the Saxena Vogel dimensionless minimum fluidization Reynolds number.
%   out = ricemath.fluidparticles.saxena_vogel_minimum_fluidization_reynolds(ar)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     ar: 1
%   Outputs:
%     out: see the C header; single when an input is single.
%   Errors: ricemath:fluidparticles:<kind> with the detail text; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(1, nargout)}] = ricemath_fluidparticles_call('saxena_vogel_minimum_fluidization_reynolds', ...
    ar);
end
