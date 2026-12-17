function varargout = gravity_yield_number(yield_stress, diameter, rho_particle, rho_fluid, g)
%GRAVITY_YIELD_NUMBER Computes the dimensionless gravity yield number.
%   out = ricemath.fluidparticles.gravity_yield_number(yield_stress, diameter, rho_particle,
%       rho_fluid, g)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     yield_stress: 1
%     diameter: m
%     rho_particle: kg/m^3
%     rho_fluid: kg/m^3
%     g: m/s^2
%   Outputs:
%     out: see the C header; single when an input is single.
%   Errors: ricemath:fluidparticles:<kind> with the detail text; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(1, nargout)}] = ricemath_fluidparticles_call('gravity_yield_number', ...
    yield_stress, diameter, rho_particle, rho_fluid, g);
end
