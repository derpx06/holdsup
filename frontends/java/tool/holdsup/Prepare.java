package holdsup;

import com.sun.source.tree.*;
import com.sun.source.util.*;
import java.io.File;
import java.io.StringWriter;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.lang.reflect.Parameter;
import java.net.URL;
import java.net.URLClassLoader;
import java.nio.file.*;
import java.util.*;
import java.util.stream.Stream;
import javax.tools.*;

/** Compiles one proof file and the code it uses, writes the entry points for JBMC, and prints what the contracts say as JSON. */
final class Prepare {
  static final class Wrong extends Exception {
    final long line;
    Wrong(long line, String message) { super(message); this.line = line; }
  }

  static final class Found {
    String className, method;
    long line;
    final List<String[]> requires = new ArrayList<>(), ensures = new ArrayList<>();
  }

  static final JavaCompiler JAVAC = ToolProvider.getSystemJavaCompiler();
  static Path proof, out;
  static Project project;
  static final List<String> classpath = new ArrayList<>(), sourcepath = new ArrayList<>();

  /** Arguments: the proof file, the output folder, the folder with holdsup's own classes, and the one with the sources for JBMC. */
  public static void main(String[] args) throws Exception {
    proof = Path.of(args[0]);
    out = Path.of(args[1]);
    try {
      // The library for tests fills this in. If two classes on it have one name, this could look at the wrong one.
      String tests = System.getenv().getOrDefault("HOLDSUP_CLASSPATH", "");
      System.out.println(run(args[2], args[3], Stream.of(tests.split(File.pathSeparator)).filter(p -> !p.isEmpty()).toList()));
    } catch (Wrong e) {
      System.out.println("{\"line\":" + e.line + ",\"error\":" + Json.text(e.getMessage()) + "}");
    }
  }

  static String run(String lib, String prover, List<String> tests) throws Exception {
    String text = Files.readString(proof);
    options(text);
    List<Found> found = new ArrayList<>();
    String[] pkg = {""};
    String numbered = number(text, found, pkg);
    if (found.isEmpty()) throw new Wrong(1, "it has no method with @Contract");
    Path root = proof.toAbsolutePath().getParent();
    for (String p : pkg[0].isEmpty() ? new String[0] : pkg[0].split("\\.")) {
      if (!root.getFileName().toString().equals(p)) throw new Wrong(1, "it says `package " + pkg[0] + "`, but its folder doesn't");
      root = root.getParent();
    }
    // What the proof file names comes after that, as in the class path of the tests.
    if (inSet(root)) {
      Path main = main(root);
      if (Files.isDirectory(main) && !main.equals(root)) sourcepath.add(0, main.toString());
    }
    sourcepath.add(0, root.toString());
    // javac would look in other folders, and say nothing about it.
    for (List<String> l : List.of(sourcepath, classpath))
      for (String p : l)
        if (p.contains(File.pathSeparator))
          throw new Wrong(1, "the path `" + p + "` has a `" + File.pathSeparator + "` in it. Java takes that for the end of one path and the start of the next, so it would look in the wrong folders. Rename the folder");

    Path copy = out.resolve("proof").resolve(pkg[0].replace('.', '/')).resolve(proof.getFileName());
    Files.createDirectories(copy.getParent());
    Files.writeString(copy, numbered);
    Path classes = out.resolve("classes");
    // If the library in there is another version, it's still this one that the prover gets.
    List<String> cp = new ArrayList<>(List.of(lib));
    cp.addAll(tests);
    cp.addAll(classpath);
    Set<Path> units = new LinkedHashSet<>(List.of(copy));
    Set<String> contracts = new HashSet<>();
    for (Found f : found) contracts.add(f.className.replace('.', '/').replaceFirst("(?<=[^/])\\$.*", ""));
    project = new Project(proof, sourcepath, classpath, tests, contracts);
    String log;
    do {
      clear(classes);
      log = compile(classes, cp, String.join(File.pathSeparator, sourcepath), units.toArray(new Path[0]));
    } while (units.addAll(project.gather(classes, log)));
    cp = List.of(classes.toString(), lib);

    StringBuilder harness = new StringBuilder(pkg[0].isEmpty() ? "" : "package " + pkg[0] + ";\n").append("final class HoldsupHarness {\n");
    StringBuilder json = new StringBuilder("{\"contracts\":[");
    int rules = 0;
    Set<String> names = new HashSet<>();
    try (URLClassLoader loader = new URLClassLoader(new URL[] {classes.toUri().toURL()}, Prepare.class.getClassLoader())) {
      for (int i = 0; i < found.size(); i++) {
        Found f = found.get(i);
        if (!names.add(f.method)) throw new Wrong(f.line, "two contracts are called `" + f.method + "`");
        Method m = null;
        for (Method x : Class.forName(f.className, false, loader).getDeclaredMethods())
          if (x.getName().equals(f.method) && x.isAnnotationPresent(Contract.class)) m = x;
        if (m == null) throw new Wrong(f.line, "the annotation `Contract` of `" + f.method + "` is not the one from holdsup. Write the full name of the other one, and import `holdsup.Contract`");
        if (!Modifier.isStatic(m.getModifiers()) || Modifier.isPrivate(m.getModifiers()) || m.getReturnType() != void.class)
          throw new Wrong(f.line, "the contract `" + f.method + "` must be a static void method that is not private");
        Contract c = m.getAnnotation(Contract.class);
        json.append(i > 0 ? "," : "").append("{\"label\":").append(Json.text(f.method)).append(",\"class\":").append(Json.text(f.className))
            .append(",\"descriptor\":").append(Json.text(java.lang.invoke.MethodType.methodType(void.class, m.getParameterTypes()).toMethodDescriptorString()))
            .append(",\"harness\":").append(Json.text((pkg[0].isEmpty() ? "" : pkg[0] + ".") + "HoldsupHarness")).append(",\"entry\":\"c" + i + "\"")
            .append(",\"line\":").append(f.line).append(",\"unroll\":").append(c.unroll()).append(",\"seconds\":").append(c.seconds()).append(",\"inputs\":[");
        harness.append("  static void c").append(i).append("() throws Throwable {\n");
        List<String> call = new ArrayList<>();
        for (Parameter p : m.getParameters()) {
          json.append(call.isEmpty() ? "" : ",").append("[").append(Json.text(p.getName())).append(",").append(input(f, p, call.size(), harness)).append("]");
          call.add("x" + call.size());
        }
        harness.append("    ").append(f.className.replace('$', '.')).append(".").append(f.method).append("(").append(String.join(", ", call)).append(");\n");
        for (int k = 0; k < f.ensures.size(); k++) harness.append("    holdsup.Rules.skip").append(k).append("(holdsup.Rules.done").append(k).append(");\n");
        // Mentions every mark, because JBMC doesn't accept a question about code that it hasn't loaded.
        harness.append("  }\n  static void search").append(i).append("() throws Throwable {\n    if (holdsup.Rules.never) holdsup.Marks.all();\n    c").append(i).append("();\n  }\n");
        json.append("],\"requires\":").append(pairs(f.requires)).append(",\"ensures\":").append(pairs(f.ensures)).append("}");
        rules = Math.max(rules, f.ensures.size());
      }
    }
    Path h = out.resolve("harness-source/HoldsupHarness.java"), r = out.resolve("harness-source/Rules.java");
    Files.createDirectories(h.getParent());
    Files.writeString(h, harness.append("}\n"));
    Files.writeString(r, rules(rules));
    Places places = new Places();
    places.copy(classes, out.resolve("steps"), false, true);
    places.copy(classes, out.resolve("run"), true, false);
    int same = places.found.size();
    places.copy(classes, out.resolve("places"), true, true);
    if (places.found.size() != same) throw new Wrong(1, "the code that it uses has a class that is too large for holdsup");
    Path marks = out.resolve("harness-source/Marks.java");
    Files.writeString(marks, places.marks());
    Path harnesses = Files.createDirectories(out.resolve("harness"));
    javac(List.of("-source", "17", "-target", "17", "--patch-module", "java.base=" + prover, "-g", "-proc:none", "-nowarn", "-d", harnesses.toString()), Path.of(prover, "java/lang/Math.java"), Path.of(prover, "java/util/Arrays.java"), Path.of(prover, "holdsup/Exact.java"));
    compile(harnesses, cp, "", h, r, marks, Path.of(prover, "holdsup/Holdsup.java"), Path.of(prover, "org/cprover/CProver.java"));
    json.append("],\"places\":[");
    json.append(String.join(",", places.found.stream().map(p -> "[" + Json.text(p[0]) + "," + Json.text(p[1]) + "," + Json.text(p[2]) + "," + p[3] + "]").toList()));
    json.append("],\"added\":[");
    json.append(String.join(",", places.passedOn.stream().map(p -> "[" + String.join(",", p.stream().map(Json::text).toList()) + "]").toList()));
    json.append("],\"compiled\":[");
    json.append(String.join(",", project.compiled.stream().map(Json::text).toList()));
    json.append("],\"sources\":[");
    json.append(String.join(",", sourcepath.stream().map(Json::text).toList()));
    return json.append("],\"guessed\":").append(project.guessed).append(",\"java\":").append(Runtime.version().feature()).append("}").toString();
  }

  /** Whether this is a folder like `src/test/java` or `src/integrationTest/java`, as Maven and Gradle have them. Never as text: Windows writes `src\test\java`. */
  static boolean inSet(Path root) { return root.endsWith("java") && root.getNameCount() > 2 && root.getParent().getParent().endsWith("src"); }

  /** The code that the tests in such a folder are about. */
  static Path main(Path root) { return root.getParent().resolveSibling("main").resolve("java"); }

  static void clear(Path folder) throws Exception {
    if (Files.isDirectory(folder))
      try (var all = Files.walk(folder)) {
        for (Path p : all.sorted(Comparator.reverseOrder()).toList()) Files.delete(p);
      }
    Files.createDirectories(folder);
  }

  /** `// holdsup: -cp lib/x.jar -sourcepath ../main` */
  static void options(String text) throws Exception {
    for (String l : text.split("\n")) {
      if (!l.trim().startsWith("// holdsup:")) continue;
      String[] w = l.trim().substring(11).trim().split("\\s+");
      for (int i = 0; i < w.length; i += 2) {
        List<String> to = w[i].equals("-cp") ? classpath : w[i].equals("-sourcepath") ? sourcepath : null;
        if (to == null || i + 1 == w.length) throw new Wrong(1, "the holdsup comment can have `-cp PATH` and `-sourcepath PATH`");
        Path p = proof.toAbsolutePath().getParent().resolve(w[i + 1]).normalize();
        if (!Files.exists(p)) throw new Wrong(1, "there is no `" + w[i + 1] + "`, which the holdsup comment names");
        // Lombok, for example, adds checks that nobody would miss here.
        try (URLClassLoader jar = new URLClassLoader(new URL[] {p.toUri().toURL()}, null)) {
          if (to == classpath && jar.getResource("META-INF/services/javax.annotation.processing.Processor") != null)
            throw new Wrong(1, "`" + w[i + 1] + "` has an annotation processor. That can change the code while your build compiles it, and holdsup compiles without it, so it would check other code. "
                + "Take the jar out of the holdsup comment. " + Project.IN_A_TEST);
        } catch (java.io.IOException e) {
          throw new Wrong(1, "can't read `" + w[i + 1] + "`: " + e.getMessage());
        }
        to.add(p.toString());
      }
    }
  }

  /** Text that takes the place of what is there up to {@code end}. */
  record Edit(long end, String text) {}

  /**
   * Finds the contracts, and gives every rule a number so that JBMC's answers can be told apart. The condition of a rule moves in front
   * of its name: JBMC can mix up what is on the stack while a condition with several parts is worked out. No line moves.
   */
  static String number(String text, List<Found> found, String[] pkg) throws Exception {
    DiagnosticCollector<JavaFileObject> problems = new DiagnosticCollector<>();
    StandardJavaFileManager files = JAVAC.getStandardFileManager(problems, null, java.nio.charset.StandardCharsets.UTF_8);
    JavacTask task = (JavacTask) JAVAC.getTask(null, files, problems, null, null, files.getJavaFileObjects(proof));
    CompilationUnitTree unit = task.parse().iterator().next();
    check(problems);
    SourcePositions at = Trees.instance(task).getSourcePositions();
    LineMap lines = unit.getLineMap();
    if (unit.getPackageName() != null) pkg[0] = unit.getPackageName().toString();
    TreeMap<Long, Edit> edits = new TreeMap<>(Comparator.reverseOrder());
    Wrong[] wrong = {null};
    new TreeScanner<Void, String>() {
      Found in;

      void wrong(Tree t, String why) {
        if (wrong[0] == null) wrong[0] = new Wrong(lines.getLineNumber(at.getStartPosition(unit, t)), why);
      }

      @Override public Void visitClass(ClassTree c, String outer) {
        return super.visitClass(c, outer.isEmpty() ? (pkg[0].isEmpty() ? "" : pkg[0] + ".") + c.getSimpleName() : outer + "$" + c.getSimpleName());
      }

      @Override public Void visitMethod(MethodTree m, String cls) {
        boolean contract = m.getModifiers().getAnnotations().stream().map(a -> a.getAnnotationType().toString()).anyMatch(a -> a.equals("Contract") || a.equals("holdsup.Contract"));
        if (!contract || m.getBody() == null) return super.visitMethod(m, cls);
        in = new Found();
        in.className = cls;
        in.method = m.getName().toString();
        in.line = lines.getLineNumber(at.getStartPosition(unit, m.getReturnType()));
        long start = at.getStartPosition(unit, m.getBody()) + 1;
        for (StatementTree s : m.getBody().getStatements()) {
          MethodInvocationTree call = s instanceof ExpressionStatementTree e && e.getExpression() instanceof MethodInvocationTree i ? i : null;
          if (call == null || !name(call).equals("requires")) break;
          rule(call, in.requires, "");
          start = at.getEndPosition(unit, s);
        }
        edits.put(start, new Edit(start, " holdsup.Holdsup.start();"));
        super.visitMethod(m, cls);
        found.add(in);
        in = null;
        return null;
      }

      @Override public Void visitMethodInvocation(MethodInvocationTree call, String cls) {
        String n = name(call);
        if (n.equals("ensures")) {
          if (in == null) wrong(call, "`ensures` only works directly inside a method with @Contract");
          else rule(call, in.ensures, in.ensures.size() + ", ");
        } else if (n.equals("requires") && (in == null || at.getStartPosition(unit, call) > edits.firstKey())) {
          wrong(call, "`requires` comes first in a contract, before anything else");
        }
        return super.visitMethodInvocation(call, cls);
      }

      String name(MethodInvocationTree c) {
        String s = c.getMethodSelect().toString();
        boolean ours = s.equals("ensures") || s.equals("requires") || s.equals("Holdsup.ensures") || s.equals("Holdsup.requires") || s.equals("holdsup.Holdsup.ensures") || s.equals("holdsup.Holdsup.requires");
        return ours && c.getArguments().size() == 2 ? s.substring(s.lastIndexOf('.') + 1) : "";
      }

      void rule(MethodInvocationTree c, List<String[]> to, String number) {
        if (!(c.getArguments().get(0) instanceof LiteralTree l) || !(l.getValue() instanceof String s)) {
          wrong(c, "the name of a rule must be a string literal");
          return;
        }
        // A broken one would be shown with the text of the other.
        if (to == in.ensures && to.stream().anyMatch(r -> r[0].equals(s))) wrong(c, "two rules of `" + in.method + "` are called `" + s + "`. Give each its own name");
        ExpressionTree e = c.getArguments().get(1);
        long name = at.getStartPosition(unit, l), start = at.getStartPosition(unit, e), end = at.getEndPosition(unit, e);
        edits.put(name, new Edit(start, text.substring((int) name, (int) start).replaceAll("[^\\r\\n]", "")));
        edits.put(end, new Edit(end, ", " + number + literal(s)));
        String source = text.substring((int) start, (int) end);
        to.add(new String[] {s, source.replaceAll("\\s+", " ")});
      }
    }.scan(unit, "");
    if (wrong[0] != null) throw wrong[0];
    StringBuilder b = new StringBuilder(text);
    edits.forEach((from, e) -> b.replace(from.intValue(), (int) e.end, e.text));
    return b.toString();
  }

  /** A text for Java. There, \\u000a is a line break and not a sign for one, unlike in JSON. */
  static String literal(String s) {
    StringBuilder b = new StringBuilder("\"");
    for (char c : s.toCharArray()) {
      String t = Json.text("" + c);
      b.append(c < 32 ? String.format("\\%03o", (int) c) : t.substring(1, t.length() - 1));
    }
    return b.append('"').toString();
  }

  static String compile(Path to, List<String> cp, String sources, Path... units) throws Exception {
    return javac(List.of("-verbose", "--release", "17", "-g", "-parameters", "-proc:none", "-Xprefer:source", "-nowarn", "-implicit:class", "-d", to.toString(),
        "-cp", String.join(File.pathSeparator, cp), "-sourcepath", sources), units);
  }

  /** Returns what the compiler says about its work. */
  static String javac(List<String> o, Path... units) throws Exception {
    DiagnosticCollector<JavaFileObject> problems = new DiagnosticCollector<>();
    StandardJavaFileManager files = JAVAC.getStandardFileManager(problems, null, java.nio.charset.StandardCharsets.UTF_8);
    // The rest of holdsup knows no modules, and the tests of a project see into its module.
    var plain = new ForwardingJavaFileManager<JavaFileManager>(files) {
      @Override public JavaFileObject getJavaFileForInput(Location at, String name, JavaFileObject.Kind kind) throws java.io.IOException {
        return name.equals("module-info") ? null : super.getJavaFileForInput(at, name, kind);
      }

      // The class that the tests run counts, and not its source.
      @Override public Iterable<JavaFileObject> list(Location at, String pkg, Set<JavaFileObject.Kind> kinds, boolean recurse) throws java.io.IOException {
        List<JavaFileObject> all = new ArrayList<>();
        for (JavaFileObject f : super.list(at, pkg, kinds, recurse)) if (at != StandardLocation.SOURCE_PATH || !project.isBuilt(inferBinaryName(at, f).replace('.', '/'))) all.add(f);
        return all;
      }
    };
    StringWriter log = new StringWriter();
    JavacTask task = (JavacTask) JAVAC.getTask(log, plain, problems, o, null, files.getJavaFileObjects(units));
    Wrong[] changed = {null};
    task.addTaskListener(new TaskListener() {
      @Override public void finished(TaskEvent e) {
        if (e.getKind() != TaskEvent.Kind.PARSE) return;
        new TreeScanner<Void, Void>() {
          @Override public Void visitMemberSelect(MemberSelectTree t, Void v) {
            if (t.toString().matches("(lombok|manifold|org\\.aspectj)\\..*"))
              changed[0] = new Wrong(1, "`" + Path.of(e.getSourceFile().toUri()).getFileName() + "` uses `" + t + "`. Lombok and tools like it change the code while your build compiles it, and holdsup compiles without them, "
                  + "so it would check other code. " + Project.IN_A_TEST);
            return super.visitMemberSelect(t, v);
          }
        }.scan(e.getCompilationUnit(), null);
      }
    });
    task.call();
    if (changed[0] != null) throw changed[0];
    check(problems);
    return log.toString();
  }

  static void check(DiagnosticCollector<JavaFileObject> problems) throws Wrong {
    for (Diagnostic<? extends JavaFileObject> d : problems.getDiagnostics()) {
      if (d.getKind() != Diagnostic.Kind.ERROR) continue;
      String file = d.getSource() == null ? "" : Path.of(d.getSource().toUri()).getFileName().toString();
      boolean here = file.equals(proof.getFileName().toString());
      throw new Wrong(here ? d.getLineNumber() : 1, "it does not compile: " + (here ? "" : file + ":" + d.getLineNumber() + ": ") + d.getMessage(Locale.ENGLISH).replaceAll("\\s+", " "));
    }
  }

  /** The range of one parameter as JSON, and the code that makes such a value for JBMC. */
  static String input(Found f, Parameter p, int i, StringBuilder h) throws Wrong {
    Class<?> t = p.getType();
    boolean list = t.isArray();
    Class<?> item = list ? t.getComponentType() : t;
    Range r = p.getAnnotation(Range.class);
    DoubleRange d = p.getAnnotation(DoubleRange.class);
    Size size = p.getAnnotation(Size.class);
    String name = "the parameter `" + p.getName() + "` of `" + f.method + "`";
    Map<Class<?>, long[]> whole = Map.of(byte.class, new long[] {8, Byte.MIN_VALUE, Byte.MAX_VALUE}, short.class, new long[] {16, Short.MIN_VALUE, Short.MAX_VALUE},
        char.class, new long[] {16, 0, Character.MAX_VALUE}, int.class, new long[] {32, Integer.MIN_VALUE, Integer.MAX_VALUE}, long.class, new long[] {64, Long.MIN_VALUE, Long.MAX_VALUE});
    boolean isWhole = whole.containsKey(item);
    if (!isWhole && item != boolean.class && item != double.class)
      throw new Wrong(f.line, name + " has the type " + t.getSimpleName() + ". Inputs can be whole numbers, char, boolean, double, and arrays of them. Build other values inside the contract");
    if ((r != null && !isWhole) || (d != null && item != double.class) || (size != null && !list)) throw new Wrong(f.line, name + " has an annotation for another type");
    if (list && size == null) throw new Wrong(f.line, name + " needs @Size(max = ...), because a proof covers arrays up to some length");
    String make, domain, input = "holdsup.Holdsup.input(" + i + ", ";
    if (isWhole) {
      long[] w = whole.get(item);
      long lo = r == null ? w[1] : r.min(), hi = r == null ? w[2] : r.max();
      if (lo < w[1] || hi > w[2]) throw new Wrong(f.line, "the range for " + name + " does not fit its type");
      make = item + " # = org.cprover.CProver.nondet" + Json.capital(item.toString()) + "(); org.cprover.CProver.assume(# >= " + lo + "L && # <= " + hi + "L); " + input + "(long) #);";
      make = make.replace("-9223372036854775808L", "Long.MIN_VALUE");
      domain = "{\"bv_range\":[\"" + lo + "\",\"" + hi + "\"],\"bits\":" + w[0] + ",\"signed\":" + (item != char.class) + "}";
    } else if (item == boolean.class) {
      make = "boolean # = org.cprover.CProver.nondetBoolean(); " + input + "# ? 1L : 0L);";
      domain = "{\"bool_any\":true}";
    } else if (d == null) {
      make = "double # = org.cprover.CProver.nondetDouble(); " + input + "#);";
      domain = "{\"f64_any\":true}";
    } else {
      if (Double.isNaN(d.min() + d.max()) || Double.isInfinite(d.min()) || Double.isInfinite(d.max())) throw new Wrong(f.line, "the range for " + name + " must have finite ends");
      make = "double # = org.cprover.CProver.nondetDouble(); org.cprover.CProver.assume(# >= " + Double.toHexString(d.min()) + " && # <= " + Double.toHexString(d.max()) + "); " + input + "#);";
      domain = String.format("{\"f64_range\":[\"0x%016x\",\"0x%016x\"]}", Double.doubleToRawLongBits(d.min()), Double.doubleToRawLongBits(d.max()));
    }
    String x = "x" + i;
    if (!list) {
      h.append("    ").append(make.replace("#", x)).append("\n");
      return domain;
    }
    if (size.min() < 0 || size.max() > 256) throw new Wrong(f.line, "the size of " + name + " must be from 0 to 256");
    // One line for each item, so no loop limit applies here.
    h.append("    int n").append(i).append(" = org.cprover.CProver.nondetInt(); org.cprover.CProver.assume((long) n").append(i).append(" >= ").append(size.min()).append("L && (long) n").append(i).append(" <= ").append(size.max()).append("L); ")
        .append(input).append("(long) n").append(i).append(");\n    ").append(item).append("[] ").append(x).append(" = new ").append(item).append("[n").append(i).append("];\n");
    for (int k = 0; k < size.max(); k++)
      h.append("    if (").append(k).append(" < n").append(i).append(") { ").append(make.replace("#", "v")).append(" ").append(x).append("[").append(k).append("] = v; }\n");
    return "{\"array_of\":" + domain + ",\"min\":" + size.min() + ",\"max\":" + size.max() + "}";
  }

  /** One method for each number, so that every rule is a property of its own. */
  static String rules(int n) {
    StringBuilder check = new StringBuilder(), reach = new StringBuilder(), methods = new StringBuilder();
    for (int i = 0; i < n; i++) {
      check.append("if (i == ").append(i).append(") rule").append(i).append("(ok);\n");
      reach.append("if (i == ").append(i).append(") { done").append(i).append(" = true; if (org.cprover.CProver.nondetBoolean()) reach").append(i).append("(); }\n");
      methods.append("public static boolean done").append(i).append(";\npublic static void skip").append(i).append("(boolean done) { if (org.cprover.CProver.nondetBoolean()) assert done; }\nstatic void rule").append(i).append("(boolean ok) { assert ok; }\nstatic void reach").append(i).append("() { assert false; }\n");
    }
    return "package holdsup;\npublic final class Rules {\npublic static boolean never;\nstatic void call() { assert false; }\nstatic void check(int i, boolean ok) {\n" + check + "}\nstatic void reach(int i) {\n" + reach + "}\n" + methods + "}\n";
  }

  static String pairs(List<String[]> all) {
    StringBuilder b = new StringBuilder("[");
    for (String[] p : all) b.append(b.length() > 1 ? "," : "").append("{\"name\":").append(Json.text(p[0])).append(",\"text\":").append(Json.text(p[1])).append("}");
    return b.append("]").toString();
  }
}
