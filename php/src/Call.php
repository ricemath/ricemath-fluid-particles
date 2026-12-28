<?php

declare(strict_types=1);

namespace RiceMath\FluidParticles;

/** Internal helpers that the generated class uses. They are not part of the API. */
final class Call
{
    /**
     * Call a plain function.
     *
     * @param list<mixed> $args
     * @return float|list<float>
     */
    public static function scalar(string $name, string $ctype, array $args, int $outLen = 0): float|array
    {
        $ffi = Library::ffi();
        $out = $outLen > 0 ? $ffi->new("{$ctype}[{$outLen}]") : $ffi->new($ctype);
        $detail = $ffi->new('rm_fluidparticles_error_detail');
        $held = null;
        $call = [];
        foreach ($args as $arg) {
            if ($arg instanceof \Closure) {
                $call[] = static function (float $re) use ($arg, &$held): float {
                    try {
                        return (float) $arg($re);
                    } catch (\Throwable $error) {
                        $held ??= $error;
                        return NAN;
                    }
                };
            } elseif (is_array($arg)) {
                $call[] = self::array($ffi, $ctype, array_values($arg));
            } else {
                $call[] = $arg;
            }
        }
        $function = 'rm_fluidparticles_' . $name;
        $call[] = $outLen > 0 ? $out : \FFI::addr($out);
        $call[] = \FFI::addr($detail);
        $status = $ffi->{$function}(...$call);
        if ($held !== null) {
            throw $held;
        }
        if ($status !== 0) {
            throw self::error($status, $detail);
        }
        if ($outLen > 0) {
            return array_map(static fn(int $i): float => (float) $out[$i], range(0, $outLen - 1));
        }
        return (float) $out->cdata;
    }

    /**
     * Call a function with uncertain inputs.
     *
     * @param list<Measured> $args
     */
    public static function measured(string $name, bool $f32, array $args): MeasuredResult
    {
        $ffi = Library::ffi();
        $suffix = $f32 ? '_f32' : '';
        $call = [];
        foreach ($args as $arg) {
            $item = $ffi->new('rm_measured' . $suffix);
            $item->value = $arg->value;
            $item->std_dev = $arg->stdDev;
            $call[] = $item;
        }
        $out = $ffi->new('rm_measured_out' . $suffix);
        $detail = $ffi->new('rm_fluidparticles_error_detail');
        $function = 'rm_fluidparticles_' . $name;
        $call[] = \FFI::addr($out);
        $call[] = \FFI::addr($detail);
        $status = $ffi->{$function}(...$call);
        if ($status !== 0) {
            throw self::error($status, $detail);
        }
        return self::result($out);
    }

    /**
     * Propagate the uncertainty of the inputs.
     *
     * @param list<float> $values
     * @param list<float> $stdDevs
     * @param list<float>|list<list<float>>|null $correlation
     */
    public static function propagate(
        string $name,
        bool $f32,
        int $arity,
        array $values,
        array $stdDevs,
        ?array $correlation,
        bool $gradient,
    ): Propagation {
        $ffi = Library::ffi();
        $ctype = $f32 ? 'float' : 'double';
        if (count($values) !== $arity || count($stdDevs) !== $arity) {
            throw FluidParticlesException::invalid('values', "need {$arity} values and {$arity} standard deviations");
        }
        $matrix = null;
        if ($correlation !== null) {
            $flat = [];
            array_walk_recursive($correlation, static function (mixed $item) use (&$flat): void {
                $flat[] = $item;
            });
            if (count($flat) !== $arity * $arity) {
                throw FluidParticlesException::invalid('correlation', "need {$arity} x {$arity} numbers");
            }
            $matrix = self::array($ffi, $ctype, $flat);
        }
        $grad = $gradient ? self::array($ffi, $ctype, array_fill(0, $arity, 0.0)) : null;
        $out = $ffi->new('rm_measured_out' . ($f32 ? '_f32' : ''));
        $detail = $ffi->new('rm_fluidparticles_error_detail');
        $function = 'rm_fluidparticles_' . $name;
        $status = $ffi->{$function}(
            self::array($ffi, $ctype, array_values($values)),
            self::array($ffi, $ctype, array_values($stdDevs)),
            $matrix,
            \FFI::addr($out),
            $grad,
            \FFI::addr($detail),
        );
        if ($status !== 0) {
            throw self::error($status, $detail);
        }
        $result = self::result($out);
        $list = null;
        if ($grad !== null) {
            $list = array_map(static fn(int $i): float => (float) $grad[$i], range(0, $arity - 1));
        }
        return new Propagation($result->value, $result->stdDev, $result->note, $result->noteText, $list);
    }

    /** Return the text, or the integer, of a utility function. */
    public static function text(string $name, ?int $code, bool $string): string|int
    {
        $ffi = Library::ffi();
        $function = 'rm_fluidparticles_' . $name;
        $value = $code === null ? $ffi->{$function}() : $ffi->{$function}($code);
        return $string ? (string) $value : (int) $value;
    }

    /** @param list<mixed> $items */
    private static function array(\FFI $ffi, string $ctype, array $items): \FFI\CData
    {
        $data = $ffi->new($ctype . '[' . max(1, count($items)) . ']');
        foreach ($items as $i => $item) {
            $data[$i] = (float) $item;
        }
        return $data;
    }

    private static function result(\FFI\CData $out): MeasuredResult
    {
        $note = (int) $out->note;
        $text = $note === 0 ? '' : self::text('note_text', $note, true);
        return new MeasuredResult((float) $out->value, (float) $out->std_dev, $note, (string) $text);
    }

    private static function error(int $status, \FFI\CData $detail): FluidParticlesException
    {
        $kind = ErrorKind::tryFrom($status & 255) ?? ErrorKind::UnknownError;
        $position = ($status >> 8) - 1;
        return new FluidParticlesException(
            $kind,
            (int) $detail->code,
            $position,
            rtrim(\FFI::string($detail->field), "\0"),
            rtrim(\FFI::string($detail->reason), "\0"),
            (int) $detail->set,
            (int) $detail->expected,
            (int) $detail->found,
            (int) $detail->index,
            (float) $detail->expected_value,
            (float) $detail->found_value,
        );
    }
}
