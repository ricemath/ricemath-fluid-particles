function test_errors()
    % TEST_ERRORS Error forms of the public MATLAB binding.
    %   Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given invalid input, when two outputs are requested, then details replace a throw.
%! [result, err] = ricemath.fluidparticles.stokes_drag_coefficient(0);
%! assert(isempty(result));
%! assert(err.status, 257);
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 're');
%! assert(err.reason, 'must be greater than 0');
%! assert(err.message, 'invalid input re: must be greater than 0');

%!test
%! % Given invalid input, when one output is requested, then the Rust text is thrown.
%! caught = false;
%! try
%!     ricemath.fluidparticles.stokes_drag_coefficient(0);
%! catch err
%!     caught = true;
%!     assert(err.identifier, 'ricemath:fluidparticles:invalid_input');
%!     assert(err.message, 'invalid input re: must be greater than 0');
%! end
%! assert(caught);
