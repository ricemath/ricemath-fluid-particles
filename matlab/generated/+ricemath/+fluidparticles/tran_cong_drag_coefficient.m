function [out, err] = tran_cong_drag_coefficient(re, diameter_ratio, circularity)
%TRAN_CONG_DRAG_COEFFICIENT Computes the Tran-Cong drag coefficient (1).
%   out = ricemath.fluidparticles.tran_cong_drag_coefficient(re, diameter_ratio, circularity)
%
%   Inputs: real arrays; a scalar is broadcast, the shape of the arrays is kept.
%     re: 1
%     diameter_ratio: 1
%     circularity: 1
%   Outputs:
%     out: 1; single when an input is single.
%     err: empty on success; C status and detail on failure (out is empty).
%   Errors: one output throws ricemath:fluidparticles:<kind>; kinds:
%     invalid_input, out_of_range, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_fluidparticles_call('tran_cong_drag_coefficient', re, diameter_ratio, ...
    circularity);
if nargout < 2 && ~isempty(err)
    error(['ricemath:fluidparticles:' err.kind_name], '%s', err.message);
end
end
