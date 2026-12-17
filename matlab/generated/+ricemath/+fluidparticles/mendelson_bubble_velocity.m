function varargout = mendelson_bubble_velocity(diameter, rho_fluid, surface_tension, g)
%MENDELSON_BUBBLE_VELOCITY Computes the Mendelson bubble rise velocity.
%   out = ricemath.fluidparticles.mendelson_bubble_velocity(diameter, rho_fluid,
%       surface_tension, g)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     diameter: m
%     rho_fluid: kg/m^3
%     surface_tension: 1
%     g: m/s^2
%   Outputs:
%     out: see the C header; single when an input is single.
%   Errors: ricemath:fluidparticles:<kind> with the detail text; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(1, nargout)}] = ricemath_fluidparticles_call('mendelson_bubble_velocity', ...
    diameter, rho_fluid, surface_tension, g);
end
