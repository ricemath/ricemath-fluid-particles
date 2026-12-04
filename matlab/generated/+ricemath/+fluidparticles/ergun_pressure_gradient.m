function [out, err] = ergun_pressure_gradient(diameter, voidage, velocity, rho_fluid, mu)
%ERGUN_PRESSURE_GRADIENT Computes ergun pressure gradient (Pa/m).
%   out = ricemath.fluidparticles.ergun_pressure_gradient(diameter, voidage, velocity,
%       rho_fluid, mu)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     diameter: m
%     voidage: 1
%     velocity: m/s
%     rho_fluid: kg/m^3
%     mu: Pa s
%   Outputs:
%     out: Pa/m; single when an input is single.
%     err: empty on success; C status and detail on failure (out is empty).
%   Errors: one output throws ricemath:fluidparticles:<kind>; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_fluidparticles_call('ergun_pressure_gradient', diameter, voidage, ...
    velocity, rho_fluid, mu);
if nargout < 2 && ~isempty(err)
    error(['ricemath:fluidparticles:' err.kind_name], '%s', err.message);
end
end
