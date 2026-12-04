function varargout = packed_bed_reynolds_number(velocity, diameter, rho_fluid, mu, voidage)
%PACKED_BED_REYNOLDS_NUMBER Computes the dimensionless packed bed Reynolds number.
%   out = ricemath.fluidparticles.packed_bed_reynolds_number(velocity, diameter, rho_fluid, mu,
%       voidage)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     velocity: m/s
%     diameter: m
%     rho_fluid: kg/m^3
%     mu: Pa s
%     voidage: 1
%   Outputs:
%     out: see the C header; single when an input is single.
%     err: [] on success; C status and detail on failure (out is []).
%   Errors: ricemath:fluidparticles:<kind> with the detail text; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(1, nargout)}] = ricemath_fluidparticles_call('packed_bed_reynolds_number', ...
    velocity, diameter, rho_fluid, mu, voidage);
end
