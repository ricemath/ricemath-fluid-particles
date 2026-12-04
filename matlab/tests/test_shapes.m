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
%!                || ~strcmp(f{6}, '0') || ~strcmp(f{4}, 'stokes')
%!                 continue
%!             end
%!             args = cellfun(@hex_input, strsplit(f{5}, ','), 'UniformOutput', false);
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
