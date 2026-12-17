function varargout = power_law_particle_reynolds_number(velocity, diameter, rho_fluid, consistency, flow_index)
%POWER_LAW_PARTICLE_REYNOLDS_NUMBER Computes the power-law particle Reynolds number.
%   out = ricemath.fluidparticles.power_law_particle_reynolds_number(velocity, diameter,
%       rho_fluid, consistency, flow_index)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     velocity: m/s
%     diameter: m
%     rho_fluid: kg/m^3
%     consistency: 1
%     flow_index: 1
%   Outputs:
%     out: see the C header; single when an input is single.
%   Errors: ricemath:fluidparticles:<kind> with the detail text; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(1, nargout)}] = ricemath_fluidparticles_call('power_law_particle_reynolds_number', ...
    velocity, diameter, rho_fluid, consistency, flow_index);
end
