function varargout = hadamard_rybczynski_terminal_velocity(diameter, rho_particle, rho_fluid, mu, mu_particle, g)
%HADAMARD_RYBCZYNSKI_TERMINAL_VELOCITY Computes the Hadamard-Rybczynski terminal velocity (m/s).
%   out = ricemath.fluidparticles.hadamard_rybczynski_terminal_velocity(diameter, rho_particle,
%       rho_fluid, mu, mu_particle, g)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     diameter: m
%     rho_particle: kg/m^3
%     rho_fluid: kg/m^3
%     mu: Pa s
%     mu_particle: 1
%     g: m/s^2
%   Outputs:
%     out: m/s; single when an input is single.
%     err: [] on success; C status and detail on failure (out is []).
%   Errors: ricemath:fluidparticles:<kind> with the detail text; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(1, nargout)}] = ricemath_fluidparticles_call('hadamard_rybczynski_terminal_velocity', ...
    diameter, rho_particle, rho_fluid, mu, mu_particle, g);
end
