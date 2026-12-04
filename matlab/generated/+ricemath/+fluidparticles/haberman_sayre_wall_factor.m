function [out, err] = haberman_sayre_wall_factor(wall_ratio)
%HABERMAN_SAYRE_WALL_FACTOR Computes the Haberman-Sayre wall factor (1).
%   out = ricemath.fluidparticles.haberman_sayre_wall_factor(wall_ratio)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     wall_ratio: 1
%   Outputs:
%     out: 1; single when an input is single.
%     err: empty on success; C status and detail on failure (out is empty).
%   Errors: one output throws ricemath:fluidparticles:<kind>; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_fluidparticles_call('haberman_sayre_wall_factor', wall_ratio);
if nargout < 2 && ~isempty(err)
    error(['ricemath:fluidparticles:' err.kind_name], '%s', err.message);
end
end
