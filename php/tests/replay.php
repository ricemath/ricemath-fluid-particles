<?php

declare(strict_types=1);

// Given the reference rows, when PHP replays them, then bits, statuses and fields agree.
require __DIR__ . '/lib.php';

use RiceMath\FluidParticles\FluidParticles as F;
use RiceMath\FluidParticles\FluidParticlesException;
use RiceMath\FluidParticles\Measured;

function hex_to_float(string $hex): float
{
    return unpack('E', pack('H*', str_pad($hex, 16, '0', STR_PAD_LEFT)))[1];
}

function float_to_hex(float $value): string
{
    return bin2hex(pack('E', $value));
}

function same_bits(float $got, string $want): bool
{
    $want = strtolower(str_pad($want, 16, '0', STR_PAD_LEFT));
    return float_to_hex($got) === $want || (is_nan($got) && is_nan(hex_to_float($want)));
}

/** @param list<float> $inputs */
function call(string $name, bool $single, array $inputs): float
{
    $method = camel($name) . ($single ? 'F32' : '');
    $callback = $name === 'terminal_velocity' || $name === 'terminal_reynolds_number';
    $args = [];
    if ($callback) {
        $law = (int) $inputs[0];
        $shape = $inputs[1];
        $drag = $single ? 'dragCoefficientF32' : 'dragCoefficient';
        $args[] = static fn(float $re): float => F::$drag($law, $shape, $re);
        $inputs = array_slice($inputs, 2);
    }
    foreach ($inputs as $i => $value) {
        $int = $i === 0 && !$callback && ($name === 'drag_coefficient' || $name === 'settling_velocity');
        $args[] = $int ? (int) $value : $value;
    }
    return F::$method(...$args);
}

function replay_plain(string $file): array
{
    $seen = [];
    $count = 0;
    $end = -1;
    foreach (file($file, FILE_IGNORE_NEW_LINES) ?: [] as $line) {
        check($end < 0, 'record after END');
        if (str_starts_with($line, 'END ')) {
            $end = (int) substr($line, 4);
            continue;
        }
        $row = explode("\t", $line);
        check(count($row) === 8 && $row[0] === 'R' && in_array($row[1], ['f32', 'f64'], true), "invalid row: $line");
        $inputs = array_map('hex_to_float', explode(',', $row[4]));
        $status = (int) $row[5];
        try {
            $value = call($row[2], $row[1] === 'f32', $inputs);
            check($status === 0, "missing error: $line");
            check(same_bits($value, $row[6]), "result bits: $line");
        } catch (FluidParticlesException $error) {
            check($error->status === $status, "error code: $line got {$error->getMessage()}");
            check($error->field === ($row[7] === '-' ? '' : $row[7]), "error field: $line");
        }
        $count++;
        $seen[$row[2]] = true;
    }
    check($count === $end && $count > 0, 'incomplete reference replay');
    return $seen;
}

/** @return array<string, true> */
function replay_uncertain(string $file): array
{
    $seen = [];
    foreach (file($file, FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) ?: [] as $line) {
        if (str_starts_with($line, '#')) {
            continue;
        }
        [$name, $values, $stds, $value, $gradient, $out] = explode("\t", $line);
        $values = array_map('floatval', explode(',', $values));
        $stds = array_map('floatval', explode(',', $stds));
        if (str_ends_with($name, '_propagate')) {
            $base = substr($name, 0, -10);
            $got = F::{camel($base) . 'Propagate'}($values, $stds, null, true);
            $want = array_map('floatval', explode(',', $gradient));
            check($got->gradient !== null && count($got->gradient) === count($want), "gradient size: $name");
            foreach ($want as $i => $w) {
                check(near($got->gradient[$i], $w), "gradient $i: $line");
            }
        } else {
            $base = substr($name, 0, -2);
            $inputs = [];
            foreach ($values as $i => $v) {
                $inputs[] = new Measured($v, $stds[$i]);
            }
            $got = F::{camel($base) . 'Measured'}(...$inputs);
        }
        check(near($got->value, (float) $value) && near($got->stdDev, (float) $out), "value or std_dev: $line");
        $seen[$base] = true;
    }
    return $seen;
}

function near(float $got, float $want): bool
{
    return abs($got - $want) <= 1e-9 * max(abs($want), 1e-300) + 1e-300;
}

$plain = replay_plain($argv[1] ?? '');
echo 'replay: ', count($plain), " functions, identical bits and error fields (double and float)\n";
$uncertain = replay_uncertain(root() . '/tests/data/uncertain_reference.tsv');
echo 'replay: ', count($uncertain), " uncertain functions agree at relative 1e-9\n";
$replayed = $plain + $uncertain;
foreach (array_unique(array_map('base_name', header_functions())) as $base) {
    if (!isset($replayed[$base])) {
        echo "no replay data: $base (no row in the reference data)\n";
    }
}
