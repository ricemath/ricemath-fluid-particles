function out = francis_wall_factor(wall_ratio)
%FRANCIS_WALL_FACTOR Computes the Francis wall factor (1).
%   out = ricemath.fluidparticles.francis_wall_factor(wall_ratio)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     wall_ratio: 1
%   Outputs:
%     out: 1; single when an input is single.
%   Errors: ricemath:fluidparticles:<kind> with the detail text; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
out = ricemath_fluidparticles_call('francis_wall_factor', wall_ratio);
end
