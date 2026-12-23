package holdsup

import java.io.File
import java.io.IOException

/** One rule of a contract, already checked. */
class Rule(val id: String, val ok: Boolean, val message: String) {
    /** Fails if the rule does not hold, and says why. */
    fun verify() {
        if (!ok) throw AssertionError(message)
    }
}

/**
 * Checks the proof files in these files and folders, or in the whole project. With JUnit 5, each rule becomes a test of its own:
 *
 * ```
 * @TestFactory
 * fun contracts() = checkContracts("src/test/kotlin").map { dynamicTest(it.id, it::verify) }
 * ```
 *
 * A test that passes is no proof. holdsup can only run Kotlin code on many inputs, which it calls TESTED. `accept` says which verdicts
 * besides PROVEN pass: BOUNDED, TESTED or UNKNOWN.
 *
 * It needs `kotlinc` and holdsup's engine, on PATH or where the environment variable HOLDSUP_BIN says. The code can use the libraries that
 * these tests can use, unless the environment variable HOLDSUP_CLASSPATH names other jar files.
 *
 * Gradle does not run tests again when nothing changed that it knows of. It doesn't know about the engine, or about code and proofs outside
 * the source sets, and this function can't tell it. Switch that off: `tasks.test { outputs.upToDateWhen { false } }`, and leave the build
 * cache off for that task with `outputs.cacheIf { false }`. Maven always runs them.
 */
fun checkContracts(vararg paths: String, accept: List<String> = listOf("TESTED")): List<Rule> {
    val bin = System.getenv("HOLDSUP_BIN").orEmpty().ifEmpty { "holdsup" }
    val command = listOf(bin, "check", "--json", "--language", "kotlin") + accept.flatMap { listOf("--accept", it) } +
        paths.map { if (it.startsWith("-")) "./$it" else it }
    val said = kotlin.io.path.createTempFile("holdsup").toFile()
    val (out, err) = try {
        val run = try {
            ProcessBuilder(command).redirectError(said).apply { environment().putIfAbsent("HOLDSUP_CLASSPATH", jars()) }.start()
        } catch (e: IOException) {
            throw AssertionError("holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.\n${e.message}")
        }
        run.outputStream.close()
        val out = run.inputStream.readBytes().decodeToString()
        run.waitFor()
        out to said.readText().trim()
    } finally {
        said.delete()
    }
    val report = runCatching { JsonReader(out).value() }.getOrNull() as? Map<*, *> ?: throw AssertionError("holdsup stopped without a result: $err")
    if (report["schema"] != "1") throw AssertionError("this version of holdsup prints results that this package can't read")
    val errors = (report["errors"] as List<*>).map { (it as Map<*, *>).run { "${get("file")}:${get("line")}: ${get("message")}" } }
    if (errors.isNotEmpty()) throw AssertionError(errors.joinToString("\n"))
    val rules = (report["results"] as List<*>).map { (it as Map<*, *>).run { Rule(get("id") as String, get("ok") == true, get("message") as String) } }
    if (rules.isEmpty()) throw AssertionError("holdsup found no contracts")
    return rules
}

/** The jar files of these tests, without this library, which the engine brings along itself. */
private fun jars(): String {
    val own = File(Rule::class.java.protectionDomain.codeSource.location.toURI())
    return System.getProperty("java.class.path").split(File.pathSeparator).filter { it.endsWith(".jar") && File(it) != own }.joinToString(File.pathSeparator)
}
