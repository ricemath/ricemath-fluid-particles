<?php

declare(strict_types=1);

namespace RiceMath\FluidParticles;

/** The kind of an error, as the C library numbers it. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case OutOfRange = 2;
    case NoValue = 3;
    case NoConvergence = 4;
    case NullPointer = 5;
    case Panic = 6;
    case UnknownError = 7;
    case BadStdDev = 8;
    case BadCorrelation = 9;
    case Unavailable = 10;
    /** The library file could not be loaded. */
    case Load = 100;
}
