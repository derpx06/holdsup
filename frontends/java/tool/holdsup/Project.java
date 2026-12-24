package holdsup;

import com.sun.source.tree.*;
import com.sun.source.util.JavacTask;
import java.io.*;
import java.net.URI;
import java.net.URL;
import java.net.URLClassLoader;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import java.util.regex.*;
import java.util.spi.ToolProvider;

/**
 * Where the classes of the project are. Which of two classes with the same name Java uses depends on the order of the class path, and only
 * the build knows that. So if there are two and they differ, nothing is said about code that uses them.
 */
final class Project {
  private static final Pattern GAP = Pattern.compile("(?:\\s+|/\\*.*?\\*/|//[^\\n]*\\n)+", Pattern.DOTALL);
  private static final Pattern DECLARED = Pattern.compile("\\b(?:class|interface|enum|record)" + GAP + "(\\p{javaJavaIdentifierStart}\\p{javaJavaIdentifierPart}*)", Pattern.DOTALL);
  private static final Pattern ESCAPE = Pattern.compile("\\\\u+(\\p{XDigit}{4})");

  private final Path proof;
  private final List<String> roots, classpath, tests;
  /** For each folder that was read: the files that may declare a class, by its name without the package. */
  private final Map<Path, Map<String, Set<Path>>> read = new HashMap<>();
  private final Map<Path, Set<String>> declared = new HashMap<>();
  /** The jars and folders of the classes that are not compiled from source here. */
  final Set<String> compiled = new TreeSet<>();

  /** The proof file, the folders with sources, what the proof file names as class path, and the class path of the tests that asked, if it is known. */
  Project(Path proof, List<String> roots, List<String> classpath, List<String> tests) {
    this.proof = proof.toAbsolutePath();
    this.roots = roots;
    this.classpath = classpath;
    this.tests = tests;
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
    try (var loader = loader(classpath); var both = loader(tests)) {
      while (!todo.isEmpty()) {
        String name = todo.remove();
        Path file = folder.resolve(name + ".class");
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
        same(name, c.source, own ? file : null, loader, both, newer);
        for (String m : c.mentions) if (seen.add(m)) todo.add(m);
      }
      // Constants are copied into the code that uses them, and then nothing in there names their class.
      for (String name : loaded(log))
        if (seen.add(name)) {
          compiled.add(place(loader.getResource(name + ".class"), name).toString());
          same(name, null, null, loader, both, newer);
        }
    }
    return newer;
  }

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
    for (String l : log.split("\\R"))
      for (String c : classpath)
        for (String start : List.of(c + "(/", c + File.separator)) {
          int from = l.indexOf(start), to = l.lastIndexOf(".class");
          if (from >= 0 && to > from + start.length()) all.add(l.substring(from + start.length(), to).replace(File.separatorChar, '/').replaceFirst("^META-INF/versions/\\d+/", ""));
        }
    return all;
  }

  /**
   * Fails if there are two classes with this name that are not the same. {@code mine} is the one that was just compiled from {@code source}, or
   * null. Then a file of the project that has the class goes into {@code newer}.
   */
  private void same(String name, String source, Path mine, URLClassLoader loader, URLClassLoader both, Set<Path> newer) throws Exception {
    Path in = Path.of(name).getParent(), folder = in == null ? Path.of("") : in;
    // No code can name what is in there.
    if (mine != null && source != null && proof.getFileName().toString().equals(source) && proof.getParent().endsWith(folder)) return;
    List<Path> files = sources(name, folder, mine == null);
    for (Path f : files) if (!Files.readString(f, StandardCharsets.ISO_8859_1).equals(Files.readString(files.get(0), StandardCharsets.ISO_8859_1))) throw two(name, files.get(0).toString(), f.toString());
    if (mine == null && !files.isEmpty()) {
      newer.add(files.get(0));
      return;
    }
    List<URL> found = Collections.list(loader.getResources(name + ".class"));
    found.addAll(Collections.list(both.getResources(name + ".class")));
    // What the build made from the same sources earlier is no other class. It may be old.
    if (mine != null) found.removeIf(u -> roots.stream().anyMatch(r -> source != null && Files.isRegularFile(Path.of(r).resolve(folder).resolve(source)) && built(place(u, name), Path.of(r))));
    if (mine != null) found.add(0, mine.toUri().toURL());
    byte[] first = null;
    String code = null, at = null;
    for (URL u : found) {
      byte[] bytes;
      try (InputStream s = u.openStream()) {
        bytes = s.readAllBytes();
      }
      String here = mine != null && first == null ? "the sources" : place(u, name).toString();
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
        + "so holdsup can't say anything about it. Rename one, or take it away");
  }

  /** As seen from the folder of the project, where holdsup started this. */
  private static String shown(String place) {
    Path here = Path.of("").toAbsolutePath(), p = Path.of(place);
    return (p.startsWith(here) ? here.relativize(p).toString() : place).replace(File.separatorChar, '/');
  }

  /** Whether a build puts there what it makes from these sources, as in `core/target/classes` and `core/src/main/java`. */
  private static boolean built(Path at, Path root) {
    for (Path p = at.toAbsolutePath(); p.getParent() != null; p = p.getParent())
      if (List.of("target", "build", "out", "bin").contains(p.getFileName().toString()) && root.toAbsolutePath().startsWith(p.getParent())) return true;
    return false;
  }

  /** What a class file does, without what depends on the compiler's options for debugging. */
  private static String code(byte[] bytes) throws IOException {
    Path file = Files.createTempFile("holdsup", ".class");
    try {
      Files.write(file, bytes);
      StringWriter plain = new StringWriter(), all = new StringWriter();
      ToolProvider javap = ToolProvider.findFirst("javap").orElseThrow();
      javap.run(new PrintWriter(plain, true), new PrintWriter(plain, true), "-p", "-c", "-constants", file.toString());
      javap.run(new PrintWriter(all, true), new PrintWriter(all, true), "-p", "-v", file.toString());
      // Without this, two texts that are put together in other ways would look the same.
      int more = all.toString().indexOf("BootstrapMethods:");
      return (plain + (more < 0 ? "" : all.toString().substring(more))).replaceAll("#\\d+", "#");
    } finally {
      Files.delete(file);
    }
  }

  /**
   * The source files that have the class. Not only `Rates.java`: `ShopTest.java` can have a class `Rates` as well. {@code sure} is false if
   * one of them was compiled just now, so that a single one needs no closer look.
   */
  private List<Path> sources(String name, Path folder, boolean sure) throws Exception {
    Set<Path> maybe = new LinkedHashSet<>();
    String simple = name.substring(name.lastIndexOf('/') + 1);
    for (String r : roots) {
      Path root = Path.of(r).toAbsolutePath().normalize();
      // There, builds compile every file, whatever its folder.
      boolean whole = Prepare.inSet(root);
      maybe.addAll(names(whole ? root : root.resolve(folder), whole).getOrDefault(simple, Set.of()));
    }
    List<Path> all = new ArrayList<>(maybe);
    if (all.size() > 1 || sure) for (Path f : maybe) if (!classes(f).contains(name)) all.remove(f);
    return all;
  }

  private Map<String, Set<Path>> names(Path folder, boolean whole) throws IOException {
    Map<String, Set<Path>> names = read.get(folder);
    if (names != null) return names;
    read.put(folder, names = new HashMap<>());
    if (!Files.isDirectory(folder)) return names;
    try (var all = Files.walk(folder, whole ? Integer.MAX_VALUE : 1)) {
      for (Path f : all.filter(f -> f.toString().endsWith(".java") && Files.isRegularFile(f)).sorted().toList()) {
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
    var files = Prepare.JAVAC.getStandardFileManager(d -> {}, null, StandardCharsets.UTF_8);
    for (CompilationUnitTree unit : ((JavacTask) Prepare.JAVAC.getTask(new StringWriter(), files, d -> {}, null, null, files.getJavaFileObjects(file))).parse())
      for (Tree t : unit.getTypeDecls())
        if (t instanceof ClassTree c) all.add((unit.getPackageName() == null ? "" : unit.getPackageName().toString().replace('.', '/') + "/") + c.getSimpleName());
    return all;
  }
}
