<?php

declare(strict_types=1);

namespace RiceMath\FluidParticles;

/** Load the C library one time. */
final class Library
{
    private static ?\FFI $ffi = null;

    /** Return the FFI object. Order: RICEMATH_FLUID_PARTICLES_LIB, php/lib/, system search. */
    public static function ffi(): \FFI
    {
        if (self::$ffi !== null) {
            return self::$ffi;
        }
        if (!extension_loaded('ffi') || !class_exists(\FFI::class)) {
            throw self::fail(['the ffi extension is not loaded']);
        }
        $name = match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_fluid_particles_capi.dylib',
            'Windows' => 'ricemath_fluid_particles_capi.dll',
            default => 'libricemath_fluid_particles_capi.so',
        };
        $tried = [];
        $candidates = [];
        $env = getenv('RICEMATH_FLUID_PARTICLES_LIB');
        if (is_string($env) && $env !== '') {
            $candidates[] = $env;
        }
        $candidates[] = dirname(__DIR__) . '/lib/' . $name;
        $candidates[] = $name;
        $declarations = (string) file_get_contents(__DIR__ . '/declarations.h');
        foreach ($candidates as $path) {
            try {
                self::$ffi = \FFI::cdef($declarations, $path);
                return self::$ffi;
            } catch (\Throwable $error) {
                $tried[] = $path . ': ' . $error->getMessage();
            }
        }
        throw self::fail($tried);
    }

    /** @param list<string> $tried */
    private static function fail(array $tried): FluidParticlesException
    {
        $reason = 'cannot load the C library. Tried: ' . implode('; ', $tried);
        return new FluidParticlesException(ErrorKind::Load, 0, -1, '', $reason);
    }
}
