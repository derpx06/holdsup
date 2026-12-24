import scala.collection.mutable
import scala.sys.process.*

case class Box(width: Int, height: Int)

enum Payment:
  case Card, Cash

case class Order(
    n: Int, big: Long, huge: BigInt, x: Double, flag: Boolean, kind: Payment, xs: List[Double], pair: (Int, Boolean), note: Option[Int]
)

def applyDiscount(price: Int, off: Int): Int = math.max(0, price - off)

def half(x: Double): Double = x / 2

def kind(x: Double): String =
  if x.isNaN then "nan"
  else if x.isInfinite then "infinite"
  else if x == 0 && 1 / x < 0 then "minus zero"
  else "finite"

def following(n: BigInt): BigInt = n + 1

def total(xs: List[Int]): Int = xs.sum

def area(box: Box): Int = box.width * box.height

def greeting(name: Option[String]): String = name.fold("Hello")(n => s"Hello, $n")

/** Empties the list that it was given. */
def drain(xs: mutable.Buffer[Int]): Int =
  val n = xs.size
  xs.clear()
  n

def noisy(n: Int): Int =
  println("to standard output")
  System.out.println("{}")
  val shell = if scala.util.Properties.isWin then Seq("cmd", "/c") else Seq("sh", "-c")
  (shell :+ "echo from a child process").!
  if System.in.read() == -1 then n else -1

def divide(a: Int, b: Int): Int = a / b

def swap[A, B](pair: (A, B)): (B, A) = (pair._2, pair._1)

def spend(balance: Int, amount: Int): Int = balance - amount

def echo(v: Order): Order = v
