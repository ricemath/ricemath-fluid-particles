function test_docs(document)
    % TEST_DOCS Check the example, its output, and complete API coverage.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(which('test_docs'))));
    if nargin == 0
        document = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    script = fullfile(root, 'matlab', 'examples', 'example.m');
    source = regexp(document, '```matlab\n([\s\S]*?)```', 'tokens', 'once');
    assert(~isempty(source), 'missing MATLAB example block');
    assert(strcmp(source{1}, fileread(script)), 'document script differs from example.m');
    marker = '<!-- expected output of matlab/examples/example.m -->';
    expected = regexp(document, [marker '\s*```text\n([\s\S]*?)```'], 'tokens', 'once');
    assert(~isempty(expected), 'missing expected output block');
    actual = evalc('eval(fileread(script))');
    want = strsplit(expected{1}, sprintf('\n'), 'collapsedelimiters', false);
    got = strsplit(actual, sprintf('\n'), 'collapsedelimiters', false);
    assert(numel(want), numel(got), 'example output line count differs');
    for k = 1:numel(want)
        assert(strcmp(want{k}, got{k}), sprintf('example output line %d differs', k));
    end
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    quoted = strrep(generator, '''', '''"''"''');
    [status, names] = system(['python3 -I ''' quoted ''' --list']);
    assert(status, 0);
    for name = strsplit(strtrim(names), sprintf('\n'))
        assert(~isempty(strfind(document, ['`' name{1} '('])), ...
               ['API missing ' name{1}]);
    end
end

%!test
%! % Given the document, when checked, then script, output and API names agree.
%! test_docs();

%!test
%! % Given an altered output line, when checked, then the diagnostic names that line.
%! root = fileparts(fileparts(fileparts(which('test_docs'))));
%! document = fileread(fullfile(root, 'docs', 'matlab.md'));
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! changed = regexprep(document, [marker '\s*```text\n[^\n]*'], ...
%!                     [marker sprintf('\n```text\nchanged output')]);
%! assert(~strcmp(changed, document));
%! caught = false;
%! try
%!     test_docs(changed);
%! catch err
%!     caught = true;
%!     assert(~isempty(strfind(err.message, 'example output line 1 differs')));
%! end
%! assert(caught);
