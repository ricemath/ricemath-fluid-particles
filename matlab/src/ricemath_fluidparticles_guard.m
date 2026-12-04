function [guarded, check] = ricemath_fluidparticles_guard(drag)
    % RICEMATH_FLUIDPARTICLES_GUARD Defer callback errors until the library has returned.
    %   [guarded, check] = ricemath_fluidparticles_guard(drag)
    %   guarded accepts Reynolds number; check rethrows the original caught exception.
    %   Each invocation keeps separate error storage, including nested solver calls.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    saved = [];
    guarded = @Invoke;
    check = @Finish;

    function value = Invoke(re)
        value = NaN;
        if ~isempty(saved)
            return
        end
        try
            result = drag(re);
            if ~(isnumeric(result) || islogical(result)) || ~isreal(result) || ...
               ~isscalar(result) || issparse(result)
                error('ricemath:fluidparticles:callback_error', ...
                      'drag must return a real full numeric scalar');
            end
            value = double(result);
        catch err
            saved = err;
        end
    end

    function Finish()
        if ~isempty(saved)
            rethrow(saved);
        end
    end

end
