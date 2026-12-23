package holdsup

import java.io.{File, IOException}
import java.net.URLClassLoader
import java.nio.charset.StandardCharsets.UTF_8
import java.nio.file.Files

/** One rule of a contract, already checked. */
final case class Rule(id: String, ok: Boolean, message: String):
  /** Fails if the rule does not hold, and says why. */
  def verify(): Unit = if !ok then throw AssertionError(message)

/** Checks the proof files in these files and folders, or in the whole project. With munit, each rule becomes a test of its own:
  *
  * {{{
  * class ContractsTest extends munit.FunSuite:
  *   for rule <- holdsup.checkContracts(Seq("src/test/scala")) do test(rule.id)(rule.verify())
  * }}}
  *
  * ScalaTest's AnyFunSuite works the same way, but refuses two rules with the same name.
  *
  * A test that passes is no proof. holdsup can only run Scala code on many inputs, which it calls TESTED. `accept` says which verdicts
  * besides PROVEN pass: BOUNDED, TESTED or UNKNOWN.
  *
  * It needs `scalac` and holdsup's engine, on PATH or where the environment variable HOLDSUP_BIN says. Paths start at the folder that sbt
  * runs in. The code can use the libraries that these tests can use, unless the environment variable HOLDSUP_CLASSPATH names other jar files.
  *
  * Use sbt's `test`, which in sbt 1 always runs everything. `testQuick`, and `test` in sbt 2, leave out what passed before, also when code
  * has changed that only the engine reads. Nothing here can prevent that. In sbt 2, use `testFull`.
  */
def checkContracts(paths: Seq[String] = Nil, accept: Seq[String] = Seq("TESTED")): Seq[Rule] =
  def fail(message: String) = throw AssertionError(message)
  val bin = sys.env.get("HOLDSUP_BIN").filter(_.nonEmpty).getOrElse("holdsup")
  val command = Seq(bin, "check", "--json", "--language", "scala") ++ accept.flatMap(Seq("--accept", _)) ++
    paths.map(p => if p.startsWith("-") then s"./$p" else p)
  val said = Files.createTempFile("holdsup", ".txt")
  val (out, err) =
    try
      val run =
        try
          val start = ProcessBuilder(command*).redirectError(said.toFile)
          start.environment.putIfAbsent("HOLDSUP_CLASSPATH", jars)
          start.start()
        catch case e: IOException => fail(s"holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.\n${e.getMessage}")
      run.getOutputStream.close()
      val out = String(run.getInputStream.readAllBytes(), UTF_8)
      run.waitFor()
      (out, String(Files.readAllBytes(said), UTF_8).trim)
    finally Files.delete(said)
  val report =
    try JsonReader(out).value().asInstanceOf[Map[String, Any]]
    catch case _: RuntimeException => fail(s"holdsup stopped without a result: $err")
  if report("schema") != "1" then fail("this version of holdsup prints results that this package can't read")
  def all(name: String) = report(name).asInstanceOf[List[Map[String, Any]]]
  val errors = all("errors").map(e => s"${e("file")}:${e("line")}: ${e("message")}")
  if errors.nonEmpty then fail(errors.mkString("\n"))
  if all("results").isEmpty then fail("holdsup found no contracts")
  all("results").map(r => Rule(s"${r("id")}", r("ok") == true, s"${r("message")}"))

/** The jar files of these tests, without this library, which the engine brings along itself. */
private def jars: String =
  // sbt runs tests inside itself, where `java.class.path` is only about sbt.
  val loaders = Iterator.iterate(classOf[Rule].getClassLoader)(_.getParent).takeWhile(_ != null)
  val loaded = loaders.collect { case l: URLClassLoader => l.getURLs.toSeq }.flatten.filter(_.getProtocol == "file").map(u => File(u.toURI)).toSeq
  val all = if loaded.nonEmpty then loaded else sys.props("java.class.path").split(File.pathSeparator).toSeq.map(File(_))
  val own = File(classOf[Rule].getProtectionDomain.getCodeSource.getLocation.toURI)
  all.filter(f => f.getName.endsWith(".jar") && f != own).mkString(File.pathSeparator)
