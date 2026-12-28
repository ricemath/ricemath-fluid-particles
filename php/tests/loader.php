<?php

declare(strict_types=1);

// Given a library path, when the package loads, then the order is env, php/lib, system; errors name each try.
require __DIR__ . '/lib.php';

$program = sys_get_temp_dir() . '/ricemath_php_loader_' . getmypid() . '.php';
$source = <<<'PHP'
<?php
declare(strict_types=1);
error_reporting(E_ALL);
require %s;
try {
    echo RiceMath\FluidParticles\FluidParticles::stokesDragCoefficient(0.5), "\n";
} catch (RiceMath\FluidParticles\FluidParticlesException $e) {
    echo "ERROR ", $e->kind->name, " ", $e->getMessage(), "\n";
}
PHP;
file_put_contents($program, sprintf($source, var_export(dirname(__DIR__) . '/src/autoload.php', true)));
[$code, $out] = run_php($program);
check($code === 0 && trim($out) === '48', "loader with the built library: $out");
[$code, $out] = run_php($program, ['RICEMATH_FLUID_PARTICLES_LIB' => '/nonexistent/libx.so']);
unlink($program);
check($code === 0 && str_starts_with($out, 'ERROR Load'), "loader error: $out");
$first = strpos($out, '/nonexistent/libx.so');
$second = strpos($out, '/php/lib/');
$third = strrpos($out, 'libricemath_fluid_particles_capi.so');
check($first !== false && $second !== false && $third !== false && $first < $second && $second < $third, "loader order in: $out");
echo "loader: order and error text agree\n";
