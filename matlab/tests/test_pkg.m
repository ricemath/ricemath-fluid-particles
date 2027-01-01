function test_pkg(folder)
    % TEST_PKG Install a package in an isolated Octave process and temporary prefix.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(which('test_pkg'))));
    if nargin == 0
        folder = outside_tempname(root);
        mkdir(folder);
        cleanup = onCleanup(@() rmdir(folder, 's'));
        child = sprintf('addpath(''%s''); test_pkg(''%s'');', ...
                        strrep(fileparts(which('test_pkg')), '''', ''''''), folder);
        command = sprintf(['env XDG_CONFIG_HOME=%s octave --no-gui --no-window-system ' ...
                           '--norc --quiet --eval %s'], quote_path(folder), quote_path(child));
        [status, output] = system(command);
        assert(status, 0, output);
        return
    end
    addpath(fullfile(root, 'matlab', 'pkg'));
    mex_file = fullfile(root, 'target', 'matlab', 'ricemath_fluidparticles_mex.mex');
    archive = build_pkg(fullfile(folder, 'build'), mex_file);
    assert(exist(archive, 'file'), 2);
    contents = fullfile(folder, 'contents');
    untar(archive, contents);
    staged = dir(fullfile(contents, 'ricemath-fluidparticles-*'));
    assert(numel(staged), 1);
    package = fullfile(contents, staged(1).name);
    for name = {'LICENSE-MIT', 'LICENSE-APACHE'}
        assert(fileread(fullfile(package, name{1})), fileread(fullfile(root, name{1})));
    end
    assert(fileread(fullfile(package, 'DESCRIPTION')), ...
           fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION')));
    index = fileread(fullfile(package, 'INDEX'));
    assert(~isempty(strfind(index, 'ricemath.fluidparticles.version')));
    pkg('prefix', fullfile(folder, 'prefix'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'packages'));
    pkg('install', '-local', archive);
    pkg('load', 'ricemath-fluidparticles');
    installed = which('ricemath_fluidparticles_mex');
    assert(strncmp(installed, folder, numel(folder)), 'MEX must come from the package');
    wrapper = which('ricemath.fluidparticles.stokes_drag_coefficient');
    assert(strncmp(wrapper, folder, numel(folder)), 'wrapper must come from the package');
    [value, err] = ricemath.fluidparticles.stokes_drag_coefficient(single(0.5));
    assert(value, single(24) / single(0.5));
    assert(isa(value, 'single') && isempty(err));
    version = regexp(fileread(fullfile(root, 'Cargo.toml')), ...
                     '(?m)^version = "([^"]+)"', 'tokens', 'once');
    assert(ricemath.fluidparticles.version(), version{1});
    for name = {'basset_history_force', 'particle_trajectory_step'}
        wrapper = which(['ricemath.fluidparticles.' name{1}]);
        assert(strncmp(wrapper, folder, numel(folder)), 'motion wrapper must be installed');
        assert(~isempty(strfind(index, ['ricemath.fluidparticles.' name{1}])));
    end
    value = ricemath.fluidparticles.basset_history_force([0, 0], 1, 1, 1, 1);
    assert(value, 0);
    pkg('unload', 'ricemath-fluidparticles');
    pkg('uninstall', '-local', 'ricemath-fluidparticles');
    assert(isempty(pkg('list', 'ricemath-fluidparticles')));
end

function folder = outside_tempname(root)
    % Choose a temporary name; build_pkg refuses folders inside the checkout, so a
    % checkout-local TMPDIR falls back to the system folder for this one name.
    folder = tempname();
    inside = canonicalize_file_name(root);
    if strncmp(make_absolute_filename(folder), [inside filesep()], numel(inside) + 1)
        folder = tempname('/tmp');
    end
end

function quoted = quote_path(value)
    % Quote one shell argument, including embedded apostrophes.
    quoted = ['''' strrep(value, '''', '''"''"''') ''''];
end

%!test
%! % Given a built archive, when installed locally, then its installed files serve calls.
%! test_pkg();

%!test
%! % Given invalid build inputs, when building, then failure leaves no output folder.
%! root = fileparts(fileparts(fileparts(which('test_pkg'))));
%! old_path = path();
%! cleanup = onCleanup(@() path(old_path));
%! addpath(fullfile(root, 'matlab', 'pkg'));
%! fail('build_pkg(root, which(''ricemath_fluidparticles_mex''))', ...
%!      'output folder must be outside the checkout');
%! folder = tempname();
%! inside = canonicalize_file_name(root);
%! if strncmp(make_absolute_filename(folder), [inside filesep()], numel(inside) + 1)
%!   folder = tempname('/tmp');
%! end
%! fail('build_pkg(folder, fullfile(folder, ''missing.mex''))', 'MEX file does not exist');
%! assert(~exist(folder, 'dir'));
