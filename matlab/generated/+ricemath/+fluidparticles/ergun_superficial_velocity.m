function [out, err] = ergun_superficial_velocity(diameter, voidage, gradient, rho_fluid, mu)
%ERGUN_SUPERFICIAL_VELOCITY Computes ergun superficial velocity (m/s).
%   out = ricemath.fluidparticles.ergun_superficial_velocity(diameter, voidage, gradient,
%       rho_fluid, mu)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     diameter: m
%     voidage: 1
%     gradient: Pa/m
%     rho_fluid: kg/m^3
%     mu: Pa s
%   Outputs:
%     out: m/s; single when an input is single.
%     err: empty on success; C status and detail on failure (out is empty).
%   Errors: one output throws ricemath:fluidparticles:<kind>; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_fluidparticles_call('ergun_superficial_velocity', diameter, voidage, ...
    gradient, rho_fluid, mu);
if nargout < 2 && ~isempty(err)
    error(['ricemath:fluidparticles:' err.kind_name], '%s', err.message);
end
end
