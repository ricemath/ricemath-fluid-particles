function varargout = wen_yu_voidage_inertial(sphericity)
%WEN_YU_VOIDAGE_INERTIAL Computes the Wen yu voidage inertial dimensionless result (1).
%   out = ricemath.fluidparticles.wen_yu_voidage_inertial(sphericity)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     sphericity: 1
%   Outputs:
%     out: 1; single when an input is single.
%   Errors: ricemath:fluidparticles:<kind> with the detail text; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(1, nargout)}] = ricemath_fluidparticles_call('wen_yu_voidage_inertial', ...
    sphericity);
end
