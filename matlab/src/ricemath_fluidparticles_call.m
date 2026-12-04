function [out, err] = ricemath_fluidparticles_call(name, varargin)
    % RICEMATH_FLUIDPARTICLES_CALL Call one function of the C library through the MEX gateway.
    %   out = ricemath_fluidparticles_call(name, a1, ..., an)
    %
    %   Inputs: name is the Rust name; each a is a real numeric or logical array.
    %   Outputs: out is double; single inputs select the _f32 export.
    %   err is empty on success, or holds status, kind_name, message and C details.
    %   Errors: ricemath:fluidparticles:invalid_argument for a bad argument type, else the
    %   identifier ricemath:fluidparticles:<kind> of the C status.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    callback = strcmp(name, 'terminal_reynolds_number') || strcmp(name, 'terminal_velocity');
    if callback
        if isempty(varargin) || ~isa(varargin{1}, 'function_handle')
            error('ricemath:fluidparticles:invalid_argument', 'drag must be a function handle');
        end
        [drag, check] = ricemath_fluidparticles_guard(varargin{1});
        varargin = varargin(2:end);
    end
    [args, use_single] = prepare_args(varargin);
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
    if any(strcmp(err.kind_name, {'invalid_input', 'out_of_range'}))
        message = sprintf('%s %s: %s', words, err.field, err.reason);
    else
        message = sprintf('%s: %s', words, err.reason);
    end
end

function [args, use_single] = prepare_args(inputs)
    % Select precision and check the arrays before entering the gateway.
    use_single = false;
    args = cell(1, numel(inputs));
    for k = 1:numel(inputs)
        x = inputs{k};
        if ~(isnumeric(x) || islogical(x)) || ~isreal(x) || issparse(x)
            error('ricemath:fluidparticles:invalid_argument', ...
                  'argument %d must be a real full numeric array', k);
        end
        use_single = use_single || isa(x, 'single');
        args{k} = double(x);
    end
end
