function [out, err] = stokes_relaxation_time(diameter, rho_particle, mu)
%STOKES_RELAXATION_TIME Computes stokes relaxation time (s).
%   out = ricemath.fluidparticles.stokes_relaxation_time(diameter, rho_particle, mu)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     diameter: m
%     rho_particle: kg/m^3
%     mu: Pa s
%   Outputs:
%     out: s; single when an input is single.
%     err: empty on success; C status and detail on failure (out is empty).
%   Errors: one output throws ricemath:fluidparticles:<kind>; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_fluidparticles_call('stokes_relaxation_time', diameter, rho_particle, mu);
if nargout < 2 && ~isempty(err)
    error(['ricemath:fluidparticles:' err.kind_name], '%s', err.message);
end
end
