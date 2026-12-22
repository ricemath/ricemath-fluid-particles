import com.ricemath.fluidparticles.FluidParticles;
import com.ricemath.fluidparticles.FluidParticlesException;

/** A complete library call and a recoverable input error. */
public final class Example {
    private Example() {}

    /** Run the example.
     * @param args unused
     */
    public static void main(String[] args) {
        System.out.println(FluidParticles.stokesDragCoefficient(0.5));
        try {
            FluidParticles.stokesDragCoefficient(-1.0);
        } catch (FluidParticlesException error) {
            System.out.println(error.kind() + ": " + error.detail().field());
        }
    }
}
