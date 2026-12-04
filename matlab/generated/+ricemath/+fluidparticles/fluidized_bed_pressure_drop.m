function varargout = fluidized_bed_pressure_drop(height, voidage, rho_particle, rho_fluid, g)
%FLUIDIZED_BED_PRESSURE_DROP Computes the pressure drop across a fluidized bed.
%   out = ricemath.fluidparticles.fluidized_bed_pressure_drop(height, voidage, rho_particle,
%       rho_fluid, g)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     height: 1
%     voidage: 1
%     rho_particle: kg/m^3
%     rho_fluid: kg/m^3
%     g: m/s^2
%   Outputs:
%     out: see the C header; single when an input is single.
%   Errors: ricemath:fluidparticles:<kind> with the detail text; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(1, nargout)}] = ricemath_fluidparticles_call('fluidized_bed_pressure_drop', ...
    height, voidage, rho_particle, rho_fluid, g);
end
