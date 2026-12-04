function varargout = ergun_minimum_fluidization_reynolds(ar, voidage, sphericity)
%ERGUN_MINIMUM_FLUIDIZATION_REYNOLDS Computes ergun minimum fluidization reynolds (1).
%   out = ricemath.fluidparticles.ergun_minimum_fluidization_reynolds(ar, voidage, sphericity)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     ar: 1
%     voidage: 1
%     sphericity: 1
%   Outputs:
%     out: 1; single when an input is single.
%     err: [] on success; C status and detail on failure (out is []).
%   Errors: ricemath:fluidparticles:<kind> with the detail text; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(1, nargout)}] = ricemath_fluidparticles_call('ergun_minimum_fluidization_reynolds', ...
    ar, voidage, sphericity);
end
