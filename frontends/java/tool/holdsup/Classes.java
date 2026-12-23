package holdsup;

import java.io.*;
import java.nio.file.*;
import java.util.*;
import java.util.regex.*;

/** What a class file says about itself. */
final class Classes {
  private static final Pattern NAMED = Pattern.compile("L([^;<>(:.]+)[;<]");

  /** All classes that it mentions, and perhaps some more names that are none. */
  final Set<String> mentions = new TreeSet<>();
  /** The name of the source file, or null. */
  String source;
  /** Only {@code java/lang/Object} has none. */
  String parent;
  final List<String> interfaces = new ArrayList<>();
  int access;
  /** Name and descriptor in one text, and the access flags. */
  final Map<String, Integer> methods = new TreeMap<>();

  Classes(byte[] bytes) throws IOException {
    DataInputStream in = new DataInputStream(new ByteArrayInputStream(bytes));
    in.readInt();
    in.readInt();
    int n = in.readUnsignedShort();
    String[] texts = new String[n];
    int[] names = new int[n];
    for (int i = 1; i < n; i++) {
      int tag = in.readUnsignedByte();
      switch (tag) {
        case 1 -> texts[i] = in.readUTF();
        case 7 -> names[i] = in.readUnsignedShort();
        case 5, 6 -> { in.readLong(); i++; }
        case 8, 16, 19, 20 -> in.readUnsignedShort();
        case 15 -> in.skipBytes(3);
        default -> in.readInt();
      }
    }
    for (int i : names) if (i > 0 && !texts[i].startsWith("[")) mentions.add(texts[i]);
    for (String t : texts) {
      if (t == null) continue;
      Matcher m = NAMED.matcher(t);
      while (m.find()) mentions.add(m.group(1));
    }
    access = in.readUnsignedShort();
    in.readUnsignedShort();
    parent = texts[names[in.readUnsignedShort()]];
    for (int k = in.readUnsignedShort(); k > 0; k--) interfaces.add(texts[names[in.readUnsignedShort()]]);
    for (int k = 0; k < 2; k++)
      for (int members = in.readUnsignedShort(); members > 0; members--) {
        int flags = in.readUnsignedShort();
        String name = texts[in.readUnsignedShort()] + texts[in.readUnsignedShort()];
        if (k == 1) methods.put(name, flags);
        for (int a = in.readUnsignedShort(); a > 0; a--) {
          in.readUnsignedShort();
          in.skipBytes(in.readInt());
        }
      }
    for (int a = in.readUnsignedShort(); a > 0; a--) {
      String name = texts[in.readUnsignedShort()];
      int size = in.readInt();
      if (name.equals("SourceFile")) source = texts[in.readUnsignedShort()];
      else in.skipBytes(size);
    }
  }

  boolean is(int flag) { return (access & flag) != 0; }

  /**
   * Puts every class that the ones in {@code folder} lead to into it as well, as the JVM finds them in {@code classpath}. So the JVM, JBMC
   * and `javap` read the same files, whatever a jar has in its manifest or for other versions of Java. Returns the source files in
   * {@code sources} of what came from the class path: the project has them, so an old copy must not take their place. Puts the
   * jars and folders of the rest into {@code from}.
   */
  static Set<Path> gather(Path folder, List<String> classpath, List<String> sources, Set<String> from) throws Exception {
    // Where the JVM looks first.
    ClassLoader before = Classes.class.getClassLoader();
    List<java.net.URL> urls = new ArrayList<>();
    for (String c : classpath) urls.add(Path.of(c).toUri().toURL());
    from.clear();
    Set<Path> newer = new TreeSet<>();
    Set<String> seen = new HashSet<>();
    ArrayDeque<String> todo = new ArrayDeque<>();
    try (var all = Files.walk(folder)) {
      all.filter(f -> f.toString().endsWith(".class")).map(f -> folder.relativize(f).toString().replace(File.separatorChar, '/')).forEach(f -> todo.add(f.substring(0, f.length() - 6)));
    }
    seen.addAll(todo);
    try (var loader = new java.net.URLClassLoader(urls.toArray(new java.net.URL[0]), null)) {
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
            String at = java.net.URLDecoder.decode(loader.getResource(name + ".class").getPath().replace("+", "%2B"), java.nio.charset.StandardCharsets.UTF_8);
            from.add(at.replaceFirst("^file:", "").replaceFirst("!/.*", "").replace(name + ".class", ""));
          }
        Classes c = new Classes(bytes);
        if (!own) {
          Files.createDirectories(file.getParent());
          Files.write(file, bytes);
          if (c.source != null)
            for (String s : sources) {
              Path p = Path.of(s, name.substring(0, name.lastIndexOf('/') + 1) + c.source);
              if (Files.isRegularFile(p) && p.toString().endsWith(".java")) {
                newer.add(p);
                break;
              }
            }
        }
        for (String m : c.mentions) if (seen.add(m)) todo.add(m);
      }
    }
    return newer;
  }
}
