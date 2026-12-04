function varargout = bed_height_at_voidage(height0, voidage0, voidage)
%BED_HEIGHT_AT_VOIDAGE Computes the bed height after expansion.
%   out = ricemath.fluidparticles.bed_height_at_voidage(height0, voidage0, voidage)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     height0: 1
%     voidage0: 1
%     voidage: 1
%   Outputs:
%     out: see the C header; single when an input is single.
%   Errors: ricemath:fluidparticles:<kind> with the detail text; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(1, nargout)}] = ricemath_fluidparticles_call('bed_height_at_voidage', height0, ...
    voidage0, voidage);
end
