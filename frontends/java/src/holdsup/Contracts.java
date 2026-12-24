package holdsup;

import java.io.File;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.stream.Collectors;
import java.util.stream.Stream;

/**
 * Runs contracts as a test, for example with JUnit:
 *
 * <pre>
 * &#64;Test
 * void contracts() {
 *   Contracts.check("src/test/java");
 * }
 * </pre>
 *
 * It throws an {@link AssertionError} that says what is wrong with every rule that isn't proven. {@code accept} lets other verdicts
 * pass too. It needs holdsup's engine, on PATH or where the environment variable
 * HOLDSUP_BIN says.
 *
 * <p>Gradle does not run tests again when nothing changed that it knows of. It doesn't know about the engine, or about code and proofs
 * outside the source sets, and this class can't tell it. Switch that off: {@code tasks.test { outputs.upToDateWhen { false } }}, and
 * leave the build cache off for that task with {@code outputs.cacheIf { false }}. Maven always runs them.
 */
public final class Contracts {
  private Contracts() {}

  /** Checks the proof files in these files and folders, or in the whole project. Returns the names of all rules, for a test that shows them. */
  public static List<String> check(String... paths) {
    return check(List.of(paths));
  }

  /** The same, but rules also pass with these verdicts: BOUNDED, TESTED or UNKNOWN. None of them is a proof. */
  public static List<String> check(List<String> paths, String... accept) {
    String bin = System.getenv("HOLDSUP_BIN");
    // Windows gives the arguments for these to `cmd`, which reads them again: the folder `x&calc&y` would start a program. It ignores dots and spaces at
    // the end. Without a path or an ending, it only looks for `holdsup.exe`.
    if (bin != null && bin.matches("(?is).*\\.(cmd|bat)[. \"]*")) throw new AssertionError("HOLDSUP_BIN has to be holdsup.exe itself, not a script: " + bin);
    List<String> command = new ArrayList<>(List.of(bin == null || bin.isEmpty() ? "holdsup" : bin, "check", "--json", "--language", "java"));
    for (String a : accept) command.addAll(List.of("--accept", a));
    for (String p : paths) command.add(p.startsWith("-") ? "./" + p : p);
    String out, err;
    try {
      File said = File.createTempFile("holdsup", ".txt");
      try {
        Process run;
        try {
          ProcessBuilder start = new ProcessBuilder(command).redirectError(said);
          // The proof has to be about the classes that these tests run, and a jar can have others for each version of Java.
          start.environment().put("JAVA_HOME", System.getProperty("java.home"));
          start.environment().put("HOLDSUP_CLASSPATH", Stream.of("java.class.path", "jdk.module.path").flatMap(p -> Stream.of(System.getProperty(p, "").split(File.pathSeparator)))
              .filter(p -> !p.isEmpty()).map(p -> new File(p).getAbsolutePath()).collect(Collectors.joining(File.pathSeparator)));
          run = start.start();
        } catch (IOException e) {
          throw new AssertionError("holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.\n" + e.getMessage());
        }
        run.getOutputStream().close();
        out = new String(run.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
        err = new String(Files.readAllBytes(said.toPath()), StandardCharsets.UTF_8).trim();
      } finally {
        said.delete();
      }
    } catch (IOException e) {
      throw new AssertionError("can't run holdsup: " + e.getMessage(), e);
    }
    Object read;
    try {
      read = Json.read(out);
    } catch (RuntimeException e) {
      read = null;
    }
    if (!(read instanceof Map<?, ?> report)) throw new AssertionError("holdsup stopped without a result: " + err);
    if (!"1".equals(report.get("schema"))) throw new AssertionError("this version of holdsup prints results that this package can't read");
    List<String> errors = new ArrayList<>();
    for (Object o : (List<?>) report.get("errors")) {
      Map<?, ?> e = (Map<?, ?>) o;
      errors.add(e.get("file") + ":" + e.get("line") + ": " + e.get("message"));
    }
    List<String> rules = new ArrayList<>();
    for (Object o : (List<?>) report.get("results")) {
      Map<?, ?> r = (Map<?, ?>) o;
      rules.add((String) r.get("id"));
      if (!Boolean.TRUE.equals(r.get("ok"))) errors.add(r.get("id") + ": " + r.get("message"));
    }
    // Here and not when somebody looks at the result, because nobody has to.
    if (!errors.isEmpty()) throw new AssertionError(String.join("\n", errors));
    if (rules.isEmpty()) throw new AssertionError("holdsup found no contracts");
    return rules;
  }
}
