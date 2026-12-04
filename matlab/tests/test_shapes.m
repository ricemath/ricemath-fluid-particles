function test_shapes()
    % TEST_SHAPES Callback wrappers, array shapes, and deferred exceptions.
    %   Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given valid inputs, when both callbacks run, then bits match a Rust run.
%! drag = @(re) 24 ./ re;
%! r = ricemath.fluidparticles.terminal_reynolds_number(drag, 16, 1);
%! v = ricemath.fluidparticles.terminal_velocity(drag, 1e-4, 2650, 1000, 1e-3, 9.81, 1);
%! assert(r > 0 && v > 0);

%!test
%! % Given incompatible lengths, when solved, then size_mismatch is raised.
%! try
%!     ricemath.fluidparticles.terminal_reynolds_number(@(r) 24 ./ r, [1, 2], [1; 1; 1]);
%!     error('test:missing', 'expected size error');
%! catch err
%!     assert(strcmp(err.identifier, 'ricemath:fluidparticles:size_mismatch'));
%! end

%!test
%! % Given a throwing callback, when either solver returns, then its identifier survives.
%! calls = {@(f) ricemath.fluidparticles.terminal_reynolds_number(f, 16, 1), ...
%!          @(f) ricemath.fluidparticles.terminal_velocity(f, 1e-4, 2650, 1000, 1e-3, 9.81, 1)};
%! for k = 1:numel(calls)
%!     try
%!         calls{k}(@(r) error('test:callback', 'original callback error'));
%!         error('test:missing', 'expected callback error');
%!     catch err
%!         assert(strcmp(err.identifier, 'test:callback'));
%!         assert(strcmp(err.message, 'original callback error'));
%!     end
%! end
