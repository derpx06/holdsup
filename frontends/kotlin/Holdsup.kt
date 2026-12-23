// The library that `*.proof.kt` files use: `proofs`, `contract`, and the ranges for inputs.

package holdsup

import java.math.BigInteger
import kotlin.reflect.KProperty

/** A range of values. `vir` is the range as in docs/VIR.md, and `decode` makes a value from its JSON, where numbers are text. */
class Domain<T>(internal val vir: String, internal val decode: (Any?) -> T)

/** Whole numbers from `min` to `max`, both included. */
fun int(min: Int = Int.MIN_VALUE, max: Int = Int.MAX_VALUE) = Domain("""{"int_range":["$min","$max"]}""") { (it as String).toInt() }
fun long(min: Long = Long.MIN_VALUE, max: Long = Long.MAX_VALUE) = Domain("""{"int_range":["$min","$max"]}""") { (it as String).toLong() }

/** Without a bound, there is none on that side. */
fun bigInteger(min: BigInteger? = null, max: BigInteger? = null): Domain<BigInteger> {
    val (lo, hi) = listOf(min, max).map { if (it == null) "null" else "\"$it\"" }
    return Domain("""{"int_range":[$lo,$hi]}""") { (it as String).toBigInteger() }
}

/** Every Double, including NaN and infinities. */
fun number() = Domain("""{"f64_any":true}""", ::decodeDouble)

/** Every finite Double from `min` to `max`. */
fun number(min: Double, max: Double): Domain<Double> {
    val (lo, hi) = listOf(min, max).map { "%016x".format(it.toRawBits()) }
    return Domain("""{"f64_range":["0x$lo","0x$hi"]}""", ::decodeDouble)
}

private fun decodeDouble(j: Any?) = when (j) {
    "NaN" -> Double.NaN
    "Infinity" -> Double.POSITIVE_INFINITY
    "-Infinity" -> Double.NEGATIVE_INFINITY
    else -> (j as String).toDouble()
}

fun boolean() = Domain("""{"bool_any":true}""") { it as Boolean }

/** One of these strings, enum values or other values with a name. */
fun <T> oneOf(vararg values: T): Domain<T> =
    Domain(values.joinToString(",", """{"union_of":[""", "]}") { """[${quote("$it")},{"unit_any":true}]""" }) { j -> values.first { "$it" == j } }

/** Lists with a length from `min` to `max`. They are ArrayLists, so a function that wants a MutableList can have one. */
fun <T> list(item: Domain<T>, max: Int, min: Int = 0): Domain<MutableList<T>> =
    Domain("""{"array_of":${item.vir},"min":$min,"max":$max}""") { j -> (j as List<*>).mapTo(ArrayList(), item.decode) }

fun <A, B> tuple(a: Domain<A>, b: Domain<B>): Domain<Pair<A, B>> =
    Domain("""{"record_of":[["0",${a.vir}],["1",${b.vir}]]}""") { j -> (j as List<*>).let { Pair(a.decode(it[0]), b.decode(it[1])) } }

fun <A, B, C> tuple(a: Domain<A>, b: Domain<B>, c: Domain<C>): Domain<Triple<A, B, C>> =
    Domain("""{"record_of":[["0",${a.vir}],["1",${b.vir}],["2",${c.vir}]]}""") { j ->
        (j as List<*>).let { Triple(a.decode(it[0]), b.decode(it[1]), c.decode(it[2])) }
    }

/** An object with fields. The block declares them like a contract declares its inputs, and ends with `make { Box(width, height) }`. */
fun <T> record(block: Fields.() -> Record<T>): Domain<T> {
    val fields = Fields()
    val made = fields.block()
    return Domain("""{"record_of":${fields.vir()}}""") { j ->
        fields.set(j as Map<*, *>)
        made.make()
    }
}

class Record<T>(internal val make: () -> T)

/** A value or null. */
fun <T : Any> optional(item: Domain<T>): Domain<T?> = Domain("""{"option_of":${item.vir}}""") { if (it == null) null else item.decode(it) }

/** Lets `val price by int(0, 100)` declare a name with its range, and later read its value for the input at hand. */
open class Fields {
    private val ranges = LinkedHashMap<String, Domain<*>>()
    private var values: Map<String, Any?> = emptyMap()

    operator fun <T> Domain<T>.provideDelegate(self: Any?, property: KProperty<*>): Domain<T> {
        ranges[property.name] = this
        return this
    }

    @Suppress("UNCHECKED_CAST")
    operator fun <T> Domain<T>.getValue(self: Any?, property: KProperty<*>): T {
        check(property.name in values) { "`${property.name}` can only be read inside `call`, `requires`, `ensures`, `mayFail` and `make`" }
        return values[property.name] as T
    }

    fun <T> make(block: () -> T) = Record(block)

    internal fun vir() = ranges.entries.joinToString(",", "[", "]") { (n, d) -> "[${quote(n)},${d.vir}]" }

    /** Always makes new values. */
    internal fun set(json: Map<*, *>) {
        values = ranges.mapValues { (n, d) -> d.decode(json[n]) }
    }
}

class Contract internal constructor(internal val label: String, internal val at: StackTraceElement) : Fields() {
    internal val requires = LinkedHashMap<String, () -> Boolean>()
    internal val ensures = LinkedHashMap<String, (Any?) -> Boolean>()
    internal var mayFail: (() -> Boolean)? = null
    internal var call: (() -> Any?)? = null

    /** What callers promise. Inputs that break it are not tried. */
    fun requires(name: String, rule: () -> Boolean) {
        requires[name] = rule
    }

    /** The inputs for which the function may throw. */
    fun mayFail(rule: () -> Boolean) {
        mayFail = rule
    }

    /** Runs the function under test. */
    fun <R> call(function: () -> R): Call<R> {
        check(call == null) { "`$label` has more than one `call`" }
        call = function
        return Call()
    }

    inner class Call<R> internal constructor() {
        /** What the function promises about its result. */
        @Suppress("UNCHECKED_CAST")
        fun ensures(name: String, rule: (R) -> Boolean): Call<R> {
            ensures[name] = rule as (Any?) -> Boolean
            return this
        }
    }
}

class Proofs internal constructor() {
    /** States what a function must do. `name` is what reports call it. */
    fun contract(name: String, block: Contract.() -> Unit) {
        val at = Throwable().stackTrace.first { it.fileName.orEmpty().endsWith(".proof.kt") }
        val contract = Contract(name, at).apply(block)
        check(contract.call != null) { "the contract for `$name` has no `call`" }
        declared += contract
    }
}

internal val declared = ArrayList<Contract>()

/** Holds the contracts of a file: `val discount = proofs { contract("applyDiscount") { ... } }`. */
fun proofs(block: Proofs.() -> Unit) = Proofs().apply(block)
