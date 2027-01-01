package com.ricemath.fluidparticles.kotlin

import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import java.nio.file.Files
import java.nio.file.Path

private val FUNCTIONS: Class<*> = Class.forName("com.ricemath.fluidparticles.kotlin.Functions")
private val DECLARATION = Regex("""(?m)^(?:int32_t\s+|const char \*)rm_fluidparticles_(\w+)\(([^)]*)\)\s*;""")

private fun check(condition: Boolean, message: String) {
    if (!condition) throw AssertionError(message)
}

private fun camel(name: String): String {
    val parts = name.split('_')
    return parts[0] + parts.drop(1).joinToString("") { it.replaceFirstChar(Char::uppercaseChar) }
}

private fun headerText(): String =
    listOf("capi/include/ricemath_fluidparticles.h", "capi/include/ricemath_fluid_particles_uncertain.h")
        .joinToString("\n") { Files.readString(Path.of(it)) }

private fun declarations(): List<Pair<String, String>> =
    DECLARATION.findAll(headerText()).map { it.groupValues[1] to it.groupValues[2] }.toList()

private fun notHere(): Map<String, String> =
    Files.readAllLines(Path.of("kotlin/not-in-this-package.tsv")).filter { it.isNotBlank() }
        .associate { it.substringBefore('\t') to it.substringAfter('\t') }

private fun javaTypes(params: String, name: String): List<Class<*>>? {
    val types = ArrayList<Class<*>>()
    for (raw in params.split(',')) {
        val part = raw.trim()
        if (part == "void" || part.isEmpty() || "*out" in part || "*detail" in part || "*ctx" in part) continue
        when {
            part.startsWith("size_t") -> check("basset_history_force" in name, "unexpected array length in $name")
            part.startsWith("const double *") -> types.add(DoubleArray::class.java)
            part.startsWith("const float *") -> types.add(FloatArray::class.java)
            part.startsWith("int32_t") -> types.add(Int::class.javaPrimitiveType!!)
            part.startsWith("double") -> types.add(Double::class.javaPrimitiveType!!)
            part.startsWith("float") -> types.add(Float::class.javaPrimitiveType!!)
            part.startsWith("rm_fluidparticles_drag_fn") -> types.add(Function1::class.java)
            else -> return null.also { println("unrecognized C input in $name: $part") }
        }
    }
    return types
}

private fun wrapperFor(name: String, params: String): Method? {
    val propagate = name.endsWith("_propagate")
    val base = name.removeSuffix("_f32").removeSuffix("_propagate")
    val types = if (propagate) {
        listOf(DoubleArray::class.java, DoubleArray::class.java, Array<DoubleArray>::class.java)
    } else {
        javaTypes(params, name) ?: return null
    }
    val wanted = if (propagate) camel(base) + "Propagate" else camel(base)
    for (candidate in listOf(wanted, wanted + "F32")) {
        val found = FUNCTIONS.methods.firstOrNull {
            it.name == candidate && it.parameterTypes.toList() == types
        }
        if (found != null) return found
    }
    return null
}

// Given the C headers, when read now, then each function has a Kotlin call or a line of the reason file.
fun coverage() {
    val found = declarations()
    check(found.isNotEmpty(), "no function name in the C headers")
    val reasons = notHere()
    val missing = found.filter { (name, params) -> name !in reasons && wrapperFor(name, params) == null }
        .map { it.first }
    check(missing.isEmpty(), "no Kotlin call and no line in kotlin/not-in-this-package.tsv for: $missing")
    val unknown = reasons.keys.filter { key -> found.none { it.first == key } }
    check(unknown.isEmpty(), "kotlin/not-in-this-package.tsv names no C function: $unknown")
    println("coverage: ${found.size - reasons.size} C functions have a Kotlin call, ${reasons.size} have a reason")
}

private fun hexInput(bits: String): Double = Double.fromBits(bits.toULong(16).toLong())

private fun replayCall(name: String, single: Boolean, inputs: DoubleArray): Double {
    val callback = name == "terminal_velocity" || name == "terminal_reynolds_number"
    val types = ArrayList<Class<*>>()
    val values = ArrayList<Any>()
    var start = 0
    if (callback) {
        val law = inputs[0].toInt()
        if (single) {
            val shape = inputs[1].toFloat()
            values.add({ re: Float -> dragCoefficient(law, shape, re) })
        } else {
            val shape = inputs[1]
            values.add({ re: Double -> dragCoefficient(law, shape, re) })
        }
        types.add(Function1::class.java)
        start = 2
    }
    for (i in start until inputs.size) {
        val integer = i == 0 && (name == "drag_coefficient" || name == "settling_velocity")
        when {
            integer -> { values.add(inputs[i].toInt()); types.add(Int::class.javaPrimitiveType!!) }
            single -> { values.add(inputs[i].toFloat()); types.add(Float::class.javaPrimitiveType!!) }
            else -> { values.add(inputs[i]); types.add(Double::class.javaPrimitiveType!!) }
        }
    }
    val wanted = camel(name) + if (callback && single) "F32" else ""
    val method = FUNCTIONS.getMethod(wanted, *types.toTypedArray())
    try {
        return (method.invoke(null, *values.toTypedArray()) as Number).toDouble()
    } catch (failure: InvocationTargetException) {
        throw failure.cause ?: failure
    }
}

private fun noReplayData(seen: Set<String>) {
    val reasons = notHere()
    for ((name, _) in declarations()) {
        if (name in reasons || name.endsWith("_propagate")) continue
        val key = if (name.endsWith("_f32")) "f32:" + name.removeSuffix("_f32") else "f64:$name"
        if (key !in seen) println("no replay data: $name (the replay data has no row for it)")
    }
}

// Given the replay data of the Java tests, when replayed, then bits, statuses and fields agree.
fun replay(file: Path) {
    var count = 0
    var end = -1
    val seen = HashSet<String>()
    for (line in Files.readAllLines(file)) {
        check(end < 0, "record after END")
        if (line.startsWith("END ")) { end = line.substring(4).toInt(); continue }
        val row = line.split('\t')
        check(row.size == 8 && row[0] == "R", "invalid reference row")
        val single = row[1] == "f32"
        check(single || row[1] == "f64", "unknown precision")
        val inputs = row[4].split(',').map(::hexInput).toDoubleArray()
        val status = row[5].toInt()
        try {
            val value = replayCall(row[2], single, inputs)
            check(status == 0, "missing error: $line")
            check(value.toRawBits() == row[6].toULong(16).toLong(), "result bits: $line")
        } catch (error: FluidParticlesException) {
            check(error.detail().code() == status, "error code: $line got $error")
            check(error.detail().field() == (if (row[7] == "-") "" else row[7]), "error field: $line")
        }
        count++
        seen.add(row[1] + ":" + row[2])
    }
    check(count > 0 && count == end, "incomplete reference replay")
    seen.addAll(motionReplay())
    noReplayData(seen)
    println("replay: $count rows, identical bits and error fields, in double and float")
}

// Given generated x34 rows, when the new array wrappers run, then both precisions match.
private fun motionReplay(): Set<String> {
    var histories = 0
    var paths = 0
    val seen = HashSet<String>()
    for (line in Files.readAllLines(Path.of("tests/data/x34.tsv"))) {
        val row = line.split('\t')
        if (row[0] !in listOf("basset", "path")) continue
        val a = row[1].split(',').map(String::toDouble).toDoubleArray()
        val f = a.map(Double::toFloat).toFloatArray()
        val want = row.drop(2).map(String::toDouble)
        val name: String
        val wide: DoubleArray
        val small: FloatArray
        if (row[0] == "basset") {
            name = "basset_history_force"
            wide = doubleArrayOf(bassetHistoryForce(a.copyOfRange(4, a.size), a[0], a[1], a[2], a[3]))
            small = floatArrayOf(bassetHistoryForce(f.copyOfRange(4, f.size), f[0], f[1], f[2], f[3]))
            histories++
        } else {
            name = "particle_trajectory_step"
            var state = DoubleArray(4)
            var narrow = FloatArray(4)
            repeat(2000) {
                state = particleTrajectoryStep({ r: Double -> schillerNaumannDragCoefficient(r) },
                    state, a[0], a[1], a[2], a[3], a[4], doubleArrayOf(a[5], a[6]), a[7] / 2000)
                narrow = particleTrajectoryStep({ r: Float -> schillerNaumannDragCoefficient(r) },
                    narrow, f[0], f[1], f[2], f[3], f[4], floatArrayOf(f[5], f[6]), f[7] / 2000)
            }
            wide = state
            small = narrow
            paths++
        }
        for (i in want.indices) {
            val scale = maxOf(kotlin.math.abs(want[i]), 1e-12)
            check(kotlin.math.abs(wide[i] - want[i]) <= (if (row[0] == "basset") 1e-13 else 1e-8) * scale,
                "motion double: $line")
            check(kotlin.math.abs(small[i].toDouble() - want[i]) <= (if (row[0] == "basset") 3e-5 else 2e-3) * scale,
                "motion float: $line")
        }
        seen.addAll(listOf("f64:$name", "f32:$name"))
    }
    check(histories == 3 && paths == 2, "motion replay inventory")
    println("motion: $histories histories, $paths trajectories, both precisions")
    return seen
}

private inline fun <reified T : Throwable> expectFailure(label: String, action: () -> Unit): T {
    try {
        action()
    } catch (error: Throwable) {
        check(error is T, "$label: wrong exception $error")
        return error as T
    }
    throw AssertionError("$label: no exception")
}

// Given rejected inputs and callbacks, when called, then the error text and the fields are complete.
fun errors() {
    val rejected = expectFailure<FluidParticlesException>("invalid input") { stokesDragCoefficient(re = -1.0) }
    check(rejected.kind() == ErrorKind.INVALID_INPUT && rejected.detail().field() == "re", "invalid input fields")
    expectFailure<FluidParticlesException>("bad standard deviation") { Measured(1.0, -1.0) }
    val boom = IllegalStateException("boom")
    val same = expectFailure<IllegalStateException>("callback") {
        terminalReynoldsNumber({ _: Double -> throw boom }, 1.0, 1.0)
    }
    check(same === boom, "the callback exception is not the same")
    val measured = stokesDragCoefficient(re = Measured(0.5, 0.0))
    check(measured.isAvailable && measured.value == 48.0 && measured.gradient.size == 1, "measured result fields")
    check(errorKind(0) == ErrorKind.OK && version().isNotEmpty(), "plain calls")
    check(
        stokesDragCoefficient(re = 0.5f) == stokesDragCoefficient(re = 0.5).toFloat(),
        "float and double agree for the Stokes law",
    )
    println("errors: error kinds, fields, callback exceptions and result fields")
}

// Given the user page, when read, then it has no preparation line and names each function.
fun page() {
    val text = Files.readString(Path.of("kotlin/README.md"))
    check("<!-- package: in preparation -->" !in text, "the page says that the package is in preparation")
    val block = Regex("```kotlin\\n(.*?)```", RegexOption.DOT_MATCHES_ALL).find(text)
    check(block != null && block.groupValues[1] == Files.readString(Path.of("kotlin/examples/Example.kt")), "example differs")
    check(Regex("Output:\\s*```text\\n(.*?)```", RegexOption.DOT_MATCHES_ALL).find(text) != null, "output missing")
    val names = FUNCTIONS.methods.filter { it.declaringClass == FUNCTIONS && !it.isSynthetic }
        .map { it.name.removeSuffix("F32") }.toSortedSet()
    check(names.size > 50, "too few Kotlin functions")
    for (name in names) {
        check(name.endsWith("Propagate") || "### `$name`" in text, "undocumented function: $name")
        check("| `$name` |" in text, "function without a table line: $name")
    }
    for (name in notHere().keys) {
        check(name !in text.lines().map { it.trim() }.filter { it.startsWith("### ") }, "section for a missing function: $name")
    }
    check("## Errors" in text && "## Release notes" in text && "<!-- user-page -->" in text, "page sections missing")
    println("page: ${names.size} functions in the text and the table, the example is the example file")
}

/** Run the test that the first argument names: coverage, replay, errors or page. */
fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay(Path.of(args.getOrNull(1) ?: throw AssertionError("replay needs a data file")))
        "errors" -> errors()
        "page" -> page()
        else -> throw AssertionError("test name: coverage, replay, errors or page")
    }
}
