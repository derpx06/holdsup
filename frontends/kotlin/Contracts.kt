package holdsup

import java.io.File
import java.io.IOException

/**
 * Checks the proof files in these files and folders, or in the whole project. It throws an AssertionError that says what is wrong with every
 * rule that doesn't pass. So a test only has to call it, for example with JUnit:
 *
 * ```
 * @Test
 * fun contracts() = checkContracts("src/test/kotlin")
 * ```
 *
 * It prints the names of the rules that passed. It doesn't return them: JUnit 5 leaves out a test that returns something.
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
fun checkContracts(vararg paths: String, accept: List<String> = listOf("TESTED")) {
    // Also printed, because nobody may read the exception of a task.
    fun fail(message: String): Nothing {
        System.err.println(message)
        throw AssertionError(message)
    }
    val set = System.getenv("HOLDSUP_BIN").orEmpty()
    val bin = if (File.separatorChar == '/') set.ifEmpty { "holdsup" } else windowsEngine(set, System.getenv("PATH").orEmpty(), ::fail)
    val command = listOf(bin, "check", "--json", "--language", "kotlin") + accept.flatMap { listOf("--accept", it) } +
        paths.map { if (it.startsWith("-")) "./$it" else it }
    val said = kotlin.io.path.createTempFile("holdsup").toFile()
    val (out, err) = try {
        val run = try {
            ProcessBuilder(command).redirectError(said).apply { environment().putIfAbsent("HOLDSUP_CLASSPATH", jars()) }.start()
        } catch (e: IOException) {
            fail("holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.\n${e.message}")
        }
        run.outputStream.close()
        val out = run.inputStream.readBytes().decodeToString()
        run.waitFor()
        out to said.readText().trim()
    } finally {
        said.delete()
    }
    val report = runCatching { JsonReader(out).value() }.getOrNull() as? Map<*, *> ?: fail("holdsup stopped without a result: $err")
    if (report["schema"] != "1") fail("this version of holdsup prints results that this package can't read")
    val errors = (report["errors"] as List<*>).map { (it as Map<*, *>).run { "${get("file")}:${get("line")}: ${get("message")}" } }
    if (errors.isNotEmpty()) fail(errors.joinToString("\n"))
    if ((report["left_out"] ?: "0") != "0") fail("holdsup left out ${report["left_out"]} proof files, so this would pass without them")
    val rules = (report["results"] as List<*>).map { it as Map<*, *> }
    if (rules.isEmpty()) fail("holdsup found no contracts")
    // What holdsup says about files that it didn't check.
    if (err.isNotEmpty()) System.err.println(err)
    val wrong = rules.filter { it["ok"] != true }
    if (wrong.isNotEmpty()) fail(wrong.joinToString("\n") { "${it["id"]}: ${it["message"]}" })
    for (rule in rules) println("passed: ${rule["id"]}")
}

/** The full path of the engine on Windows. A script would be run by cmd.exe, which also runs what comes after an `&` in a path. */
internal fun windowsEngine(set: String, path: String, fail: (String) -> Nothing): String {
    if (Regex("(?i)\\.(cmd|bat)[. ]*\\z").containsMatchIn(set)) fail("HOLDSUP_BIN has to be holdsup.exe itself, not a script")
    val name = set.ifEmpty { "holdsup" }
    val folders = if (name.any { it in "/\\:" }) listOf("") else path.split(';').filter { File(it).isAbsolute }.map { "$it/" }
    return folders.flatMap { listOf("$it$name", "$it$name.exe") }.find { it.endsWith(".exe", true) && File(it).isFile }?.let { File(it).absolutePath }
        ?: fail("holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.")
}

/** The jar files of these tests, without this library, which the engine brings along itself. */
private fun jars(): String {
    val own = File(JsonReader::class.java.protectionDomain.codeSource.location.toURI())
    return System.getProperty("java.class.path").split(File.pathSeparator).filter { it.endsWith(".jar") && File(it) != own }.joinToString(File.pathSeparator)
}
