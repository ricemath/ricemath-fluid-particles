function varargout = grace_terminal_velocity(diameter, rho_particle, rho_fluid, mu, surface_tension, g)
%GRACE_TERMINAL_VELOCITY Computes the Grace terminal velocity of a bubble or drop.
%   out = ricemath.fluidparticles.grace_terminal_velocity(diameter, rho_particle, rho_fluid,
%       mu, surface_tension, g)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     diameter: m
%     rho_particle: kg/m^3
%     rho_fluid: kg/m^3
%     mu: Pa s
%     surface_tension: 1
%     g: m/s^2
%   Outputs:
%     out: see the C header; single when an input is single.
%   Errors: ricemath:fluidparticles:<kind> with the detail text; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(1, nargout)}] = ricemath_fluidparticles_call('grace_terminal_velocity', ...
    diameter, rho_particle, rho_fluid, mu, surface_tension, g);
end
