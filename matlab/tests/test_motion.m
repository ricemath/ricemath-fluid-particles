function test_motion()
    % TEST_MOTION Replay the generated history and path rows through both precisions.
    %   Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given x34 rows, when motion wrappers run, then both precisions match the oracle.
%! lines = strsplit(fileread('tests/data/x34.tsv'), '\n');
%! seen = [0, 0];
%! for k = 1:numel(lines)
%!     cells = strsplit(lines{k}, '\t');
%!     if ~any(strcmp(cells{1}, {'basset', 'path'}))
%!         continue
%!     end
%!     a = str2double(strsplit(cells{2}, ','));
%!     want = str2double(cells(3:end));
%!     for narrow = [false, true]
%!         args = a;
%!         if narrow
%!             args = single(args);
%!         end
%!         if strcmp(cells{1}, 'basset')
%!             got = ricemath.fluidparticles.basset_history_force( ...
%!                 args(5:end), args(1), args(2), args(3), args(4));
%!             tolerance = 1e-13;
%!             if narrow
%!                 tolerance = 3e-5;
%!             end
%!         else
%!             got = zeros(1, 4, class(args));
%!             for j = 1:2000
%!                 got = ricemath.fluidparticles.particle_trajectory_step( ...
%!                     @ricemath.fluidparticles.schiller_naumann_drag_coefficient, ...
%!                     got, args(1), args(2), args(3), args(4), args(5), args(6:7), args(8) / 2000);
%!             end
%!             tolerance = 1e-8;
%!             if narrow
%!                 tolerance = 2e-3;
%!             end
%!         end
%!         assert(isa(got, 'single'), narrow);
%!         assert(all(abs(double(got) - want) <= tolerance * max(abs(want), 1e-12)));
%!     end
%!     seen = seen + [strcmp(cells{1}, 'basset'), strcmp(cells{1}, 'path')];
%! end
%! assert(seen, [3, 2]);

%!test
%! % Given invalid histories and shapes, when called, then no partial result escapes.
%! [out, err] = ricemath.fluidparticles.basset_history_force([0], 1, 1, 1, 1);
%! assert(isempty(out) && strcmp(err.field, 'relative_velocity'));
%! [out, err] = ricemath.fluidparticles.basset_history_force(single([0, NaN, 0]), 1, 1, 1, 1);
%! assert(isempty(out) && strcmp(err.field, 'relative_velocity'));
%! fail('ricemath.fluidparticles.basset_history_force([0, 0], 0, 1, 1, 1)', 'dt');
%! fail(['ricemath.fluidparticles.particle_trajectory_step(@(r) 1, ' ...
%!       '[0, 0, 0], 1, 2, 1, 1, 1, [1, 0], 0.1)'], 'shape');
%! fail(['ricemath.fluidparticles.particle_trajectory_step(@(r) error(''motion:sentinel'', ' ...
%!       '''motion callback''), [0, 0, 0, 0], 1, 2, 1, 1, 1, [1, 0], 0.1)'], 'motion callback');
