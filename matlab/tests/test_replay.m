function test_replay()
    % TEST_REPLAY Replay native result rows through the public wrappers.
    %   Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_FLUID_PARTICLES_RESULTS');
    if isempty(path)
        error('test:results', 'RICEMATH_FLUID_PARTICLES_RESULTS is not set');
    end
    lines = strsplit(strtrim(fileread(path)), '\n');
    counts = [0, 0];
    seen = {};
    differences = {};
    expected = [];
    for k = 1:numel(lines)
        line = lines{k};
        if strncmp(line, 'END ', 4)
            assert(isempty(expected), 'duplicate END');
            expected = str2double(line(5:end));
            continue
        end
        assert(isempty(expected), 'row after END');
        cells = strsplit(line, '\t');
        assert(numel(cells), 8, 'R column count');
        assert(cells{1}, 'R');
        precision = find(strcmp(cells{2}, {'f64', 'f32'}));
        assert(numel(precision), 1, 'unknown precision');
        counts(precision) = counts(precision) + 1;
        seen{end + 1} = [cells{2} ':' cells{3}];
        try
            replay_row(cells);
        catch err
            differences{end + 1} = sprintf('line %d %s %s: %s', ...
                                           k, cells{3}, cells{4}, err.message);
        end
    end
    fprintf('MATLAB replay: %d rows (f64 %d, f32 %d), %d differences\n', ...
            sum(counts), counts(1), counts(2), numel(differences));
    for k = 1:min(10, numel(differences))
        fprintf('%s\n', differences{k});
    end
    assert(sum(counts), expected, 'END count');
    assert(isempty(differences), 'fixture replay differences');
    check_coverage(seen);
end

function check_coverage(seen)
    % Pin the bindings without producer rows so any coverage change requires review.
    missing = {'almedeij_drag_coefficient', 'babu_minimum_fluidization_reynolds', ...
               'bed_height_at_voidage', 'ceylan_drag_coefficient', ...
               'di_felice_wall_factor', 'dimensionless_diameter', 'dimensionless_velocity', ...
               'engelund_hansen_drag_coefficient', 'ferguson_church_dimensionless_velocity', ...
               'fluidized_bed_pressure_drop', 'francis_wall_factor', 'graf_drag_coefficient', ...
               'haberman_sayre_wall_factor', ...
               'hadamard_rybczynski_drag_coefficient', 'hadamard_rybczynski_factor', ...
               'hadamard_rybczynski_terminal_velocity', 'holzer_sommerfeld_drag_coefficient', ...
               'mikhailov_freire_drag_coefficient', 'munroe_wall_factor', ...
               'richardson_minimum_fluidization_reynolds', ...
               'saxena_vogel_minimum_fluidization_reynolds', 'stokes_number', ...
               'thonglimp_minimum_fluidization_reynolds', ...
               'tran_cong_drag_coefficient', 'wen_yu_voidage_inertial', 'wen_yu_voidage_viscous'};
    names = ricemath_fluidparticles_mex('functions');
    for precision = {'f64', 'f32'}
        prefix = [precision{1} ':'];
        covered = strrep(seen(strncmp(seen, prefix, numel(prefix))), prefix, '');
        assert(isempty(setdiff(covered, names)), 'unbound producer function');
        assert(sort(setdiff(names(:)', covered)), sort(missing), ...
               ['bindings without producer rows changed for ' precision{1}]);
    end
end

function replay_row(cells)
    % Decode arguments independently of the implementation under test.
    assert(~isempty(regexp(cells{5}, '^([0-9a-f]{16},)*[0-9a-f]{16}$', 'once')));
    args = num2cell(hex2num(char(strsplit(cells{5}, ','))))';
    if strcmp(cells{2}, 'f32')
        args = cellfun(@single, args, 'UniformOutput', false);
    end
    name = cells{3};
    if any(strcmp(name, {'terminal_reynolds_number', 'terminal_velocity'}))
        law = args{1};
        shape = args{2};
        drag = @(re) replay_drag(law, shape, re);
        args = [{drag}, args(3:end)];
    end
    [result, err] = feval(['ricemath.fluidparticles.' name], args{:});
    status = str2double(cells{6});
    if status == 0
        assert(isempty(err));
        assert(isscalar(result));
        assert(isa(result, 'single'), strcmp(cells{2}, 'f32'));
        assert(num2hex(double(result)), cells{7}, 'result bits');
        assert(cells{8}, '-');
    else
        assert(isempty(result));
        assert(err.status, status);
        assert(err.code, status);
        field = cells{8};
        if strcmp(field, '-')
            field = '';
        end
        assert(err.field, field, 'detail field');
        assert(cells{7}, '-');
    end
end

function value = replay_drag(law, shape, re)
    % The two rational callbacks avoid repeated wrapper validation during bisection.
    if law == 0
        value = cast(24, class(re)) ./ re;
    elseif law == 1
        value = cast(24, class(re)) ./ re + cast(4.5, class(re));
    else
        value = ricemath_fluidparticles_mex('drag_coefficient', isa(re, 'single'), ...
                                            double(law), double(shape), double(re));
    end
end

%!test
%! % Given native fixture results, when replayed, then every bound function agrees.
%! test_replay();

%!test
%! % Given no results variable, when replay starts, then the message names it.
%! name = 'RICEMATH_FLUID_PARTICLES_RESULTS';
%! saved = getenv(name);
%! unwind_protect
%!     setenv(name, '');
%!     try
%!         test_replay();
%!         error('test:missing', 'expected missing results error');
%!     catch err
%!         assert(err.identifier, 'test:results');
%!         assert(~isempty(strfind(err.message, name)));
%!     end
%! unwind_protect_cleanup
%!     setenv(name, saved);
%! end_unwind_protect
