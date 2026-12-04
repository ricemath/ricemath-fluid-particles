function failures = run_tests()
    % RUN_TESTS Run the %!test blocks of every test_*.m file next to this file.
    %   failures = run_tests()
    %
    %   Outputs: failures is the number of failed blocks; the gate exits with it.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    folder = fileparts(mfilename('fullpath'));
    files = dir(fullfile(folder, 'test_*.m'));
    failures = 0;
    for k = 1:numel(files)
        [~, name] = fileparts(files(k).name);
        [passed, total, ~, ~, skipped] = test(name, 'quiet');
        printf('%s: %d of %d passed, %d skipped\n', name, passed, total, skipped);
        failures = failures + (total - passed - skipped);
    end
end
