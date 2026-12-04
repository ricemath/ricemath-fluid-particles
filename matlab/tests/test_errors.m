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

%!test
%! % Given fixture error kinds, when either form runs, then status and Rust text agree.
%! calls = {@() ricemath.fluidparticles.stokes_drag_coefficient(2), ...
%!          @() ricemath.fluidparticles.stokes_drag_coefficient(single(1e-38))};
%! kinds = {'out_of_range', 'no_value'};
%! messages = {'out of range re: above the upper end of the stated range of the correlation', ...
%!             'no value: the result is not a finite value of the type'};
%! for k = 1:numel(calls)
%!     [result, detail] = calls{k}();
%!     assert(isempty(result));
%!     assert(detail.kind_name, kinds{k});
%!     assert(detail.message, messages{k});
%!     assert(detail.code, detail.status);
%!     assert(detail.set, 0);
%!     assert(~isfield(detail, 'expected'));
%!     try
%!         calls{k}();
%!         error('test:missing', 'expected native error');
%!     catch err
%!         assert(err.identifier, ['ricemath:fluidparticles:' kinds{k}]);
%!         assert(err.message, messages{k});
%!     end
%! end

%!test
%! % Given a failed array call, when followed by success, then no partial output or stale error.
%! [result, err] = ricemath.fluidparticles.stokes_drag_coefficient([0.5, 0]);
%! assert(isempty(result));
%! assert(err.field, 're');
%! [result, err] = ricemath.fluidparticles.stokes_drag_coefficient(single(0.5));
%! assert(isa(result, 'single'));
%! assert(isempty(err));
%! [result, err] = ricemath.fluidparticles.stokes_drag_coefficient(zeros(0, 1));
%! assert(size(result), [0, 1]);
%! assert(isempty(err));
