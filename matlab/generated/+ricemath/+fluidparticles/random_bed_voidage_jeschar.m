function varargout = random_bed_voidage_jeschar(diameter_ratio)
%RANDOM_BED_VOIDAGE_JESCHAR Computes the Jeschar random-bed voidage.
%   out = ricemath.fluidparticles.random_bed_voidage_jeschar(diameter_ratio)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     diameter_ratio: 1
%   Outputs:
%     out: see the C header; single when an input is single.
%   Errors: ricemath:fluidparticles:<kind> with the detail text; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(1, nargout)}] = ricemath_fluidparticles_call('random_bed_voidage_jeschar', ...
    diameter_ratio);
end
