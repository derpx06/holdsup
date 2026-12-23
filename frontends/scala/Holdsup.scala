// The library that `*.proof.scala` files use: `Proofs`, `contract`, and the ranges for inputs.

package holdsup

import scala.collection.mutable

/** A range of values. `vir` is the range as in docs/VIR.md, and `decode` makes a value from its JSON, where numbers are text. */
final class Domain[T] private[holdsup] (private[holdsup] val vir: String, private[holdsup] val decode: Any => T):
  /** The same range with another type of value: `list(int(0, 9), 5).map(_.toArray)`. */
  def map[U](f: T => U): Domain[U] = Domain(vir, decode.andThen(f))

private def decodeList[T](j: Any) = j.asInstanceOf[List[T]]

/** Whole numbers from `min` to `max`, both included. */
def int(min: Int = Int.MinValue, max: Int = Int.MaxValue): Domain[Int] = Domain(s"""{"int_range":["$min","$max"]}""", _.toString.toInt)
def long(min: Long = Long.MinValue, max: Long = Long.MaxValue): Domain[Long] = Domain(s"""{"int_range":["$min","$max"]}""", _.toString.toLong)

/** Without a bound, there is none on that side. */
def bigInt(min: Option[BigInt] = None, max: Option[BigInt] = None): Domain[BigInt] =
  def end(e: Option[BigInt]) = e.fold("null")(n => s"\"$n\"")
  Domain(s"""{"int_range":[${end(min)},${end(max)}]}""", j => BigInt(j.toString))

/** Every Double, including NaN and infinities. */
def number(): Domain[Double] = Domain("""{"f64_any":true}""", decodeDouble)

/** Every finite Double from `min` to `max`. */
def number(min: Double, max: Double): Domain[Double] =
  def bits(x: Double) = f"\"0x${java.lang.Double.doubleToRawLongBits(x)}%016x\""
  Domain(s"""{"f64_range":[${bits(min)},${bits(max)}]}""", decodeDouble)

private def decodeDouble(j: Any): Double = j.toString.toDouble

def boolean(): Domain[Boolean] = Domain("""{"bool_any":true}""", _.asInstanceOf[Boolean])

/** One of these strings, enum cases or other values with a name. */
def oneOf[T](values: T*): Domain[T] =
  Domain(values.map(v => s"""[${quote(v.toString)},{"unit_any":true}]""").mkString("""{"union_of":[""", ",", "]}"), j => values.find(_.toString == j).get)

/** Lists with a length from `min` to `max`. */
def list[T](item: Domain[T], max: Int, min: Int = 0): Domain[List[T]] =
  Domain(s"""{"array_of":${item.vir},"min":$min,"max":$max}""", decodeList[Any](_).map(item.decode))

def tuple[A, B](a: Domain[A], b: Domain[B]): Domain[(A, B)] =
  Domain(s"""{"record_of":[["0",${a.vir}],["1",${b.vir}]]}""", j => { val l = decodeList[Any](j); (a.decode(l(0)), b.decode(l(1))) })

def tuple[A, B, C](a: Domain[A], b: Domain[B], c: Domain[C]): Domain[(A, B, C)] =
  Domain(s"""{"record_of":[["0",${a.vir}],["1",${b.vir}],["2",${c.vir}]]}""", j => {
    val l = decodeList[Any](j)
    (a.decode(l(0)), b.decode(l(1)), c.decode(l(2)))
  })

/** An object with fields. The block names them like a contract names its inputs, and ends with `make(Box(width(), height()))`. */
def record[T](block: Fields ?=> Make[T]): Domain[T] =
  val fields = Fields()
  val made = block(using fields)
  Domain(s"""{"record_of":${fields.vir}}""", j => { fields.fill(j.asInstanceOf[Map[String, Any]]); made.value() })

final class Make[T] private[holdsup] (private[holdsup] val value: () => T)

def make[T](value: => T): Make[T] = Make(() => value)

/** A value or None. */
def optional[T](item: Domain[T]): Domain[Option[T]] = Domain(s"""{"option_of":${item.vir}}""", Option(_).map(item.decode))

/** An input. Call it to get its value: `price()`. */
final class Input[T] private[holdsup] (name: String, domain: Domain[T]):
  private var value: Option[T] = None
  private[holdsup] def vir = s"[${quote(name)},${domain.vir}]"
  private[holdsup] def fill(json: Map[String, Any]): Unit = value = Some(domain.decode(json(name)))

  def apply(): T = value.getOrElse(throw IllegalStateException(s"`$name` can only be read inside `call`, `make` and rules"))

/** Names with their ranges. */
class Fields private[holdsup]:
  private[holdsup] val inputs = mutable.ArrayBuffer[Input[?]]()
  private[holdsup] def vir = inputs.map(_.vir).mkString("[", ",", "]")

  /** Always makes new values. */
  private[holdsup] def fill(json: Map[String, Any]): Unit = inputs.foreach(_.fill(json))

def input[T](name: String, domain: Domain[T])(using fields: Fields): Input[T] =
  val input = Input(name, domain)
  fields.inputs += input
  input

final class Contract private[holdsup] (private[holdsup] val label: String, private[holdsup] val at: StackTraceElement) extends Fields:
  private[holdsup] val requirements = mutable.LinkedHashMap[String, () => Boolean]()
  private[holdsup] val promises = mutable.LinkedHashMap[String, Any => Boolean]()
  private[holdsup] var failure: Option[() => Boolean] = None
  private[holdsup] var function: Option[() => Any] = None

/** What callers promise. Inputs that break it are not tried. */
def requires(name: String)(rule: => Boolean)(using c: Contract): Unit = c.requirements(name) = () => rule

/** The inputs for which the function may throw. */
def mayFail(rule: => Boolean)(using c: Contract): Unit = c.failure = Some(() => rule)

/** Runs the function under test. */
def call[R](function: => R)(using c: Contract): Call[R] =
  require(c.function.isEmpty, s"`${c.label}` has more than one `call`")
  c.function = Some(() => function)
  Call(c)

final class Call[R] private[holdsup] (c: Contract):
  /** What the function promises about its result. */
  def ensures(name: String)(rule: R => Boolean): Call[R] =
    c.promises(name) = r => rule(r.asInstanceOf[R])
    this

/** Holds the contracts of a file: `object DiscountProof extends Proofs`. */
trait Proofs:
  /** States what a function must do. `name` is what reports call it. */
  def contract(name: String)(block: Contract ?=> Unit): Unit =
    // Scala gives every object a `contract` of its own that only calls this one.
    val at = Throwable().getStackTrace.find(e => e.getMethodName != "contract" && Option(e.getFileName).exists(_.endsWith(".proof.scala"))).get
    val c = Contract(name, at)
    block(using c)
    require(c.function.isDefined, s"the contract for `$name` has no `call`")
    declared += c

private[holdsup] val declared = mutable.ArrayBuffer[Contract]()
