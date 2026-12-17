function varargout = davies_taylor_bubble_velocity(curvature_radius, g)
%DAVIES_TAYLOR_BUBBLE_VELOCITY Computes the Davies-Taylor bubble rise velocity.
%   out = ricemath.fluidparticles.davies_taylor_bubble_velocity(curvature_radius, g)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     curvature_radius: 1
%     g: m/s^2
%   Outputs:
%     out: see the C header; single when an input is single.
%   Errors: ricemath:fluidparticles:<kind> with the detail text; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(1, nargout)}] = ricemath_fluidparticles_call('davies_taylor_bubble_velocity', ...
    curvature_radius, g);
end
