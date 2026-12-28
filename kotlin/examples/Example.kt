import com.ricemath.fluidparticles.kotlin.FluidParticlesException
import com.ricemath.fluidparticles.kotlin.Measured
import com.ricemath.fluidparticles.kotlin.stokesDragCoefficient

/** Run a plain call, a failed call and a call with a measured input. */
fun main() {
    println(stokesDragCoefficient(re = 0.5))
    try {
        stokesDragCoefficient(re = -1.0)
    } catch (error: FluidParticlesException) {
        println("${error.kind()}: ${error.detail().field()}")
    }
    val result = stokesDragCoefficient(re = Measured(0.5, 0.05))
    println("${result.value} +/- ${result.stdDev}, warnings: ${result.warnings}")
}
