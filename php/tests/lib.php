<?php

declare(strict_types=1);

// Helpers that every test program shares.
error_reporting(E_ALL);
set_error_handler(static function (int $no, string $text, string $file, int $line): bool {
    fwrite(STDERR, "PHP message ($no): $text in $file:$line\n");
    exit(1);
});
require dirname(__DIR__) . '/src/autoload.php';

/** Stop the program with exit code 1 when a condition is false. */
function check(bool $ok, string $what): void
{
    if (!$ok) {
        fwrite(STDERR, "FAIL: $what\n");
        exit(1);
    }
}

/** Return the root of the repository. */
function root(): string
{
    return dirname(__DIR__, 2);
}

/** @return list<string> The names of the C functions in the headers, without the prefix. */
function header_functions(): array
{
    $names = [];
    foreach (glob(root() . '/capi/include/*.h') ?: [] as $file) {
        $text = (string) file_get_contents($file);
        preg_match_all('/^(?:int32_t|const char \*)\s*rm_fluidparticles_(\w+)\(/m', $text, $found);
        array_push($names, ...$found[1]);
    }
    return $names;
}

/** Return the snake_case name in lowerCamelCase. */
function camel(string $name): string
{
    return lcfirst(str_replace(' ', '', ucwords(str_replace('_', ' ', $name))));
}

/** Return the base name of a C function, without the f32, _u and _propagate suffixes. */
function base_name(string $name): string
{
    preg_match('/^(.*?)(_f32)?(_u|_propagate)?(_f32)?$/', $name, $found);
    return $found[1];
}

/** Return the PHP command and the environment for a child program. */
function run_php(string $file, array $env = [], string $stdin = ''): array
{
    $library = root() . '/target/release/libricemath_fluid_particles_capi.so';
    $env = $env + ['RICEMATH_FLUID_PARTICLES_LIB' => (string) (getenv('RICEMATH_FLUID_PARTICLES_LIB') ?: $library),
        'PATH' => (string) getenv('PATH')];
    $command = [PHP_BINARY, '-d', 'ffi.enable=1', '-d', 'error_reporting=-1', $file];
    $process = proc_open($command, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes, null, $env);
    check(is_resource($process), 'cannot start php');
    $out = (string) stream_get_contents($pipes[1]);
    $err = (string) stream_get_contents($pipes[2]);
    $code = proc_close($process);
    return [$code, $out, $err];
}
