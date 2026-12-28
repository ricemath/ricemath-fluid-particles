Imports System
Imports RiceMath.FluidParticles

Module Example
    Sub Main()
        Console.WriteLine(FluidParticles.StokesDragCoefficient(0.5))
        Try
            FluidParticles.StokesDragCoefficient(-1.0)
        Catch ex As FluidParticlesException
            Console.WriteLine("{0}: {1}", ex.Kind, ex.Field)
        End Try
        Dim result As MeasuredResult = FluidParticles.StokesDragCoefficient(New Measured(0.99, 0.01))
        Console.WriteLine(result)
        Console.WriteLine("{0} +/- {1}", result.Value, result.StdDev)
        For Each note As String In result.Warnings
            Console.WriteLine("Note: {0}", note)
        Next
    End Sub
End Module
