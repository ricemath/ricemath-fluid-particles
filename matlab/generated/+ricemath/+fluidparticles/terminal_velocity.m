function [out, err] = terminal_velocity(drag, diameter, rho_particle, rho_fluid, mu, g, re_max)
%TERMINAL_VELOCITY Computes terminal velocity with a C drag callback (m/s).
%   out = ricemath.fluidparticles.terminal_velocity(drag, diameter, rho_particle, rho_fluid,
%       mu, g, re_max)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     drag: function handle returning a real scalar Cd
%     diameter: m
%     rho_particle: kg/m^3
%     rho_fluid: kg/m^3
%     mu: Pa s
%     g: m/s^2
%     re_max: 1
%   Outputs:
%     out: m/s; single when an input is single.
%     err: empty on success; C status and detail on failure (out is empty).
%   Errors: one output throws ricemath:fluidparticles:<kind>; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_fluidparticles_call('terminal_velocity', drag, diameter, rho_particle, ...
    rho_fluid, mu, g, re_max);
if nargout < 2 && ~isempty(err)
    error(['ricemath:fluidparticles:' err.kind_name], '%s', err.message);
end
end
