// Runs the real functions for holdsup. One JSON object per line each way; see protocol/PROTOCOL.md.
//
// The protocol goes through the files that HOLDSUP_REQUESTS and HOLDSUP_REPLIES name. Standard output is for what the code prints.

package holdsup

import java.io.File
import java.nio.file.{Files, Path}
import java.util.jar.JarFile
import scala.collection.mutable
import scala.io.Source
import scala.jdk.CollectionConverters.*

/** Arguments: the project and the proof files. */
@main def runner(root: String, files: String*): Unit =
  val run = Answers(Path.of(root), files.map(Path.of(_)))
  val output = java.io.FileOutputStream(sys.env("HOLDSUP_REPLIES"))
  val broken = try { run.load(); None } catch case e: Throwable => Some(failure(e))
  for line <- Source.fromFile(sys.env("HOLDSUP_REQUESTS"), "UTF-8").getLines() do
    val reply =
      try broken.fold(run.answer(JsonReader(line).value().asInstanceOf[Map[String, Any]]))(error)
      catch case e: Throwable => error(failure(e))
    output.write((reply + "\n").getBytes("UTF-8"))

private def error(message: String) = s"""{"error":${quote(message)}}"""

private def failure(e: Throwable): String = e match
  case e: ExceptionInInitializerError if e.getCause != null => failure(e.getCause)
  case _ => s"$e"

// Not `Runner`: `runner` above makes a class as well, and Windows and Macs take both names for the same file.
private final class Answers(root: Path, files: Seq[Path]):
  private val contracts = mutable.LinkedHashMap[String, Contract]()

  /** The contracts in an object are declared when it is made. */
  def load(): Unit =
    val jar = JarFile(File(classOf[Proofs].getProtectionDomain.getCodeSource.getLocation.toURI))
    val names = jar.entries.asScala.map(_.getName).filter(_.endsWith("$.class")).toList
    for name <- names do
      val found = Class.forName(name.stripSuffix(".class").replace('/', '.'), false, getClass.getClassLoader)
      if classOf[Proofs].isAssignableFrom(found) then found.getField("MODULE$").get(null)
    for c <- declared.sortBy(c => (path(c), c.at.getLineNumber)) do
      val id = s"${path(c)}#${c.label}"
      contracts(Iterator.from(1).map(n => if n == 1 then id else s"$id.$n").find(!contracts.contains(_)).get) = c

  def answer(request: Map[String, Any]): String = request("op") match
    case "describe" => describe()
    case "call" => call(contracts(request("contract").toString), request("inputs").asInstanceOf[Map[String, Any]])
    case op => error(s"unknown request $op")

  /** Files in several packages can have the same name. */
  private def source(c: Contract): Path =
    val start = ("""\s*package\s+""" + java.util.regex.Pattern.quote(c.at.getClassName.split('.').init.mkString(".")) + """\s*:?\s*(//.*)?""").r
    files.filter(_.getFileName.toString == c.at.getFileName) match
      case Seq(one) => one
      case named => named.find(Files.readAllLines(_).asScala.exists(start.matches)).getOrElse(named.head)
  private def path(c: Contract) = root.relativize(source(c)).toString.replace(File.separatorChar, '/')

  private def describe(): String =
    val all = for (id, c) <- contracts yield
      def rules(names: Iterable[String]) =
        names.map(n => s"""{"name":${quote(n)},"text":${quote(text(c, s"\"$n\")"))}}""").mkString("[", ",", "]")
      s"""{"id":${quote(id)},"label":${quote(c.label)},"file":${quote(path(c))},"line":${c.at.getLineNumber},"inputs":${c.vir},""" +
        s""""requires":${rules(c.requirements.keys)},"ensures":${rules(c.promises.keys)},""" +
        s""""may_fail":${c.failure.fold("null")(_ => quote(text(c, "mayFail")))}}"""
    s"""{"protocol":1,"language":"scala","contracts":${all.mkString("[", ",", "]")}}"""

  /** The source of a rule, to show to people: what is between the brackets after its name. */
  private def text(c: Contract, name: String): String =
    val code = Files.readAllLines(source(c)).asScala.drop(c.at.getLineNumber - 1).mkString(" ")
    val rest = code.drop(code.indexOf(name) + name.length).dropWhile(!"({".contains(_)).drop(1)
    val depths = rest.scanLeft(1)((depth, ch) => if "([{".contains(ch) then depth + 1 else if ")]}".contains(ch) then depth - 1 else depth)
    rest.take(depths.indexOf(0) - 1).split("\\s+").mkString(" ").trim

  private def call(c: Contract, json: Map[String, Any]): String =
    // Fresh values each time, so that code which changes its inputs can't affect the rules.
    def holds(rule: () => Boolean) = try { c.fill(json); rule() } catch case _: Throwable => false
    // First of all, and not where a failure counts as one of the code: an input that can't be made is an error.
    c.fill(json)
    if !c.requirements.values.forall(holds) then """{"allowed":false}"""
    else
      c.fill(json)
      (try Right(c.function.get()) catch case e: Throwable => Left(e)) match
        case Left(e) => s"""{"allowed":true,"threw":${quote(s"$e")},"may_fail":${c.failure.exists(holds)}}"""
        case Right(result) =>
          val returned = write(result)
          val rules = c.promises.map((n, rule) => s"${quote(n)}:${holds(() => rule(result))}")
          s"""{"allowed":true,"returned":$returned,"rules":${rules.mkString("{", ",", "}")}}"""
