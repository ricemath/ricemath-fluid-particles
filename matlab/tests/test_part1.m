function test_part1()
    % TEST_PART1 Tests of the MEX gateway and generated wrappers; see the %!test blocks.
    %   test('test_part1')
    %
    %   The expected bits are the results of the Rust core that the gate writes with the example
    %   fixture_results (one run of the Rust functions over the generated fixtures); no value is
    %   typed here. The bit helpers assume a little-endian host.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function x = hex_to_double(h)
%!  x = typecast(fliplr(uint8(sscanf(h, '%2x'))'), 'double');
%!endfunction

%!function s = bits_of(x)
%!  s = lower(sprintf('%02x', fliplr(typecast(double(x), 'uint8'))));
%!endfunction

%!function rows = fixture_rows(name, prec)
%!  path = getenv('RICEMATH_FLUID_PARTICLES_RESULTS');
%!  if isempty(path)
%!    error('RICEMATH_FLUID_PARTICLES_RESULTS is not set');
%!  end
%!  lines = strsplit(fileread(path), "\n");
%!  rows = {};
%!  for k = 1:numel(lines)
%!    f = strsplit(lines{k}, "\t");
%!    if numel(f) >= 7 && strcmp(f{1}, 'R') && strcmp(f{2}, prec) && strcmp(f{3}, name) ...
%!       && strcmp(f{6}, '0')
%!      parts = strsplit(f{5}, ',');
%!      args = cellfun(@hex_to_double, parts, 'UniformOutput', false);
%!      rows{end + 1} = {args, f{7}};
%!    end
%!  end
%!endfunction

%!function root = repo_root()
%!  root = fullfile(fileparts(which('ricemath_fluidparticles_call')), '..', '..');
%!endfunction

%!function c = ifelse_single(prec)
%!  c = 'double';
%!  if strcmp(prec, 'f32')
%!    c = 'single';
%!  end
%!endfunction

% Given three functions of different modules, when called with the first two fixture
% arguments, then the result bits equal the Rust bits (f64 and f32).
%!test
%! names = {'stokes_drag_coefficient', 'ergun_pressure_gradient', 'richardson_zaki_exponent'};
%! for i = 1:numel(names)
%!   for prec = {'f64', 'f32'}
%!     rows = fixture_rows(names{i}, prec{1});
%!     assert(numel(rows) >= 2, [names{i} ' has two valid fixture rows']);
%!     for r = 1:2
%!       args = rows{r}{1};
%!       if strcmp(prec{1}, 'f32')
%!         args = cellfun(@single, args, 'UniformOutput', false);
%!       end
%!       y = feval(['ricemath.fluidparticles.' names{i}], args{:});
%!       assert(class(y), ifelse_single(prec{1}));
%!       assert(bits_of(y), rows{r}{2});
%!     end
%!   end
%! end

% Given an array input, when the function is called, then the shape is kept and each
% element equals the scalar call.
%!test
%! v = [1 2 3; 4 5 6];
%! y = ricemath.fluidparticles.particle_reynolds_number(v, 0.5, 1000, 0.25);
%! assert(size(y), [2 3]);
%! assert(y(2, 3), ricemath.fluidparticles.particle_reynolds_number(6, 0.5, 1000, 0.25));
%! z = ricemath.fluidparticles.particle_reynolds_number(v, v, 1000, 0.25);
%! assert(size(z), [2 3]);

% Given arrays of different sizes, when called, then the size error is thrown.
%!error <different size> ricemath.fluidparticles.particle_reynolds_number([1 2], [1 2 3], 1, 1)

% Given an invalid input, when called, then the kind identifier is thrown.
%!test
%! id = '';
%! try
%!   ricemath.fluidparticles.particle_reynolds_number(1, NaN, 1000, 0.25);
%! catch err
%!   id = err.identifier;
%! end
%! assert(id, 'ricemath:fluidparticles:invalid_input');

% Given the C library, when version is called, then it equals the Cargo.toml version.
%!test
%! text = fileread(fullfile(repo_root(), 'Cargo.toml'));
%! tok = regexp(text, '^version\s*=\s*"([^"]+)"', 'tokens', 'lineanchors', 'once');
%! assert(ricemath.fluidparticles.version(), tok{1});

% Given the bound names of the gateway, when listed, then each has a wrapper file.
%!test
%! names = ricemath_fluidparticles_mex('functions');
%! assert(numel(names) > 0);
%! folder = fullfile(repo_root(), 'matlab', 'generated', '+ricemath', '+fluidparticles');
%! for i = 1:numel(names)
%!   wrapper = fullfile(folder, [names{i} '.m']);
%!   if ~exist(wrapper, 'file')
%!     wrapper = fullfile(repo_root(), 'matlab', 'src', '+ricemath', ...
%!                        '+fluidparticles', [names{i} '.m']);
%!   end
%!   assert(exist(wrapper, 'file'), 2, names{i});
%! end

% Given an unknown gateway function, when called, then its identifier is thrown.
%!test
%! id = '';
%! try
%!   ricemath_fluidparticles_mex('unknown');
%! catch err
%!   id = err.identifier;
%! end
%! assert(id, 'ricemath:fluidparticles:unknown_function');
