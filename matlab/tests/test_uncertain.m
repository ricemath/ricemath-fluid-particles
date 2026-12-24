function test_uncertain()
    % TEST_UNCERTAIN Measured calls of the public MATLAB binding.
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function rows = reference_rows()
%!    text = fileread('tests/data/uncertain_reference.tsv');
%!    lines = strsplit(strtrim(text), "\n");
%!    rows = {};
%!    for k = 1:numel(lines)
%!        f = strsplit(lines{k}, "\t");
%!        if lines{k}(1) ~= '#' && numel(f) == 6 && ~isempty(regexp(f{1}, '_propagate$', 'once'))
%!            rows{end + 1} = f; %#ok<AGROW>
%!        end
%!    end
%!endfunction

%!function x = numbers(text)
%!    x = cellfun(@str2double, strsplit(text, ','));
%!endfunction

%!test
%! % Given the reference file, when measured calls run, then value, std_dev and gradient agree.
%! rows = reference_rows();
%! assert(numel(rows) > 50);
%! for k = 1:numel(rows)
%!     f = rows{k};
%!     name = regexprep(f{1}, '_propagate$', '');
%!     v = numbers(f{2});
%!     s = numbers(f{3});
%!     args = cell(1, numel(v));
%!     for j = 1:numel(v)
%!         args{j} = struct('value', v(j), 'std_dev', s(j));
%!     end
%!     warning('off', 'ricemath:fluidparticles:near_limit');
%!     r = ricemath.fluidparticles.(name)(args{:});
%!     plain = ricemath.fluidparticles.(name)(num2cell(v){:});
%!     assert(typecast(r.value, 'uint64'), typecast(plain, 'uint64'));
%!     assert(r.value, str2double(f{4}), 1e-9 * abs(str2double(f{4})) + 1e-300);
%!     assert(r.std_dev, str2double(f{6}), 1e-9 * abs(str2double(f{6})) + 1e-300);
%!     g = numbers(f{5});
%!     assert(r.gradient, g, 1e-9 * max(abs(g)) + 1e-300);
%! end

%!test
%! % Given exact and zero-deviation inputs, when a call runs, then std_dev is zero.
%! r = ricemath.fluidparticles.stokes_drag_coefficient(struct('value', 0.25, 'std_dev', 0));
%! assert(r.std_dev, 0);
%! assert(r.value, ricemath.fluidparticles.stokes_drag_coefficient(0.25));
%! r = ricemath.fluidparticles.particle_reynolds_number(1, struct('value', 0.01, 'std_dev', 0), 1000, 0.001);
%! assert(r.std_dev, 0);

%!test
%! % Given a number, when it is mixed with a struct, then the number is exact.
%! a = ricemath.fluidparticles.particle_reynolds_number(1, struct('value', 0.01, 'std_dev', 1e-4), 1000, 0.001);
%! b = ricemath.fluidparticles.particle_reynolds_number(struct('value', 1, 'std_dev', 0), struct('value', 0.01, 'std_dev', 1e-4), 1000, 0.001);
%! assert(a.std_dev, b.std_dev);
%! assert(a.gradient, b.gradient);

%!test
%! % Given plain numbers, when a call runs, then the result is a double or single number.
%! assert(class(ricemath.fluidparticles.stokes_drag_coefficient(0.25)), 'double');
%! assert(class(ricemath.fluidparticles.stokes_drag_coefficient(single(0.25))), 'single');
%! r = ricemath.fluidparticles.stokes_drag_coefficient(struct('value', single(0.25), 'std_dev', 0));
%! assert(class(r.value), 'single');

%!error <std_dev> ricemath.fluidparticles.stokes_drag_coefficient(struct('value', 0.25, 'std_dev', -1))
%!error <std_dev> ricemath.fluidparticles.stokes_drag_coefficient(struct('value', 0.25, 'std_dev', NaN))
%!error <std_dev> ricemath.fluidparticles.stokes_drag_coefficient(struct('value', 0.25, 'std_dev', Inf))
%!error <array> ricemath.fluidparticles.stokes_drag_coefficient([struct('value', 0.25, 'std_dev', 0), struct('value', 0.5, 'std_dev', 0)])
%!error <invalid input re> ricemath.fluidparticles.stokes_drag_coefficient(struct('value', -1, 'std_dev', 0.1))
%!error <std_dev> ricemath.fluidparticles.stokes_drag_coefficient(struct('value', 0.25))

%!test
%! % Given an interval that leaves the range, when a call runs, then the result and a warning come.
%! lastwarn('');
%! warning('off', 'all');
%! r = ricemath.fluidparticles.stokes_drag_coefficient(struct('value', 0.99, 'std_dev', 0.01));
%! [msg, id] = lastwarn();
%! warning('on', 'all');
%! assert(id, 'ricemath:fluidparticles:near_limit');
%! assert(~isempty(strfind(msg, 're')));
%! assert(isfinite(r.value) && isfinite(r.std_dev));

%!test
%! % Given a jump with no output left, when a call runs, then the call fails as unavailable.
%! caught = '';
%! try
%!     ricemath.fluidparticles.stokes_drag_coefficient(struct('value', 1e-200, 'std_dev', 1e-202));
%! catch err
%!     caught = err.identifier;
%! end
%! assert(caught, 'ricemath:fluidparticles:unavailable');
%! caught = '';
%! try
%!     ricemath.fluidparticles.morton_number(struct('value', 1000, 'std_dev', 1e-3), 1000, 1e-3, 0.07, 9.81);
%! catch err
%!     caught = err.identifier;
%! end
%! assert(caught, 'ricemath:fluidparticles:unavailable');
