package holdsup;

import com.sun.source.tree.*;
import com.sun.source.util.JavacTask;
import java.io.*;
import java.net.URI;
import java.net.URL;
import java.net.URLClassLoader;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.nio.file.attribute.BasicFileAttributes;
import java.util.*;
import java.util.jar.*;
import java.util.regex.*;
import java.util.spi.ToolProvider;
import java.util.stream.Stream;

/**
 * Where the classes of the project are. Which of two classes with the same name Java uses depends on the order of the class path, and only
 * the build knows that. The library for tests hands over the class path that they run with. Then a proof is about the first class that this
 * finds, whatever compiler or tool made it, and the source is only read for what isn't in there. Otherwise the sources are compiled here.
 * In both cases, if there are two classes that differ, nothing is said about code that uses them.
 */
final class Project {
  private static final Pattern GAP = Pattern.compile("(?:\\s+|/\\*.*?\\*/|//[^\\n]*\\n)+", Pattern.DOTALL);
  private static final Pattern DECLARED = Pattern.compile("(?:\\b(?:class|interface|enum|record|object|trait)" + GAP + "`?|\\bJvmName\\s*\\(\\s*(?:name\\s*=\\s*)?\")(\\p{javaJavaIdentifierStart}\\p{javaJavaIdentifierPart}*)", Pattern.DOTALL);
  private static final Pattern SOURCE = Pattern.compile("\\.(?:java|kt|groovy|scala)$"), PACKAGE = Pattern.compile("(?m)^\\s*package\\s+([\\w.`]+)");
  private static final Pattern ESCAPE = Pattern.compile("\\\\u+(\\p{XDigit}{4})");

  private final Path proof;
  private final List<String> roots, classpath, tests;
  /** The classes with contracts. holdsup changes them a little, so they are never the same as those of the build. */
  private final Set<String> contracts;
  /** The folder of the whole build, or null. */
  private final Path build;
  /** What the proof file names, what the tests run, and the jars that somebody put into the build. */
  private final URLClassLoader named, real;
  private URLClassLoader others;
  /** For each folder that was read: the files that may declare a class, by its name without the package. */
  private final Map<Path, Map<String, Set<Path>>> read = new HashMap<>();
  private final Map<Path, Set<String>> declared = new HashMap<>();
  /** The source sets of the build. */
  private final List<Path> sets = new ArrayList<>();
  /** The jars and folders of the classes that are not compiled from source here. */
  final Set<String> compiled = new TreeSet<>();
  /** Whether something was read that the tests don't run, as far as this knows. */
  boolean guessed;

  /** The proof file, the folders with sources, what the proof file names as class path, the class path of the tests that asked, if it is known, and the classes with contracts. */
  Project(Path proof, List<String> roots, List<String> classpath, List<String> tests, Set<String> contracts) throws IOException {
    this.proof = proof.toAbsolutePath();
    this.roots = roots;
    this.classpath = classpath;
    this.tests = tests;
    this.contracts = contracts;
    build = build(Path.of(roots.get(0)).toAbsolutePath());
    // They stay open, because this program ends soon.
    named = loader(classpath);
    real = loader(tests);
  }

  /** As Gradle and Maven find it: the next folder with settings, or the highest one with a build file above it. Without one, it is the folder with `src`, or nothing. */
  private static Path build(Path from) {
    Path here = Path.of("").toAbsolutePath(), top = null;
    for (Path p = from; p != null; p = p.getParent()) {
      if (Files.exists(p.resolve("settings.gradle")) || Files.exists(p.resolve("settings.gradle.kts"))) return p;
      if (isModule(p) && (top == null || p.startsWith(here) || top.getParent().equals(p))) top = p;
    }
    return top != null || !Prepare.inSet(from) ? top : from.getParent().getParent().getParent();
  }

  private static boolean isModule(Path p) {
    return Stream.of("pom.xml", "build.gradle", "build.gradle.kts").anyMatch(f -> Files.exists(p.resolve(f)));
  }

  /**
   * Puts every class that the ones in {@code folder} lead to into it as well, as the JVM finds them in the class path. So the JVM, JBMC
   * and `javap` read the same files, whatever a jar has in its manifest or for other versions of Java. Returns the source files of what
   * came from the class path: the project has them, so an old copy must not take their place. {@code log} is what javac said that it loaded.
   */
  Set<Path> gather(Path folder, String log) throws Exception {
    // Where the JVM looks first.
    ClassLoader before = Project.class.getClassLoader();
    compiled.clear();
    Set<Path> newer = new TreeSet<>();
    ArrayDeque<String> todo = new ArrayDeque<>();
    try (var all = Files.walk(folder)) {
      all.filter(f -> f.toString().endsWith(".class")).map(f -> folder.relativize(f).toString().replace(File.separatorChar, '/')).forEach(f -> todo.add(f.substring(0, f.length() - 6)));
    }
    Set<String> seen = new HashSet<>(todo);
    while (!todo.isEmpty()) {
      String name = todo.remove();
      Path file = folder.resolve(name + ".class");
      URLClassLoader loader = isBuilt(name) ? real : named;
      boolean own = Files.exists(file);
      boolean theirs = name.startsWith("java/") || before.getResource(name + ".class") != null;
      // The prover gets some more classes with such names.
      boolean kept = !theirs && (name.startsWith("holdsup/") || name.startsWith("org/cprover/")) && (own || loader.getResource(name + ".class") != null);
      if (theirs || kept) {
        if (own || kept) throw new Prepare.Wrong(1, "`" + name.replace('/', '.') + "` has the name of a class that Java or holdsup itself brings, so the JVM would never use it. Rename it");
        continue;
      }
      byte[] bytes;
      if (own) bytes = Files.readAllBytes(file);
      else
        try (InputStream in = loader.getResourceAsStream(name + ".class")) {
          if (in == null) continue;
          bytes = in.readAllBytes();
          compiled.add(place(loader.getResource(name + ".class"), name).toString());
        }
      Classes c = new Classes(bytes);
      if (!own) {
        Files.createDirectories(file.getParent());
        Files.write(file, bytes);
      }
      same(name, c.source, own ? file : null, newer);
      for (String m : c.mentions) if (seen.add(m)) todo.add(m);
    }
    // Constants are copied into the code that uses them, and then nothing in there names their class.
    for (String name : loaded(log)) {
      URL url = (isBuilt(name) ? real : named).getResource(name + ".class");
      if (url == null) continue;
      versions(name, url);
      if (seen.add(name)) {
        compiled.add(place(url, name).toString());
        same(name, null, null, newer);
      }
    }
    return newer;
  }

  /** Whether the tests run a class with this name. Then its source is not what counts. */
  boolean isBuilt(String name) { return real.getResource(name + ".class") != null; }

  private static URLClassLoader loader(List<String> path) throws IOException {
    List<URL> urls = new ArrayList<>();
    for (String c : path) urls.add(Path.of(c).toUri().toURL());
    return new URLClassLoader(urls.toArray(new URL[0]), null);
  }

  /** The jar or folder that a class file is in. */
  private static Path place(URL url, String name) {
    // Java makes the path, because the text of a URL is `/C:/a` on Windows, and no path.
    String at = url.toString();
    if (at.startsWith("jar:")) return Path.of(URI.create(at.substring(4, at.lastIndexOf("!/"))));
    Path p = Path.of(URI.create(at));
    for (String part : name.split("/")) p = p.getParent();
    return p;
  }

  /** The classes from the class path that javac says it loaded. */
  private Set<String> loaded(String log) {
    Set<String> all = new TreeSet<>();
    List<String> path = Stream.concat(tests.stream(), classpath.stream()).toList();
    for (String l : log.split("\\R"))
      for (String c : path)
        for (String start : List.of(c + "(/", c + File.separator)) {
          int from = l.indexOf(start), to = l.lastIndexOf(".class");
          if (from >= 0 && to > from + start.length()) all.add(l.substring(from + start.length(), to).replace(File.separatorChar, '/').replaceFirst("^META-INF/versions/\\d+/", ""));
        }
    return all;
  }

  /** Fails if a jar has other constants or methods in this class for other versions of Java. javac takes one of them, and the build can take another. */
  private static void versions(String name, URL url) throws Exception {
    if (!url.getProtocol().equals("jar")) return;
    Path jar = place(url, name);
    String first = null;
    try (var in = new JarFile(jar.toFile())) {
      if (!in.isMultiRelease()) return;
      for (JarEntry e : Collections.list(in.entries())) {
        if (!e.getName().replaceFirst("^META-INF/versions/\\d+/", "").equals(name + ".class")) continue;
        String shown = javap(in.getInputStream(e).readAllBytes(), "-constants");
        if (first == null) first = shown;
        if (!first.equals(shown))
          throw new Prepare.Wrong(1, "`" + name.replace('/', '.') + "` in `" + shown(jar.toString()) + "` has other constants or methods for each version of Java. The compiler copies them, and holdsup doesn't know "
              + "for which version your build does that. " + IN_A_TEST);
      }
    }
  }

  /**
   * Fails if there are two classes with this name that are not the same. {@code mine} is the one that was just compiled from {@code source}, or
   * null. If it isn't from the tests, and a file of the project has the class, that goes into {@code newer}.
   */
  private void same(String name, String source, Path mine, Set<Path> newer) throws Exception {
    String top = name.replaceFirst("(?<=[^/])\\$.*", "");
    boolean contract = contracts.contains(top), runs = isBuilt(name);
    List<URL> found = Collections.list((runs ? real : named).getResources(name + ".class"));
    if (!runs) {
      guessed |= !contract;
      Path in = Path.of(name).getParent(), folder = in == null ? Path.of("") : in;
      List<Path> files = sources(name, folder);
      if (files.isEmpty()) files = sources(top, folder);
      List<Path> all = files;
      for (Path f : files) if (!Files.readString(f, StandardCharsets.ISO_8859_1).equals(Files.readString(files.get(0), StandardCharsets.ISO_8859_1))) throw two(name, files.get(0).toString(), f.toString());
      if (mine == null && files.stream().anyMatch(f -> f.toString().endsWith(".java"))) {
        newer.add(files.get(0));
        return;
      }
      found.addAll(Collections.list(others.getResources(name + ".class")));
      // What the build made from the same source earlier is no other class. It may be old.
      if (mine != null) found.removeIf(u -> all.stream().anyMatch(f -> isOutput(place(u, name), f, folder)));
    }
    boolean compare = mine != null && !contract;
    if (compare) found.add(0, mine.toUri().toURL());
    byte[] first = null;
    String code = null, at = null;
    for (URL u : found) {
      byte[] bytes;
      try (InputStream s = u.openStream()) {
        bytes = s.readAllBytes();
      }
      String here = compare && first == null ? source == null ? "the sources" : source : place(u, name).toString();
      if (first == null) {
        first = bytes;
        at = here;
      } else if (!Arrays.equals(first, bytes)) {
        if (code == null) code = code(first);
        if (!code.equals(code(bytes))) throw two(name, at, here);
      }
    }
  }

  private static Prepare.Wrong two(String name, String one, String other) {
    return new Prepare.Wrong(1, "`" + name.replace('/', '.') + "` is in `" + shown(one) + "` and in `" + shown(other) + "`, and the two are not the same. Which one Java uses depends on the order of the class path, "
        + "so holdsup can't say anything about it. Rename one, or take it away. If one is only an old build, build it again");
  }

  /** As seen from the folder of the project, where holdsup started this. */
  private static String shown(String place) {
    Path here = Path.of("").toAbsolutePath(), p = Path.of(place);
    return (p.startsWith(here) ? here.relativize(p).toString() : place).replace(File.separatorChar, '/');
  }

  /** Whether this is the folder where Maven or Gradle puts the classes from the source set of this file. */
  private static boolean isOutput(Path at, Path file, Path folder) {
    Path root = file.getParent();
    while (root != null && !Prepare.inSet(root)) root = root.getParent();
    boolean usual = root != null;
    if (!usual) {
      if (!file.getParent().endsWith(folder)) return false;
      root = folder.toString().isEmpty() ? file.getParent() : file.getRoot().resolve(file.getParent().subpath(0, file.getParent().getNameCount() - folder.getNameCount()));
    }
    Path module = usual ? root.getParent().getParent().getParent() : root.getParent();
    String set = usual ? root.getParent().getFileName().toString() : "main";
    return module != null && Stream.of("target/" + (set.equals("main") ? "" : set + "-") + "classes", "build/classes/java/" + set).anyMatch(p -> at.equals(module.resolve(p)));
  }

  static final String IN_A_TEST = "Check it from a test with `Contracts.check`, which takes the classes that your build made";

  /** What a class file does, without what is only there for debugging. */
  private static String code(byte[] bytes) throws IOException {
    String all = javap(bytes, "-p", "-v");
    // Without this, two texts that are put together in other ways would look the same.
    int more = all.indexOf("BootstrapMethods:");
    return javap(bytes, "-p", "-c", "-constants") + (more < 0 ? "" : all.substring(more).replaceAll("#\\d+", "#"));
  }

  private static String javap(byte[] bytes, String... options) throws IOException {
    Path file = Files.createTempFile("holdsup", ".class");
    try {
      Files.write(file, bytes);
      StringWriter out = new StringWriter();
      List<String> all = new ArrayList<>(List.of(options));
      all.add(file.toString());
      ToolProvider.findFirst("javap").orElseThrow().run(new PrintWriter(out, true), new PrintWriter(out, true), all.toArray(new String[0]));
      return out.toString().replaceAll("(?m)^(Compiled from|Classfile|SourceFile:|  Last modified|  SHA-256).*\\R", "").replaceAll("#\\d+", "#");
    } finally {
      Files.delete(file);
    }
  }

  /** The source files that have the class. Not only `Rates.java`: `ShopTest.java` can have a class `Rates` as well, and so can a test in Kotlin. */
  private List<Path> sources(String name, Path folder) throws Exception {
    if (others == null) look();
    Set<Path> all = new LinkedHashSet<>();
    String simple = name.substring(name.lastIndexOf('/') + 1);
    for (String r : roots) {
      Path root = Path.of(r).toAbsolutePath().normalize();
      // Builds compile every file in a source set, whatever its folder.
      boolean whole = Prepare.inSet(root);
      all.addAll(names(whole ? root : root.resolve(folder), whole).getOrDefault(simple, Set.of()));
    }
    for (Path set : sets) all.addAll(names(set, true).getOrDefault(simple, Set.of()));
    for (Path f : List.copyOf(all)) if (!classes(f).contains(name)) all.remove(f);
    return new ArrayList<>(all);
  }

  /** Finds the source sets and the jars of the build. */
  private void look() throws IOException {
    List<String> jars = new ArrayList<>();
    if (build != null) Files.walkFileTree(build, new SimpleFileVisitor<>() {
      @Override public FileVisitResult preVisitDirectory(Path d, BasicFileAttributes a) {
        String name = d.equals(build) ? "" : d.getFileName().toString();
        if (name.startsWith(".")) return FileVisitResult.SKIP_SUBTREE;
        if (List.of("java", "kotlin", "groovy", "scala").contains(name) && d.getNameCount() > 2 && d.getParent().getParent().endsWith("src")) {
          sets.add(d);
          return FileVisitResult.SKIP_SUBTREE;
        }
        return FileVisitResult.CONTINUE;
      }

      @Override public FileVisitResult visitFile(Path f, BasicFileAttributes a) {
        if (f.toString().endsWith(".jar") && !isMade(f)) jars.add(f.toString());
        return FileVisitResult.CONTINUE;
      }

      @Override public FileVisitResult visitFileFailed(Path f, IOException e) { return FileVisitResult.CONTINUE; }
    });
    others = loader(jars);
  }

  /** Whether a build made this jar, as in `core/build/libs`. It may be old, and the source sets that it came from are read anyway. */
  private boolean isMade(Path jar) {
    for (Path p = jar.getParent(); !p.equals(build); p = p.getParent())
      if ((p.endsWith("target") || p.endsWith("build")) && (isModule(p.getParent()) || Files.isDirectory(p.resolveSibling("src")))) return true;
    return false;
  }

  private Map<String, Set<Path>> names(Path folder, boolean whole) throws IOException {
    Map<String, Set<Path>> names = read.get(folder);
    if (names != null) return names;
    read.put(folder, names = new HashMap<>());
    if (!Files.isDirectory(folder)) return names;
    try (var all = Files.walk(folder, whole ? Integer.MAX_VALUE : 1)) {
      for (Path f : all.filter(f -> SOURCE.matcher(f.toString()).find() && Files.isRegularFile(f)).sorted().toList()) {
        String text = ESCAPE.matcher(new String(Files.readAllBytes(f), StandardCharsets.UTF_8)).replaceAll(m -> Matcher.quoteReplacement("" + (char) Integer.parseInt(m.group(1), 16)));
        Matcher m = DECLARED.matcher(text);
        while (m.find()) names.computeIfAbsent(m.group(1), n -> new LinkedHashSet<>()).add(f);
      }
    }
    return names;
  }

  /** The classes that are directly in a source file, with their package. */
  private Set<String> classes(Path file) throws Exception {
    Set<String> all = declared.get(file);
    if (all != null) return all;
    declared.put(file, all = new HashSet<>());
    if (!file.toString().endsWith(".java")) {
      // Only the names are read here, also those of classes inside of others.
      String text = new String(Files.readAllBytes(file), StandardCharsets.UTF_8);
      Matcher p = PACKAGE.matcher(text), c = DECLARED.matcher(text);
      String in = p.find() ? p.group(1).replace("`", "").replace('.', '/') + "/" : "";
      while (c.find()) all.add(in + c.group(1));
      return all;
    }
    var files = Prepare.JAVAC.getStandardFileManager(d -> {}, null, StandardCharsets.UTF_8);
    for (CompilationUnitTree unit : ((JavacTask) Prepare.JAVAC.getTask(new StringWriter(), files, d -> {}, null, null, files.getJavaFileObjects(file))).parse())
      for (Tree t : unit.getTypeDecls())
        if (t instanceof ClassTree c) all.add((unit.getPackageName() == null ? "" : unit.getPackageName().toString().replace('.', '/') + "/") + c.getSimpleName());
    return all;
  }
}
