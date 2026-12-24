// Runs the real functions for holdsup. One JSON object per line each way; see protocol/PROTOCOL.md.
//
// The protocol goes through the files that HOLDSUP_REQUESTS and HOLDSUP_REPLIES name. Standard output is for what the code prints.

package holdsup

import java.io.File
import java.util.jar.JarFile

private lateinit var files: List<File>
private lateinit var root: File
private val contracts = LinkedHashMap<String, Contract>()

fun main(args: Array<String>) {
    root = File(args[0])
    files = args.drop(1).map(::File)
    val input = File(System.getenv("HOLDSUP_REQUESTS")).bufferedReader()
    val output = File(System.getenv("HOLDSUP_REPLIES")).outputStream()
    val broken = runCatching(::load).exceptionOrNull()?.let(::failure)
    for (line in input.lineSequence()) {
        val reply = try {
            val request = JsonReader(line).value() as Map<*, *>
            when {
                broken != null -> error(broken)
                request["op"] == "describe" -> describe()
                request["op"] == "call" -> contracts.getValue(request["contract"] as String).run(request["inputs"] as Map<*, *>)
                else -> error("unknown request ${request["op"]}")
            }
        } catch (e: Throwable) {
            """{"error":${quote(broken ?: failure(e))}}"""
        }
        output.write((reply + "\n").toByteArray())
    }
}

/** The top level of a file runs when its class is loaded. The compiler names it after the file. */
private fun load() {
    val jar = File(Contract::class.java.protectionDomain.codeSource.location.toURI())
    val names = JarFile(jar).use { j -> j.entries().asSequence().map { it.name }.filter { it.endsWith("_proofKt.class") }.toList() }
    names.forEach { Class.forName(it.removeSuffix(".class").replace('/', '.')) }
    for (c in declared.sortedWith(compareBy({ path(it) }, { it.at.lineNumber }))) {
        val id = "${path(c)}#${c.label}"
        contracts[generateSequence(1) { it + 1 }.map { if (it == 1) id else "$id.$it" }.first { it !in contracts }] = c
    }
}

private fun failure(e: Throwable): String = if (e is ExceptionInInitializerError && e.cause != null) failure(e.cause!!) else "$e"

/** Files in several packages can have the same name. */
private fun source(c: Contract): File {
    val start = Regex("""\s*package\s+${Regex.escape(c.at.className.substringBeforeLast('.', ""))}\s*;?\s*(//.*)?""")
    val named = files.filter { it.name == c.at.fileName }
    return named.singleOrNull() ?: named.firstOrNull { f -> f.readLines().any(start::matches) } ?: named.first()
}

private fun path(c: Contract) = source(c).relativeTo(root).invariantSeparatorsPath

private fun describe(): String {
    fun rules(c: Contract, names: Set<String>) = names.joinToString(",", "[", "]") { """{"name":${quote(it)},"text":${quote(text(c, quote(it)))}}""" }
    val all = contracts.map { (id, c) ->
        """{"id":${quote(id)},"label":${quote(c.label)},"file":${quote(path(c))},"line":${c.at.lineNumber},"inputs":${c.vir()},""" +
            """"requires":${rules(c, c.requires.keys)},"ensures":${rules(c, c.ensures.keys)},"may_fail":${c.mayFail?.let { quote(text(c, "mayFail")) }}}"""
    }
    return """{"protocol":1,"language":"kotlin","contracts":[${all.joinToString(",")}]}"""
}

/** The source of a rule, to show to people: what is between the braces after its name. */
private fun text(c: Contract, name: String): String {
    val code = source(c).readLines().drop(c.at.lineNumber - 1).joinToString(" ").substringAfter(name, "").substringAfter('{', "")
    var depth = 1
    val end = code.indexOfFirst { if (it == '{') depth++ else if (it == '}') depth--; depth == 0 }
    return if (end < 0) name else code.take(end).replace(Regex("\\s+"), " ").trim()
}

private fun Contract.run(json: Map<*, *>): String {
    // Fresh values each time, so that code which changes its inputs can't affect the rules.
    fun holds(rule: () -> Boolean) = try {
        set(json)
        rule()
    } catch (e: Throwable) {
        false
    }
    // First of all, and not where a failure counts as one of the code: an input that can't be made is an error.
    set(json)
    if (!requires.values.all(::holds)) return """{"allowed":false}"""
    set(json)
    val result = try {
        call!!()
    } catch (e: Throwable) {
        return """{"allowed":true,"threw":${quote("$e")},"may_fail":${mayFail?.let(::holds) ?: false}}"""
    }
    val returned = write(result)
    val rules = ensures.entries.joinToString(",") { (n, rule) -> "${quote(n)}:${holds { rule(result) }}" }
    return """{"allowed":true,"returned":$returned,"rules":{$rules}}"""
}
