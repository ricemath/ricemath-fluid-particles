function test_shapes()
    % TEST_SHAPES Callback wrappers, array shapes, and deferred exceptions.
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function x = hex_input(h)
%! x = typecast(fliplr(uint8(sscanf(h, '%2x'))'), 'double');
%!endfunction

%!test
%! % Given valid inputs, when solved, then bits match one Rust fixture_results run.
%! lines = strsplit(fileread(getenv('RICEMATH_FLUID_PARTICLES_RESULTS')), "\n");
%! names = {'terminal_reynolds_number', 'terminal_velocity'};
%! for prec = {'f64', 'f32'}
%!     for k = 1:numel(names)
%!         found = false;
%!         for j = 1:numel(lines)
%!             f = strsplit(lines{j}, "\t");
%!             if numel(f) < 7 || ~strcmp(f{2}, prec{1}) || ~strcmp(f{3}, names{k}) ...
%!                || ~strcmp(f{6}, '0') || strcmp(f{7}, '0000000000000000')
%!                 continue
%!             end
%!             args = cellfun(@hex_input, strsplit(f{5}, ','), 'UniformOutput', false);
%!             if args{1} ~= 0
%!                 continue
%!             end
%!             args = args(3:end);
%!             if strcmp(prec{1}, 'f32')
%!                 args = cellfun(@single, args, 'UniformOutput', false);
%!             end
%!             y = feval(['ricemath.fluidparticles.' names{k}], @(r) 24 ./ r, args{:});
%!             bits = lower(sprintf('%02x', fliplr(typecast(double(y), 'uint8'))));
%!             assert(bits, f{7});
%!             assert(isa(y, 'single'), strcmp(prec{1}, 'f32'));
%!             found = true;
%!             break
%!         end
%!         assert(found);
%!     end
%! end

%!test
%! % Given incompatible lengths, when either solver runs, then size_mismatch is raised.
%! calls = {@() ricemath.fluidparticles.terminal_reynolds_number(...
%!              @(r) 24 ./ r, [1, 2], [1; 1; 1]), ...
%!          @() ricemath.fluidparticles.terminal_velocity(...
%!              @(r) 24 ./ r, [1e-4, 2e-4], [2650; 2650; 2650], 1000, 1e-3, 9.81, 1)};
%! for k = 1:numel(calls)
%!     try
%!         calls{k}();
%!         error('test:missing', 'expected size error');
%!     catch err
%!         assert(strcmp(err.identifier, 'ricemath:fluidparticles:size_mismatch'));
%!     end
%! end

%!test
%! % Given a throwing callback, when either solver returns, then its identifier survives.
%! calls = {@(f) ricemath.fluidparticles.terminal_reynolds_number(f, 16, 1), ...
%!          @(f) ricemath.fluidparticles.terminal_velocity(f, 1e-4, 2650, 1000, 1e-3, 9.81, 1), ...
%!          @(f) ricemath.fluidparticles.terminal_reynolds_number(f, single(16), 1), ...
%!          @(f) ricemath.fluidparticles.terminal_velocity(f, single(1e-4), ...
%!                                                        2650, 1000, 1e-3, 9.81, 1)};
%! for k = 1:numel(calls)
%!     try
%!         calls{k}(@(r) error('test:callback', 'original callback error'));
%!         error('test:missing', 'expected callback error');
%!     catch err
%!         assert(strcmp(err.identifier, 'test:callback'));
%!         assert(strcmp(err.message, 'original callback error'));
%!     end
%! end

%!test
%! % Given arrays or empty inputs, when solved, then shape and scalar broadcasting agree.
%! r = ricemath.fluidparticles.terminal_reynolds_number(@(x) 24 ./ x, [1; 2; 3], 1);
%! assert(size(r), [3, 1]);
%! for k = 1:3
%!     assert(r(k), ricemath.fluidparticles.terminal_reynolds_number(@(x) 24 ./ x, k, 1));
%! end
%! v = ricemath.fluidparticles.terminal_velocity(@(x) 24 ./ x, [1e-5, 2e-5], ...
%!                                             2650, 1000, 1e-3, 9.81, 1);
%! assert(size(v), [1, 2]);
%! z = ricemath.fluidparticles.terminal_reynolds_number(@(x) error('test:empty', 'called'), ...
%!                                                    zeros(0, 1), 1);
%! assert(size(z), [0, 1]);

%!test
%! % Given invalid callback results, when solved, then callback_error is preserved.
%! for bad = {[1, 2], 1i, [], 'text', sparse(1)}
%!     for cast = {@double, @single}
%!         try
%!             ricemath.fluidparticles.terminal_reynolds_number(@(r) bad{1}, cast{1}(16), 1);
%!             error('test:missing', 'expected callback error');
%!         catch err
%!             assert(strcmp(err.identifier, 'ricemath:fluidparticles:callback_error'));
%!         end
%!     end
%! end

%!test
%! % Given a nonfinite scalar callback, when solved, then the native no_value survives.
%! try
%!     ricemath.fluidparticles.terminal_reynolds_number(@(r) NaN, 16, 1);
%!     error('test:missing', 'expected native error');
%! catch err
%!     assert(strcmp(err.identifier, 'ricemath:fluidparticles:no_value'));
%! end

%!test
%! % Given a nested solver call, when its callback fails, then call-local errors survive.
%! inner = @(r) ricemath.fluidparticles.terminal_reynolds_number(...
%!     @(x) error('test:nested', 'nested failure'), single(16), 1);
%! try
%!     ricemath.fluidparticles.terminal_reynolds_number(inner, 16, 1);
%!     error('test:missing', 'expected nested error');
%! catch err
%!     assert(strcmp(err.identifier, 'test:nested'));
%! end
%! assert(ricemath.fluidparticles.terminal_reynolds_number(@(x) 24 ./ x, 16, 1) > 0);
