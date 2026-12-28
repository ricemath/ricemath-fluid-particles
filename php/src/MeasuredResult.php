<?php

declare(strict_types=1);

namespace RiceMath\FluidParticles;

/** A result with its standard deviation and its note (0 means no note). */
final readonly class MeasuredResult
{
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
        public string $noteText,
    ) {
    }
}
