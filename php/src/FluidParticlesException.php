<?php

declare(strict_types=1);

namespace RiceMath\FluidParticles;

/** The one exception of this package. It has the fields of the C error detail. */
final class FluidParticlesException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly int $status,
        public readonly int $position,
        public readonly string $field,
        public readonly string $reason,
        public readonly int $set = 0,
        public readonly int $expected = 0,
        public readonly int $found = 0,
        public readonly int $index = 0,
        public readonly float $expectedValue = 0.0,
        public readonly float $foundValue = 0.0,
    ) {
        $where = $field === '' ? '' : " (input {$field})";
        parent::__construct("{$kind->name}{$where}: {$reason}");
    }

    /** Make an error for a bad argument that the wrapper finds before it calls C. */
    public static function invalid(string $field, string $reason): self
    {
        return new self(ErrorKind::InvalidInput, ErrorKind::InvalidInput->value, -1, $field, $reason);
    }
}
