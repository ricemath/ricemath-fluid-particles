function [out, err] = ricemath_fluidparticles_call(name, varargin)
    % RICEMATH_FLUIDPARTICLES_CALL Call one function of the C library through the MEX gateway.
    %   out = ricemath_fluidparticles_call(name, a1, ..., an)
    %
    %   Inputs: name is the Rust name; each a is a real numeric or logical array. When a
    %   plain numeric call meets a scalar struct with the fields value and std_dev, the call is
    %   an uncertain call: numbers are exact, each struct is an independent input.
    %   Outputs: out is double; single inputs select the _f32 export. An uncertain call
    %   returns a struct with value, std_dev, gradient and unavailable (name to reason).
    %   err is empty on success, or holds status, kind_name, message and C details.
    %   Errors: ricemath:fluidparticles:invalid_argument for a bad argument type, else the
    %   identifier ricemath:fluidparticles:<kind> of the C status.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    callback = strcmp(name, 'terminal_reynolds_number') || strcmp(name, 'terminal_velocity') ...
               || strcmp(name, 'particle_trajectory_step');
    if callback
        if isempty(varargin) || ~isa(varargin{1}, 'function_handle')
            error('ricemath:fluidparticles:invalid_argument', 'drag must be a function handle');
        end
        [drag, check] = ricemath_fluidparticles_guard(varargin{1});
        varargin = varargin(2:end);
    end
    [args, use_single, records] = prepare_args(varargin);
    if records
        if callback
            error('ricemath:fluidparticles:invalid_argument', ...
                  'a function that takes a drag handle has no uncertain call');
        end
        out = uncertain_call(name, varargin);
        err = [];
        return
    end
    if callback
        try
            [out, err] = ricemath_fluidparticles_mex(name, use_single, drag, args{:});
        catch err
            check();
            rethrow(err);
        end
        check();
    else
        [out, err] = ricemath_fluidparticles_mex(name, use_single, args{:});
    end
    if ~isempty(err)
        err.message = error_message(err);
        if nargout < 2
            error(['ricemath:fluidparticles:' err.kind_name], '%s', err.message);
        end
    end
    if use_single
        out = single(out);
    end
end

function message = error_message(err)
    % Render the words of the core Error Display implementation.
    words = strrep(err.kind_name, '_', ' ');
    if strcmp(err.kind_name, 'bad_std_dev')
        message = sprintf('bad std_dev: std_dev of %s must be finite and not negative', ...
                          input_at(err.status, err.names));
        return
    end
    if any(strcmp(err.kind_name, {'invalid_input', 'out_of_range'}))
        message = sprintf('%s %s: %s', words, err.field, err.reason);
    else
        message = sprintf('%s: %s', words, err.reason);
    end
end

function [args, use_single, records] = prepare_args(inputs)
    % Select precision and check the arrays before entering the gateway. A struct is
    % looked at only here, after the numeric test failed.
    use_single = false;
    records = false;
    args = cell(1, numel(inputs));
    for k = 1:numel(inputs)
        x = inputs{k};
        if ~(isnumeric(x) || islogical(x)) || ~isreal(x) || issparse(x)
            if isstruct(x)
                records = true;
                return
            end
            error('ricemath:fluidparticles:invalid_argument', ...
                  'argument %d must be a real full numeric array', k);
        end
        use_single = use_single || isa(x, 'single');
        args{k} = double(x);
    end
end

function result = uncertain_call(name, inputs)
    % Run one measured call: numbers are exact, a scalar struct is an independent input.
    pname = [name '_propagate'];
    names = ricemath_fluidparticles_mex('inputs', pname);
    if numel(inputs) ~= numel(names)
        error('ricemath:fluidparticles:invalid_argument', '%s takes %d arguments', ...
              name, numel(names));
    end
    values = zeros(1, numel(names));
    spreads = zeros(1, numel(names));
    use_single = false;
    for k = 1:numel(inputs)
        [values(k), spreads(k), wide] = measured_input(inputs{k}, names{k});
        use_single = use_single || wide;
    end
    [row, err] = ricemath_fluidparticles_mex(pname, use_single, num2cell(values){:}, ...
                                             num2cell(spreads){:});
    if ~isempty(err)
        err.names = names;
        err.kind_name = status_kind(err);
        error(['ricemath:fluidparticles:' err.kind_name], '%s', error_message(err));
    end
    result = unpack_result(row, names, use_single);
end

function kind = status_kind(err)
    % Name the extra statuses of the measured calls.
    extra = {'bad_std_dev', 'bad_correlation', 'unavailable'};
    code = mod(err.status, 256);
    kind = err.kind_name;
    if code >= 8 && code <= 10
        kind = extra{code - 7};
    end
end

function [value, spread, single_input] = measured_input(x, input)
    % Read one argument: a real number, or a scalar struct with value and std_dev.
    value = x;
    spread = 0;
    single_input = isa(x, 'single');
    if isstruct(x)
        if ~isscalar(x) || ~all(isfield(x, {'value', 'std_dev'}))
            error('ricemath:fluidparticles:invalid_argument', ...
                  '%s: an uncertain input is one struct with value and std_dev, not an array', ...
                  input);
        end
        value = x.value;
        spread = x.std_dev;
        single_input = isa(value, 'single') || isa(spread, 'single');
    end
    ok = @(y) (isnumeric(y) || islogical(y)) && isreal(y) && isscalar(y) && ~issparse(y);
    if ~ok(value)
        error('ricemath:fluidparticles:invalid_argument', '%s: value must be a real scalar', input);
    end
    if ~ok(spread)
        error('ricemath:fluidparticles:invalid_argument', ...
              '%s: std_dev must be a real scalar', input);
    end
    value = double(value);
    spread = double(spread);
end

function result = unpack_result(row, names, use_single)
    % Build the result struct; an unavailable output is NaN with a reason.
    note = row(3);
    gradient = row(4:end);
    result = struct('value', row(1), 'std_dev', row(2), 'gradient', gradient, ...
                    'unavailable', struct());
    reason = 'no finite single-valued uncertainty';
    if isnan(row(1))
        result.unavailable.value = reason;
    end
    if isnan(row(2))
        result.unavailable.std_dev = reason;
    end
    for k = find(isnan(gradient))
        result.unavailable.(['gradient_' names{k}]) = reason;
    end
    if isnan(row(1)) && isnan(row(2)) && all(isnan(gradient))
        error('ricemath:fluidparticles:unavailable', 'unavailable: no output remains');
    end
    if mod(note, 256) == 1
        warning('ricemath:fluidparticles:near_limit', ...
                'near_limit: %s is within two standard deviations of its limit', ...
                input_at(note, names));
    end
    if use_single
        result.value = single(result.value);
        result.std_dev = single(result.std_dev);
        result.gradient = single(result.gradient);
    end
end

function input = input_at(code, names)
    % The name of the input that a status or note code points to.
    position = floor(code / 256);
    if position >= 1 && position <= numel(names)
        input = names{position};
    else
        input = 'an input';
    end
end
