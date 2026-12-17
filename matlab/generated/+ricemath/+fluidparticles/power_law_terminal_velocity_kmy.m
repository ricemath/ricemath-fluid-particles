function varargout = power_law_terminal_velocity_kmy(diameter, rho_particle, rho_fluid, consistency, flow_index, g)
%POWER_LAW_TERMINAL_VELOCITY_KMY Computes the power-law terminal velocity (KMY form).
%   out = ricemath.fluidparticles.power_law_terminal_velocity_kmy(diameter, rho_particle,
%       rho_fluid, consistency, flow_index, g)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     diameter: m
%     rho_particle: kg/m^3
%     rho_fluid: kg/m^3
%     consistency: 1
%     flow_index: 1
%     g: m/s^2
%   Outputs:
%     out: KMY form; single when an input is single.
%   Errors: ricemath:fluidparticles:<kind> with the detail text; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(1, nargout)}] = ricemath_fluidparticles_call('power_law_terminal_velocity_kmy', ...
    diameter, rho_particle, rho_fluid, consistency, flow_index, g);
end
