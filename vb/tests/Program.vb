Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports RiceMath.FluidParticles

' Console test program in Visual Basic: no test package is needed. It returns a non-zero exit code on a failure.
' Usage: dotnet run -- <fixture_results.tsv> <uncertain_reference.tsv>
' Set RICEMATH_FLUID_PARTICLES_LIB to the full path of the C library.
Module Checks

    Private failures As Integer

    Function Main(args As String()) As Integer
        Dim root As String = FindRoot()
        Dim replay As String = If(args.Length > 0, args(0), Path.Combine(root, "target/vb/fixture_results.tsv"))
        Dim reference As String = If(args.Length > 1, args(1), Path.Combine(root, "tests/data/uncertain_reference.tsv"))
        Run("numbers only", Sub() NumbersOnly(replay))
        Run("Single", Sub() SingleForm(replay))
        Run("array", Sub() ArrayForm(reference))
        Run("record and measured number", Sub() MeasuredForm(reference))
        Run("rejected input", AddressOf Rejected)
        Run("rejected rows of the replay data", Sub() RejectedRows(replay))
        Run("page names", Sub() PageNames(root))
        Console.WriteLine(If(failures = 0, "all Visual Basic checks passed", failures & " Visual Basic checks failed"))
        Return If(failures = 0, 0, 1)
    End Function

    Private Sub Run(name As String, body As Action)
        Try
            body()
            Console.WriteLine("ok: " & name)
        Catch ex As Exception
            failures += 1
            Console.Error.WriteLine("FAIL: " & name & ": " & ex.ToString())
        End Try
    End Sub

    Private Sub Check(condition As Boolean, message As String)
        If Not condition Then
            Throw New InvalidOperationException(message)
        End If
    End Sub

    Private Function FindRoot() As String
        Dim dir As DirectoryInfo = New DirectoryInfo(AppContext.BaseDirectory)
        While dir IsNot Nothing AndAlso Not File.Exists(Path.Combine(dir.FullName, "capi/include/ricemath_fluidparticles.h"))
            dir = dir.Parent
        End While
        If dir Is Nothing Then
            Throw New InvalidOperationException("repository root not found")
        End If
        Return dir.FullName
    End Function

    Private Function Bits(text As String) As Double
        Return BitConverter.Int64BitsToDouble(Long.Parse(text, NumberStyles.HexNumber, CultureInfo.InvariantCulture))
    End Function

    Private Function Rows(tsv As String, precision As String, name As String) As List(Of String())
        Dim found As New List(Of String())
        For Each line As String In File.ReadLines(tsv)
            If line.StartsWith("R" & vbTab, StringComparison.Ordinal) Then
                Dim cell As String() = line.Split(ControlChars.Tab)
                If cell(1) = precision AndAlso cell(2) = name Then
                    found.Add(cell)
                End If
            End If
        Next
        Return found
    End Function

    Private Function Inputs(cell As String()) As Double()
        Return cell(4).Split(","c).Select(Function(h) Bits(h)).ToArray()
    End Function

    ' Given the reference rows of a function with Double arguments, when Visual Basic calls it, then the result has the same bits.
    Private Sub NumbersOnly(tsv As String)
        Dim count As Integer = 0
        For Each cell As String() In Rows(tsv, "f64", "particle_reynolds_number")
            If Integer.Parse(cell(5), CultureInfo.InvariantCulture) <> 0 Then
                Continue For
            End If
            Dim x As Double() = Inputs(cell)
            Dim got As Double = FluidParticles.ParticleReynoldsNumber(x(0), x(1), x(2), x(3))
            Check(BitConverter.DoubleToInt64Bits(got) = BitConverter.DoubleToInt64Bits(Bits(cell(6))), "bits differ: " & String.Join(",", cell))
            count += 1
        Next
        Check(count > 0, "no reference rows")
    End Sub

    ' Given the reference rows of a function with Single arguments, when Visual Basic calls it, then the result is the same Single.
    Private Sub SingleForm(tsv As String)
        Dim count As Integer = 0
        For Each cell As String() In Rows(tsv, "f32", "stokes_drag_coefficient")
            If Integer.Parse(cell(5), CultureInfo.InvariantCulture) <> 0 Then
                Continue For
            End If
            Dim re As Single = CSng(Inputs(cell)(0))
            Dim got As Single = FluidParticles.StokesDragCoefficient(re)
            Check(BitConverter.DoubleToInt64Bits(CDbl(got)) = BitConverter.DoubleToInt64Bits(Bits(cell(6))), "bits differ: " & String.Join(",", cell))
            count += 1
        Next
        Check(count > 0, "no reference rows")
        Check(FluidParticles.StokesDragCoefficient(0.5F) = 48.0F, "Single value")
    End Sub

    Private Function Numbers(text As String) As Double()
        Return text.Split(","c).Select(Function(t) Double.Parse(t, CultureInfo.InvariantCulture)).ToArray()
    End Function

    Private Sub Near(got As Double, want As Double, what As String)
        Check(Math.Abs(got - want) <= 0.000000001 * Math.Abs(want) + 1.0E-300, what & ": got " & got & ", want " & want)
    End Sub

    Private Function ReferenceRows(path As String, suffix As String) As List(Of String())
        Dim found As New List(Of String())
        For Each line As String In File.ReadLines(path)
            If Not line.StartsWith("#", StringComparison.Ordinal) Then
                Dim cell As String() = line.Split(ControlChars.Tab)
                If cell(0).EndsWith(suffix, StringComparison.Ordinal) Then
                    found.Add(cell)
                End If
            End If
        Next
        Return found
    End Function

    ' Given the reference table, when Visual Basic gives arrays to a Propagate method, then Value, StdDev and Gradient agree at the C# tolerance.
    Private Sub ArrayForm(path As String)
        Dim count As Integer = 0
        For Each cell As String() In ReferenceRows(path, "particle_reynolds_number_propagate")
            If cell(0) <> "particle_reynolds_number_propagate" Then
                Continue For
            End If
            Dim result As MeasuredResult = FluidParticles.ParticleReynoldsNumberPropagate(Numbers(cell(1)), Numbers(cell(2)), Nothing)
            Near(result.Value, Double.Parse(cell(3), CultureInfo.InvariantCulture), "value")
            Near(result.StdDev, Double.Parse(cell(5), CultureInfo.InvariantCulture), "std dev")
            Dim gradient As Double() = Numbers(cell(4))
            Check(result.Gradient.Count = gradient.Length, "gradient length")
            For i As Integer = 0 To gradient.Length - 1
                Near(result.Gradient(i), gradient(i), "gradient " & i)
            Next
            count += 1
        Next
        Check(count > 0, "no reference rows")
    End Sub

    ' Given the reference table, when Visual Basic calls a method with Measured values, then the result agrees at the C# tolerance and has the bits of the plain call.
    Private Sub MeasuredForm(path As String)
        Dim count As Integer = 0
        For Each cell As String() In ReferenceRows(path, "particle_reynolds_number_u")
            Dim v As Double() = Numbers(cell(1))
            Dim s As Double() = Numbers(cell(2))
            Dim result As MeasuredResult = FluidParticles.ParticleReynoldsNumber(
                New Measured(v(0), s(0)), New Measured(v(1), s(1)), New Measured(v(2), s(2)), New Measured(v(3), s(3)))
            Near(result.Value, Double.Parse(cell(3), CultureInfo.InvariantCulture), "value")
            Near(result.StdDev, Double.Parse(cell(5), CultureInfo.InvariantCulture), "std dev")
            Dim plain As Double = FluidParticles.ParticleReynoldsNumber(v(0), v(1), v(2), v(3))
            Check(BitConverter.DoubleToInt64Bits(plain) = BitConverter.DoubleToInt64Bits(result.Value), "value bits differ from the plain call")
            count += 1
        Next
        Check(count > 0, "no reference rows")
        Dim near1 As MeasuredResult = FluidParticles.StokesDragCoefficient(New Measured(0.99, 0.01))
        Check(near1.Warnings.Count = 1 AndAlso near1.Warnings(0) = "near_limit at re", "near_limit warning")
        Dim record As Measured = Measured.Exact(0.5)
        Check(record.StdDev = 0.0 AndAlso record.Value = 0.5, "Measured record")
    End Sub

    ' Given an input that the library rejects, when Visual Basic calls the function, then the exception has the kind and the field.
    Private Sub Rejected()
        Dim caught As FluidParticlesException = Nothing
        Try
            FluidParticles.ParticleReynoldsNumber(Double.NaN, 0.001, 1000.0, 0.001)
        Catch ex As FluidParticlesException
            caught = ex
        End Try
        Check(caught IsNot Nothing, "no exception")
        Check(caught.Kind = ErrorKind.InvalidInput, "kind " & caught.Kind.ToString())
        Check(caught.Field = "velocity", "field " & caught.Field)
        Check(caught.Position.HasValue AndAlso caught.Position.Value = 0, "position")
        Dim bad As FluidParticlesException = Nothing
        Try
            Dim unused As Measured = New Measured(0.5, -1.0)
        Catch ex As FluidParticlesException
            bad = ex
        End Try
        Check(bad IsNot Nothing AndAlso bad.Kind = ErrorKind.BadStdDev AndAlso bad.Field = "std_dev", "bad std dev")
    End Sub

    ' Given the rejected rows of the reference data, when Visual Basic calls the function, then kind, position and field agree.
    Private Sub RejectedRows(tsv As String)
        Dim count As Integer = 0
        For Each cell As String() In Rows(tsv, "f64", "particle_reynolds_number")
            Dim status As Integer = Integer.Parse(cell(5), CultureInfo.InvariantCulture)
            If status = 0 Then
                Continue For
            End If
            Dim x As Double() = Inputs(cell)
            Dim caught As FluidParticlesException = Nothing
            Try
                FluidParticles.ParticleReynoldsNumber(x(0), x(1), x(2), x(3))
            Catch ex As FluidParticlesException
                caught = ex
            End Try
            Check(caught IsNot Nothing, "no exception: " & String.Join(",", cell))
            Check(CInt(caught.Kind) = (status And 255), "kind")
            Dim position As Integer = (status >> 8) - 1
            Check(If(caught.Position.HasValue, caught.Position.Value, -1) = position, "position")
            Check(caught.Field = If(cell(7) = "-", String.Empty, cell(7)), "field")
            count += 1
        Next
        Check(count > 0, "no rejected rows")
    End Sub

    ' Given the page vb/README.md, when it is read, then each function name of a ### line exists in the assembly.
    Private Sub PageNames(root As String)
        Dim text As String = File.ReadAllText(Path.Combine(root, "vb/README.md"))
        Dim type As Type = GetType(FluidParticles)
        Dim count As Integer = 0
        For Each line As String In text.Split(ControlChars.Lf)
            If line.StartsWith("### ", StringComparison.Ordinal) Then
                Dim name As String = line.Substring(4).Replace("`", "").Trim()
                Check(type.GetMethods(BindingFlags.Public Or BindingFlags.Static).Any(Function(m) m.Name = name), "no method " & name)
                count += 1
            End If
        Next
        Check(count >= 80, "function sections " & count)
        For Each part As String In New String() {"## Install", "## Complete example", "Output:", "## Errors", "## Release notes"}
            Check(text.Contains(part), "page lacks " & part)
        Next
        Check(Not text.Contains("<!-- package: in preparation -->"), "preparation line")
    End Sub

End Module
