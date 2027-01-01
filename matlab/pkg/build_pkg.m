function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage a binary Octave package outside the repository.
    %   archive = build_pkg(out_dir, mex_file)
    %   out_dir must exist outside the checkout; it is created if absent.
    %   mex_file is a gateway built for the installing Octave and host.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    root = canonicalize_file_name(root);
    reject_tree(out_dir, root);
    if ~exist(mex_file, 'file')
        error('ricemath:package:missing_mex', 'MEX file does not exist');
    end
    if ~exist(out_dir, 'dir')
        mkdir(out_dir);
    end
    out_dir = canonicalize_file_name(out_dir);
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, '(?m)^Version: ([^\n]+)', 'tokens', 'once');
    cargo = regexp(fileread(fullfile(root, 'Cargo.toml')), ...
                   '(?m)^version = "([^"]+)"', 'tokens', 'once');
    assert(strcmp(version{1}, cargo{1}), 'package version differs from Cargo.toml');
    name = ['ricemath-fluidparticles-' version{1}];
    staging = tempname(out_dir);
    mkdir(staging);
    cleanup = onCleanup(@() rmdir(staging, 's'));
    package = fullfile(staging, name);
    mkdir(package);
    inst = fullfile(package, 'inst');
    copyfile(fullfile(root, 'matlab', 'src'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath', '+fluidparticles', '*.m'), ...
             fullfile(inst, '+ricemath', '+fluidparticles'));
    copyfile(mex_file, fullfile(inst, ['ricemath_fluidparticles_mex.' mexext()]));
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-MIT'), package);
    copyfile(fullfile(root, 'LICENSE-APACHE'), package);
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    quoted = strrep(generator, '''', '''"''"''');
    [status, names] = system(['python3 -I ''' quoted ''' --list']);
    assert(status == 0, 'cannot list generated functions');
    index = sprintf('ricemath-fluidparticles >> Fluid particle correlations\nCorrelations\n');
    for entry = strsplit(strtrim(names), sprintf('\n'))
        index = [index sprintf(' ricemath.fluidparticles.%s\n', entry{1})];
    end
    index = [index sprintf([' ricemath.fluidparticles.basset_history_force\n' ...
                            ' ricemath.fluidparticles.particle_trajectory_step\n' ...
                            ' ricemath.fluidparticles.version\n'])];
    file = fopen(fullfile(package, 'INDEX'), 'w');
    assert(file >= 0, 'cannot write INDEX');
    close_file = onCleanup(@() fclose(file));
    fprintf(file, '%s', index);
    clear close_file;
    archive = fullfile(out_dir, [name '.tar.gz']);
    tar(archive, {name}, staging);
end

function reject_tree(out_dir, root)
    % Resolve the nearest existing parent so symlinks cannot lead into the tree.
    parent = make_absolute_filename(out_dir);
    while ~exist(parent, 'dir')
        next = fileparts(parent);
        assert(~strcmp(next, parent), 'cannot resolve output folder');
        parent = next;
    end
    parent = canonicalize_file_name(parent);
    if strcmp(parent, root) || strncmp(parent, [root filesep()], numel(root) + 1)
        error('ricemath:package:output_in_tree', 'output folder must be outside the checkout');
    end
end
