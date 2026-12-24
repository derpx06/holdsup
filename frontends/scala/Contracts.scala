package holdsup

import java.io.{File, IOException}
import java.net.URLClassLoader
import java.nio.charset.StandardCharsets.UTF_8
import java.nio.file.Files

/** One rule of a contract, already checked. */
final case class Rule(id: String, ok: Boolean, message: String):
  /** Fails if the rule does not hold, and says why. */
  def verify(): Unit = if !ok then throw AssertionError(message)

/** Checks the proof files in these files and folders, or in the whole project. It throws an AssertionError that says what is wrong with
  * every rule that doesn't pass. So a test only has to call it, for example with munit or ScalaTest's AnyFunSuite:
  *
  * {{{
  * class ContractsTest extends munit.FunSuite:
  *   test("contracts")(holdsup.checkContracts(Seq("src/test/scala")))
  * }}}
  *
  * With JUnit 5, write `@Test def contracts(): Unit = ...`. It doesn't run a test that returns something.
  *
  * It returns the rules, for a test of its own for each: `for rule <- holdsup.checkContracts() do test(rule.id)(rule.verify())`.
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
  // Also printed, because nobody may read the exception of a task.
  def fail(message: String): Nothing =
    System.err.println(message)
    throw AssertionError(message)
  val set = sys.env.getOrElse("HOLDSUP_BIN", "")
  val bin =
    if File.separatorChar == '\\' then windowsEngine(set, Option(System.getenv("PATH")).getOrElse(""), fail) // Windows may call it Path.
    else if set.isEmpty then "holdsup"
    else set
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
  val left = report.getOrElse("left_out", "0")
  if left != "0" then fail(s"holdsup left out $left proof files, so this would pass without them")
  if all("results").isEmpty then fail("holdsup found no contracts")
  val rules = all("results").map(r => Rule(s"${r("id")}", r("ok") == true, s"${r("message")}"))
  // What holdsup says about files that it didn't check.
  if err.nonEmpty then System.err.println(err)
  // Here and not when somebody looks at the result, because nobody has to.
  val wrong = rules.filter(!_.ok)
  if wrong.nonEmpty then fail(wrong.map(r => s"${r.id}: ${r.message}").mkString("\n"))
  rules

/** The full path of the engine on Windows. A script would be run by cmd.exe, which also runs what comes after an `&` in a path. */
private[holdsup] def windowsEngine(set: String, path: String, fail: String => Nothing): String =
  if set.matches("(?is).*\\.(cmd|bat)[. ]*") then fail("HOLDSUP_BIN has to be holdsup.exe itself, not a script")
  val name = if set.isEmpty then "holdsup" else set
  val folders = if name.exists("/\\:".contains(_)) then Seq("") else path.split(';').toSeq.filter(File(_).isAbsolute).map(_ + "/")
  folders
    .flatMap(f => Seq(s"$f$name", s"$f$name.exe"))
    .find(f => f.toLowerCase.endsWith(".exe") && File(f).isFile)
    .fold(fail("holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is."))(File(_).getAbsolutePath)

/** The jar files of these tests, without this library, which the engine brings along itself. */
private def jars: String =
  // sbt runs tests inside itself, where `java.class.path` is only about sbt.
  val loaders = Iterator.iterate(classOf[Rule].getClassLoader)(_.getParent).takeWhile(_ != null)
  val loaded = loaders.collect { case l: URLClassLoader => l.getURLs.toSeq }.flatten.filter(_.getProtocol == "file").map(u => File(u.toURI)).toSeq
  val all = if loaded.nonEmpty then loaded else sys.props("java.class.path").split(File.pathSeparator).toSeq.map(File(_))
  val own = File(classOf[Rule].getProtectionDomain.getCodeSource.getLocation.toURI)
  all.filter(f => f.getName.endsWith(".jar") && f != own).mkString(File.pathSeparator)
