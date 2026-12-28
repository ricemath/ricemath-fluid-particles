// DO NOT EDIT: written by python3 -I tools/gen_kotlin.py from the Java sources.
// This file holds the names of the Java classes and the result type of the Kotlin package.

package com.ricemath.fluidparticles.kotlin

import com.ricemath.fluidparticles.FluidParticlesException as JavaException
import com.ricemath.fluidparticles.Measured as JavaMeasured
import com.ricemath.fluidparticles.MeasuredResult

/** A rejected call. Read `kind()` and `detail()` for the C error fields. */
typealias FluidParticlesException = JavaException

/** The error category of a [FluidParticlesException]. */
typealias ErrorKind = JavaException.Kind

/** An input with a value and a standard deviation. */
typealias Measured = JavaMeasured

/**
 * One warning of an uncertainty result.
 * @property kind the warning kind, such as `near_limit`
 * @property at the input or the seam that the warning names
 */
data class UncertainWarning(val kind: String, val at: String)

/**
 * The result of a call with a measured input.
 * @property name the output name
 * @property value the nominal value, NaN when the output is not available
 * @property stdDev the standard deviation, NaN when the output is not available
 * @property gradient the derivatives of the result with respect to the inputs
 * @property warnings the warnings of the result
 * @property reason why the output is not available, or null when it is available
 */
data class UncertainResult(
    val name: String,
    val value: Double,
    val stdDev: Double,
    val gradient: List<Double>,
    val warnings: List<UncertainWarning>,
    val reason: String?,
) {
    /** True when the output has a value. */
    val isAvailable: Boolean
        get() = reason == null
}

internal fun MeasuredResult.toKotlin(): UncertainResult =
    UncertainResult(
        name(),
        value(),
        stdDev(),
        gradient().toList(),
        warnings().map { UncertainWarning(it.kind(), it.where()) },
        reason(),
    )
