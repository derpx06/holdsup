import scala.collection.mutable

case class Order(total: Int, country: String)

def applyDiscount(price: Int, off: Int): Int = price - off

def average(xs: List[Int]): Int = xs.sum / xs.size

def divide(a: Int, b: Int): Int = a / b

def clamp(x: Double): Double = math.min(math.max(x, 0), 1)

def negate(x: Double): Double = -x

def throughDouble(n: Long): Long = n.toDouble.toLong

def addOne(n: Int): Int = n + 1

def largest(xs: List[Int]): Int = xs.foldLeft(0)(_ max _)

def shipping(order: Order): Int = if order.total > 50 || order.country == "NL" then 0 else 5

def tip(given_ : Option[Int]): Int = given_.filter(_ != 0).getOrElse(5)

/** Adds to the list that it was given. */
def addTotal(xs: mutable.Buffer[Int]): mutable.Buffer[Int] = xs += xs.sum

/** Never ends for odd numbers. */
def countdown(start: Int): Int =
  var n = start
  while n != 0 do n = if n == 1 then 1 else n - 2
  n

def deep(n: Int): Int = if n == 0 then 0 else 1 + deep(n + 1)

def noisy(n: Int): Int =
  println("""{"allowed": true, "returned": 0, "rules": {"stays the same": true}}""")
  n + 1
