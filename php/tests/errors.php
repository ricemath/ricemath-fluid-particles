<?php

declare(strict_types=1);

// Given bad input, when a call fails, then the exception has the C error detail.
require __DIR__ . '/lib.php';

use RiceMath\FluidParticles\ErrorKind;
use RiceMath\FluidParticles\FluidParticles as F;
use RiceMath\FluidParticles\FluidParticlesException;
use RiceMath\FluidParticles\Measured;

try {
    F::stokesDragCoefficient(-1.0);
    check(false, 'missing invalid-input error');
} catch (FluidParticlesException $error) {
    check($error->kind === ErrorKind::InvalidInput && $error->position === 0, 'kind and position');
    check($error->field === 're' && $error->reason !== '', 'field and reason');
    check(str_contains($error->getMessage(), $error->reason), 'message has the reason');
    check($error->set === 0 && $error->expected === 0 && $error->found === 0, 'numeric details');
}
try {
    F::stokesDragCoefficientF32(2.0);
    check(false, 'missing range error');
} catch (FluidParticlesException $error) {
    check($error->kind === ErrorKind::OutOfRange, 'range kind');
}
check(F::stokesDragCoefficient(0.5) === 48.0, 'the process works after an error');
check(F::errorKind(257) === ErrorKind::InvalidInput->value && F::errorKindName(257) === 'invalid_input', 'status utilities');
try {
    F::stokesDragCoefficientMeasured(new Measured(0.5, -1.0));
    check(false, 'missing bad std_dev error');
} catch (FluidParticlesException $error) {
    check($error->kind === ErrorKind::BadStdDev, 'bad std_dev kind');
}
try {
    F::stokesDragCoefficientPropagate([0.5, 1.0], [0.01, 0.01]);
    check(false, 'missing arity error');
} catch (FluidParticlesException $error) {
    check($error->kind === ErrorKind::InvalidInput && $error->field === 'values', 'arity error');
}
$marker = new RuntimeException('callback marker');
try {
    F::terminalReynoldsNumber(static fn(float $re): float => throw $marker, 1.0, 1.0);
    check(false, 'callback exception swallowed');
} catch (RuntimeException $error) {
    check($error === $marker, 'callback exception identity');
}
try {
    F::terminalReynoldsNumber(static fn(float $re): float => INF, 1.0, 1.0);
    check(false, 'non-finite callback accepted');
} catch (FluidParticlesException $error) {
    check($error->kind === ErrorKind::NoValue, 'non-finite callback kind');
}
$value = F::terminalReynoldsNumber(static fn(float $re): float => 24 / $re, 1.0, 1.0);
check(abs($value - 1.0 / 18) < 1e-14, 'successful callback');
$result = F::stokesDragCoefficientMeasured(new Measured(0.5, 0.01));
check($result->value === 48.0 && abs($result->stdDev - 0.96) < 1e-12 && $result->note === 0, 'measured result');
echo "errors: complete details and continued execution\n";
