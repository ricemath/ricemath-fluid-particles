function out = ricemath_fluidparticles_call(name, varargin)
    % RICEMATH_FLUIDPARTICLES_CALL Call one function of the C library through the MEX gateway.
    %   out = ricemath_fluidparticles_call(name, a1, ..., an)
    %
    %   Inputs: name is the Rust name; each a is a real numeric or logical array.
    %   Outputs: out is double; it is single when an input is single (the _f32 export runs).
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
    use_single = false;
    args = cell(1, numel(varargin));
    for k = 1:numel(varargin)
        x = varargin{k};
        if ~(isnumeric(x) || islogical(x)) || ~isreal(x) || issparse(x)
            error('ricemath:fluidparticles:invalid_argument', ...
                  'argument %d must be a real full numeric array', k);
        end
        use_single = use_single || isa(x, 'single');
        args{k} = double(x);
    end
    if callback
        try
            out = ricemath_fluidparticles_mex(name, use_single, drag, args{:});
        catch err
            check();
            rethrow(err);
        end
        check();
    else
        out = ricemath_fluidparticles_mex(name, use_single, args{:});
    end
    if use_single
        out = single(out);
    end
end
