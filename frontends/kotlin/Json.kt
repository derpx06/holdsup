// Just enough JSON for the protocol.

package holdsup

import java.math.BigDecimal
import java.math.BigInteger

/** Reads one value. Numbers stay text, so that every range can read them exactly. */
internal class JsonReader(private val s: String) {
    private var at = 0

    private fun take(c: Char): Boolean {
        while (s[at].isWhitespace()) at++
        return (s[at] == c).also { if (it) at++ }
    }

    private fun need(c: Char) = check(take(c)) { "bad JSON at $at: `$c` is missing" }

    fun value(): Any? = when {
        take('"') -> string()
        take('{') -> LinkedHashMap<String, Any?>().also { out ->
            if (!take('}')) {
                do {
                    need('"')
                    val name = string()
                    need(':')
                    out[name] = value()
                } while (take(','))
                need('}')
            }
        }
        take('[') -> ArrayList<Any?>().also { out ->
            if (!take(']')) {
                do out += value() while (take(','))
                need(']')
            }
        }
        else -> {
            val start = at
            while (at < s.length && s[at] !in ",]}" && !s[at].isWhitespace()) at++
            when (val word = s.substring(start, at)) {
                "null" -> null
                "true" -> true
                "false" -> false
                else -> word.also { it.toDouble() }
            }
        }
    }

    private fun string() = buildString {
        while (s[at] != '"') {
            val c = s[at++]
            if (c != '\\') append(c)
            else when (val e = s[at++]) {
                'u' -> append(s.substring(at, at + 4).toInt(16).toChar()).also { at += 4 }
                'n' -> append('\n')
                't' -> append('\t')
                'r' -> append('\r')
                'b' -> append('\b')
                'f' -> append('\u000c')
                else -> append(e)
            }
        }
        at++
    }
}

internal fun quote(s: String) = buildString {
    append('"')
    // Halves of a character that belong to nothing have no place in UTF-8.
    for (c in s) if (c < ' ' || c == '"' || c == '\\' || c.isSurrogate() && !s.isPair(c)) append("\\u%04x".format(if (c.isSurrogate()) 0xfffd else c.code)) else append(c)
    append('"')
}

private fun String.isPair(c: Char) = toByteArray().decodeToString() == this && c.isSurrogate()

private val exact = BigInteger.TWO.pow(53)

private fun whole(n: BigInteger) = if (n.abs() <= exact) "$n" else "\"$n\""

/** Any value. What JSON can't hold is written as `toString` shows it. */
internal fun write(v: Any?, depth: Int = 0): String = when (v) {
    null, is Unit -> "null"
    is Boolean -> "$v"
    is Double, is Float -> (v as Number).toDouble().let {
        if (!it.isFinite()) "\"$it\"" else if (it == 0.0 && 1 / it < 0) "\"-0\"" else "$it"
    }
    is Byte, is Short, is Int, is Long, is BigInteger, is UByte, is UShort, is UInt, is ULong -> whole(BigInteger("$v"))
    is BigDecimal -> "$v"
    is Pair<*, *> -> write(v.toList(), depth)
    is Triple<*, *, *> -> write(v.toList(), depth)
    is Map<*, *> -> v.entries.joinToString(",", "{", "}") { quote("${it.key}") + ":" + write(it.value, depth + 1) }
    is Iterable<*> -> v.joinToString(",", "[", "]") { write(it, depth + 1) }
    is Array<*> -> write(v.asList(), depth)
    is IntArray -> write(v.asList(), depth)
    is LongArray -> write(v.asList(), depth)
    is DoubleArray -> write(v.asList(), depth)
    else -> {
        val type = v.javaClass
        val system = type.name.startsWith("java") || type.name.startsWith("kotlin.")
        // An object that contains itself would never end.
        if (system || type.isEnum || v is Enum<*> || depth > 32) quote("$v")
        else type.declaredFields.filter { !java.lang.reflect.Modifier.isStatic(it.modifiers) }.joinToString(",", "{", "}") {
            it.isAccessible = true
            quote(it.name) + ":" + write(it.get(v), depth + 1)
        }
    }
}
