function varargout = settling_velocity(law, sphericity, diameter, rho_particle, rho_fluid, mu, g)
%SETTLING_VELOCITY Computes settling velocity with the selected drag law (m/s).
%   out = ricemath.fluidparticles.settling_velocity(law, sphericity, diameter, rho_particle,
%       rho_fluid, mu, g)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     law: code, 0 to 11
%     sphericity: 1
%     diameter: m
%     rho_particle: kg/m^3
%     rho_fluid: kg/m^3
%     mu: Pa s
%     g: m/s^2
%   Outputs:
%     out: m/s; single when an input is single.
%     err: [] on success; C status and detail on failure (out is []).
%   Errors: ricemath:fluidparticles:<kind> with the detail text; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(1, nargout)}] = ricemath_fluidparticles_call('settling_velocity', law, ...
    sphericity, diameter, rho_particle, rho_fluid, mu, g);
end
