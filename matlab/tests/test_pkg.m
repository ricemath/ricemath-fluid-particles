function test_pkg()
    % TEST_PKG Install and exercise a package without checkout paths available.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(which('test_pkg'))));
    old_path = path();
    [old_prefix, old_arch] = pkg('prefix');
    old_list = pkg('local_list');
    folder = tempname();
    mkdir(folder);
    cleanup = onCleanup(@() restore_package(folder, old_path, old_prefix, old_arch, old_list));
    addpath(fullfile(root, 'matlab', 'pkg'));
    mex_file = which('ricemath_fluidparticles_mex');
    archive = build_pkg(fullfile(folder, 'build'), mex_file);
    assert(exist(archive, 'file'), 2);
    pkg('prefix', fullfile(folder, 'prefix'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'packages'));
    pkg('install', '-local', archive);
    rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
            fileparts(mex_file));
    clear ricemath_fluidparticles_mex;
    pkg('load', 'ricemath-fluidparticles');
    installed = which('ricemath_fluidparticles_mex');
    assert(strncmp(installed, folder, numel(folder)), 'MEX must come from the package');
    wrapper = which('ricemath.fluidparticles.stokes_drag_coefficient');
    assert(strncmp(wrapper, folder, numel(folder)), 'wrapper must come from the package');
    [value, err] = ricemath.fluidparticles.stokes_drag_coefficient(single(0.5));
    assert(value, single(24) / single(0.5));
    assert(isa(value, 'single') && isempty(err));
    assert(ricemath.fluidparticles.version(), ...
           regexp(fileread(fullfile(root, 'Cargo.toml')), ...
                  '(?m)^version = "([^"]+)"', 'tokens', 'once'){1});
    pkg('unload', 'ricemath-fluidparticles');
    pkg('uninstall', '-local', 'ricemath-fluidparticles');
    assert(isempty(pkg('list', 'ricemath-fluidparticles')));
end

function restore_package(folder, old_path, old_prefix, old_arch, old_list)
    % Restore process settings even after a failed assertion or install.
    clear ricemath_fluidparticles_mex;
    pkg('prefix', old_prefix, old_arch);
    pkg('local_list', old_list);
    path(old_path);
    if exist(folder, 'dir')
        rmdir(folder, 's');
    end
end

%!test
%! % Given a built archive, when installed locally, then only its installed files serve calls.
%! test_pkg();

%!test
%! % Given an output folder in the checkout, when building, then no package is written.
%! root = fileparts(fileparts(fileparts(which('test_pkg'))));
%! old_path = path();
%! cleanup = onCleanup(@() path(old_path));
%! addpath(fullfile(root, 'matlab', 'pkg'));
%! caught = false;
%! try
%!     build_pkg(root, which('ricemath_fluidparticles_mex'));
%! catch err
%!     caught = true;
%!     assert(err.identifier, 'ricemath:package:output_in_tree');
%! end
%! assert(caught);
