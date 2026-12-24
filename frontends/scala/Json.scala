// Just enough JSON for the protocol.

package holdsup

/** Reads one value. Numbers stay text, so that every range can read them exactly. */
private[holdsup] final class JsonReader(s: String):
  private var at = 0

  private def take(c: Char): Boolean =
    while s(at).isWhitespace do at += 1
    val found = s(at) == c
    if found then at += 1
    found

  private def need(c: Char): Unit = require(take(c), s"bad JSON at $at: `$c` is missing")

  private def items[T](end: Char)(item: => T): List[T] =
    if take(end) then Nil
    else
      val out = List.newBuilder[T] += item
      while take(',') do out += item
      need(end)
      out.result()

  def value(): Any =
    if take('"') then string()
    else if take('{') then items('}') { need('"'); val name = string(); need(':'); name -> value() }.toMap
    else if take('[') then items(']')(value())
    else
      val start = at
      while at < s.length && !",]}".contains(s(at)) && !s(at).isWhitespace do at += 1
      s.substring(start, at) match
        case "null" => null
        case "true" => true
        case "false" => false
        case number => number.toDouble; number

  private def string(): String =
    val out = StringBuilder()
    while s(at) != '"' do
      at += 1
      if s(at - 1) != '\\' then out += s(at - 1)
      else
        at += 1
        s(at - 1) match
          case 'u' => out += Integer.parseInt(s.substring(at, at + 4), 16).toChar; at += 4
          case 'n' => out += '\n'
          case 't' => out += '\t'
          case 'r' => out += '\r'
          case 'b' => out += '\b'
          case 'f' => out += '\f'
          case c => out += c
    at += 1
    out.result()

private[holdsup] def quote(s: String): String =
  s.flatMap(c => if c < ' ' || c == '"' || c == '\\' then f"\\u${c.toInt}%04x" else c.toString).mkString("\"", "", "\"")

private val exact = BigInt(1) << 53

/** Any value. What JSON can't hold is written as `toString` shows it. */
private[holdsup] def write(v: Any, depth: Int = 0): String =
  def pairs(ps: Iterator[(Any, Any)]) = ps.map((k, x) => s"${quote(s"$k")}:${write(x, depth + 1)}").mkString("{", ",", "}")
  v match
    case null | () | None => "null"
    // An object that contains itself would never end.
    case _ if depth > 32 => quote(s"$v")
    case Some(x) => write(x, depth)
    case b: Boolean => s"$b"
    case x: Float => write(x.toDouble)
    case x: Double => if x.isNaN || x.isInfinite then s"\"$x\"" else if x == 0 && 1 / x < 0 then "\"-0\"" else s"$x"
    case _: Byte | _: Short | _: Int | _: Long | _: BigInt | _: java.math.BigInteger =>
      if BigInt(s"$v").abs <= exact then s"$v" else s"\"$v\""
    case m: scala.collection.Map[?, ?] => pairs(m.iterator)
    case xs: Array[?] => write(xs.toList, depth)
    // Not the ones that may never end, such as LazyList.
    case xs: (scala.collection.StrictOptimizedIterableOps[?, ?, ?] | scala.collection.immutable.Range) =>
      xs.asInstanceOf[Iterable[Any]].iterator.map(write(_, depth + 1)).mkString("[", ",", "]")
    case p: Product if p.getClass.getName.startsWith("scala.Tuple") => write(p.productIterator.toList, depth)
    case p: Product if p.productArity > 0 => pairs(p.productElementNames.zip(p.productIterator))
    case _ => quote(s"$v")
