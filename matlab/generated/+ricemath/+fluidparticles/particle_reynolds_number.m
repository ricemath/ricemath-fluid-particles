function [out, err] = particle_reynolds_number(velocity, diameter, rho_fluid, mu)
%PARTICLE_REYNOLDS_NUMBER Computes the dimensionless particle Reynolds number.
%   out = ricemath.fluidparticles.particle_reynolds_number(velocity, diameter, rho_fluid, mu)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     velocity: m/s
%     diameter: m
%     rho_fluid: kg/m^3
%     mu: Pa s
%   Outputs:
%     out: see the C header; single when an input is single.
%     err: empty on success; C status and detail on failure (out is empty).
%   Errors: one output throws ricemath:fluidparticles:<kind>; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_fluidparticles_call('particle_reynolds_number', velocity, diameter, ...
    rho_fluid, mu);
if nargout < 2 && ~isempty(err)
    error(['ricemath:fluidparticles:' err.kind_name], '%s', err.message);
end
end
