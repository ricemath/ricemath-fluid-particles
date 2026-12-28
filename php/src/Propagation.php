<?php

declare(strict_types=1);

namespace RiceMath\FluidParticles;

/** A propagated result: value, standard deviation, note, and the gradient when asked for. */
final readonly class Propagation
{
    /** @param list<float>|null $gradient */
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
        public string $noteText,
        public ?array $gradient,
    ) {
    }
}
