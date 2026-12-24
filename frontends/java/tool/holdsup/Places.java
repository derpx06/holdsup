package holdsup;

import java.io.*;
import java.nio.file.*;
import java.util.*;
import java.util.stream.Stream;

/**
 * Makes three copies of the user's classes. JBMC works out a value only where it is used, so in the first copy each step that can fail or
 * reads from memory stores its value in a new variable at once. The copy means the same to the JVM, and `order.rs` refuses whatever
 * could still go wrong. JBMC proves things about this one.
 *
 * <p>The second one also calls {@code Marks.p0()}, {@code Marks.p1()} and so on at the start of every method and handler and on both sides
 * of every branch. JBMC looks for an input for each of them.
 *
 * <p>The JVM runs the third one to compare it with the original. It has the same marks, but every call is still the one that the source has,
 * because Java refuses some of those that help JBMC.
 */
final class Places {
  /** Above this, places are left out, because one class can't hold that many methods. */
  static final int MOST = 4000;

  private static final int PUBLIC = 1, PRIVATE = 2, STATIC = 8, FINAL = 16, INTERFACE = 0x200, ABSTRACT = 0x400;

  /** Methods that the copies have in addition: class, name, descriptor, and the class with the method that it calls. */
  final Set<List<String>> passedOn = new LinkedHashSet<>();
  private final Map<String, Classes> classes = new TreeMap<>();
  /** Class, method, descriptor and line of each place. */
  final List<String[]> found = new ArrayList<>();
  private byte[] b;
  private String[] texts;
  private int[] at;
  private int constants;
  private DataOutputStream added;
  private boolean marked, calls;
  private Map<String, Integer> known;

  /** Makes a copy with marks or without, and with other calls or the same. */
  void copy(Path from, Path to, boolean marked, boolean calls) throws IOException {
    this.marked = marked;
    this.calls = calls;
    found.clear();
    List<Path> files;
    try (Stream<Path> all = Files.walk(from)) {
      files = all.filter(f -> f.toString().endsWith(".class")).sorted().toList();
    }
    if (classes.isEmpty())
      for (Path f : files) {
        String name = from.relativize(f).toString().replace(File.separatorChar, '/');
        classes.put(name.substring(0, name.length() - 6), new Classes(Files.readAllBytes(f)));
      }
    for (Path f : files) {
      Path target = to.resolve(from.relativize(f).toString());
      Files.createDirectories(target.getParent());
      Files.write(target, change(Files.readAllBytes(f)));
    }
  }

  /** The class that the marks call. The second assertion is for what runs before the first line after {@code requires}. */
  String marks() {
    StringBuilder s = new StringBuilder("package holdsup;\npublic final class Marks {\n");
    for (int i = 0; i < found.size(); i++)
      s.append("public static void p").append(i).append("() { if (Holdsup.mark(").append(i).append(")) { if (Holdsup.started) assert false; else assert false; } }\n");
    s.append("public static void all() {");
    for (int i = 0; i < found.size(); i++) s.append(" p").append(i).append("();");
    return s.append(" }\n}\n").toString();
  }

  private int u2(int i) { return (b[i] & 255) << 8 | b[i + 1] & 255; }
  private int s4(int i) { return u2(i) << 16 | u2(i + 2); }

  private int add(int tag, Object text, int... parts) throws IOException {
    added.writeByte(tag);
    if (text != null) added.writeUTF((String) text);
    for (int p : parts) added.writeShort(p);
    return constants++;
  }

  private byte[] change(byte[] bytes) throws IOException {
    b = bytes;
    int before = found.size();
    constants = u2(8);
    texts = new String[constants];
    at = new int[constants];
    int i = 10;
    for (int k = 1; k < u2(8); k++) {
      at[k] = i;
      int tag = b[i];
      if (tag == 1) texts[k] = new DataInputStream(new ByteArrayInputStream(b, i + 1, u2(i + 1) + 2)).readUTF();
      i += tag == 1 ? 3 + u2(i + 1) : tag == 5 || tag == 6 ? 9 : tag == 15 ? 4 : tag == 7 || tag == 8 || tag == 16 || tag == 19 || tag == 20 ? 3 : 5;
      if (tag == 5 || tag == 6) k++;
    }
    int pool = i;
    ByteArrayOutputStream extra = new ByteArrayOutputStream(), rest = new ByteArrayOutputStream();
    added = new DataOutputStream(extra);
    known = new HashMap<>();
    DataOutputStream out = new DataOutputStream(rest);
    String name = texts[u2(at[u2(i + 2)] + 1)];
    i += 6;
    i += 2 + 2 * u2(i);
    int fields = u2(i);
    i += 2;
    for (int f = 0; f < fields; f++) i = member(i);
    out.write(b, pool, i - pool);
    int methods = u2(i);
    Map<String, String> more = calls ? missing(name) : Map.of();
    out.writeShort(methods + more.size());
    i += 2;
    for (int m = 0; m < methods; m++) {
      int next = member(i), attributes = u2(i + 6), a = i + 8;
      out.write(b, i, 8);
      String[] method = {name, texts[u2(i + 2)], texts[u2(i + 4)]};
      for (int k = 0; k < attributes; k++) {
        int size = 6 + s4(a + 2);
        byte[] code = "Code".equals(texts[u2(a)]) ? code(a + 6, method) : null;
        if (code == null) out.write(b, a, size);
        else {
          out.write(b, a, 2);
          out.writeInt(code.length);
          out.write(code);
        }
        a += size;
      }
      i = next;
    }
    for (Map.Entry<String, String> m : more.entrySet()) passOn(out, name, m.getKey(), m.getValue());
    out.write(b, i, b.length - i);
    if (constants > 65535) {
      found.subList(before, found.size()).clear();
      return bytes;
    }
    ByteArrayOutputStream whole = new ByteArrayOutputStream();
    whole.write(b, 0, 8);
    whole.write(constants >> 8);
    whole.write(constants);
    whole.write(b, 10, pool - 10);
    extra.writeTo(whole);
    rest.writeTo(whole);
    return whole.toByteArray();
  }

  /** The number of a method in the table of constants. */
  private int method(String owner, String name, String type) throws IOException {
    String all = owner + "." + name + type;
    int tag = classes.containsKey(owner) && classes.get(owner).is(INTERFACE) ? 11 : 10;
    if (!known.containsKey(all)) known.put(all, add(tag, null, add(7, null, add(1, owner)), add(12, null, add(1, name), add(1, type))));
    return known.get(all);
  }

  /** The class and everything above it that isn't from Java's library, the class first, then the one that it extends, and so on. */
  private Set<String> above(String name) {
    Set<String> all = new LinkedHashSet<>();
    for (String c = name; classes.containsKey(c); c = classes.get(c).parent) all.add(c);
    for (String c : List.copyOf(all)) for (String i : classes.get(c).interfaces) all.addAll(above(i));
    return all;
  }

  /**
   * The class whose method {@code name.method()} means if that class has none itself. As in the Java Virtual Machine Specification, 5.4.6:
   * the nearest one that it extends, or the only one from an interface that no other of its interfaces replaces. Null if that isn't clear.
   */
  private String inherited(String name, String method) {
    String c = name;
    for (; classes.containsKey(c); c = classes.get(c).parent) {
      Integer flags = classes.get(c).methods.get(method);
      if (flags != null && (flags & PRIVATE) == 0) return (flags & ABSTRACT) == 0 ? c : null;
    }
    if (c == null || library(c, method)) return null;
    List<String> all = new ArrayList<>();
    for (String i : above(name))
      if (classes.get(i).is(INTERFACE) && (classes.get(i).methods.getOrDefault(method, STATIC) & (PRIVATE | STATIC)) == 0) all.add(i);
    all.removeIf(i -> all.stream().anyMatch(j -> !j.equals(i) && above(j).contains(i)));
    all.removeIf(i -> (classes.get(i).methods.get(method) & ABSTRACT) != 0);
    return all.size() == 1 ? all.get(0) : null;
  }

  /** The class whose method a call on {@code name.method()} names. That isn't the same: a private one is found first, and Java refuses to call it. */
  private String named(String name, String method) {
    for (String c = name; classes.containsKey(c); c = classes.get(c).parent) {
      Integer flags = classes.get(c).methods.get(method);
      if (flags != null) return (flags & (PRIVATE | ABSTRACT)) == 0 ? c : null;
    }
    return inherited(name, method);
  }

  /** Whether a class of the library, or one above it, has the method. */
  private static boolean library(String name, String method) {
    try {
      for (Class<?> c = Class.forName(name.replace('/', '.'), false, null); c != null; c = c.getSuperclass())
        for (java.lang.reflect.Method m : c.getDeclaredMethods())
          if ((m.getName() + java.lang.invoke.MethodType.methodType(m.getReturnType(), m.getParameterTypes()).toMethodDescriptorString()).equals(method)) return true;
      return false;
    } catch (ClassNotFoundException e) {
      return true;
    }
  }

  /**
   * The methods that a class inherits although there is another one with the same name above or below it. JBMC can take the wrong one of
   * them, but not if the class has its own. `classes.rs` works out by itself which one it is, and compares.
   */
  private Map<String, String> missing(String name) {
    Map<String, String> found = new TreeMap<>();
    if (classes.get(name).is(INTERFACE | ABSTRACT)) return found;
    Set<String> above = above(name), family = new HashSet<>(above);
    for (String c : classes.keySet()) if (above(c).contains(name)) family.add(c);
    for (String c : above)
      for (String m : classes.get(c).methods.keySet()) {
        if (m.startsWith("<") || classes.get(name).methods.containsKey(m) || found.containsKey(m)) continue;
        if (family.stream().filter(k -> classes.get(k).methods.containsKey(m)).count() < 2) continue;
        String from = inherited(name, m);
        if (from == null) continue;
        int flags = classes.get(from).methods.get(m);
        boolean seen = (flags & (PUBLIC | 4)) != 0 || folder(from).equals(folder(name));
        if (seen && (flags & (STATIC | FINAL)) == 0) found.put(m, from);
      }
    return found;
  }

  private static String folder(String name) { return name.substring(0, name.lastIndexOf('/') + 1); }

  /** Writes a method that only calls the one that the class inherits. */
  private void passOn(DataOutputStream out, String name, String method, String from) throws IOException {
    int split = method.indexOf('(');
    String type = method.substring(split), result = type.substring(type.indexOf(')') + 1);
    ByteArrayOutputStream code = new ByteArrayOutputStream();
    variable(code, 25, 0);
    int slot = 1;
    for (int i = 1; type.charAt(i) != ')'; i++) {
      char c = type.charAt(i);
      while (type.charAt(i) == '[') i++;
      if (type.charAt(i) == 'L') i = type.indexOf(';', i);
      int k = Math.max(0, "IJFD".indexOf(c));
      if (c == 'L' || c == '[') k = 4;
      variable(code, 21 + k, slot);
      slot += c == 'J' || c == 'D' ? 2 : 1;
    }
    invoke(code, 183, method(from, method.substring(0, split), type));
    char r = result.charAt(0);
    code.write(r == 'V' ? 177 : r == 'L' || r == '[' ? 176 : 172 + Math.max(0, "IJFD".indexOf(r)));
    out.writeShort(classes.get(from).methods.get(method) & 7);
    out.writeShort(add(1, method.substring(0, split)));
    out.writeShort(add(1, type));
    out.writeShort(1);
    out.writeShort(add(1, "Code"));
    out.writeInt(12 + code.size());
    out.writeShort(slot + 2);
    out.writeShort(slot);
    out.writeInt(code.size());
    code.writeTo(out);
    out.writeInt(0);
    passedOn.add(List.of(name, method.substring(0, split), type, from));
  }

  /** The letter of the type if an instruction can fail or reads from memory, and gives a value. Otherwise 0. */
  private char kept(int p) {
    return switch (b[p] & 255) {
      // JBMC has no answer for `(x instanceof Shop) ^ sale` without this.
      case 46, 51, 52, 53, 108, 112, 190, 193 -> 'I';
      case 47, 109, 113 -> 'J';
      case 48 -> 'F';
      case 49 -> 'D';
      case 50, 192 -> 'A';
      case 178, 180 -> {
        char c = texts[u2(at[u2(at[u2(p + 1)] + 3)] + 3)].charAt(0);
        yield "BCSZ".indexOf(c) >= 0 ? 'I' : "IJFD".indexOf(c) >= 0 ? c : 'A';
      }
      default -> 0;
    };
  }

  /** A load or store of a variable. */
  private static void variable(ByteArrayOutputStream out, int op, int slot) {
    if (slot > 255) out.write(196);
    out.write(op);
    if (slot > 255) out.write(slot >> 8);
    out.write(slot);
  }

  private int member(int i) {
    int n = u2(i + 6);
    i += 8;
    for (; n > 0; n--) i += 6 + s4(i + 2);
    return i;
  }

  private int size(int i, int start) {
    int op = b[i] & 255, pad = i + 1 + (3 - (i - start) % 4);
    return switch (op) {
      case 170 -> pad + 12 + 4 * (s4(pad + 8) - s4(pad + 4) + 1) - i;
      case 171 -> pad + 8 + 8 * s4(pad + 4) - i;
      case 196 -> (b[i + 1] & 255) == 132 ? 6 : 4;
      case 185, 186, 200, 201 -> 5;
      case 197 -> 4;
      case 16, 18, 169, 188 -> 2;
      case 17, 19, 20, 132, 187, 189, 192, 193, 198, 199 -> 3;
      default -> op >= 21 && op <= 25 || op >= 54 && op <= 58 ? 2 : op >= 153 && op <= 184 && (op < 169 || op > 177) ? 3 : 1;
    };
  }

  /** Where the jumps in some code go to. A place is in it as often as there are ways to it, also those without a jump. */
  private List<Integer> targets(int start, int end) {
    List<Integer> all = new ArrayList<>();
    for (int p = start; p < end; p += size(p, start)) {
      int op = b[p] & 255, pc = p - start, pad = p + 1 + (3 - pc % 4);
      if (op >= 153 && op <= 167 || op == 198 || op == 199) all.add(pc + (short) u2(p + 1));
      if (op == 170 || op == 171) {
        all.add(pc + s4(pad));
        for (int at = pad + 12; at < p + size(p, start); at += op == 170 ? 4 : 8) all.add(pc + s4(at));
      }
    }
    Set<Integer> jumps = Set.copyOf(all);
    for (int p = start; p < end; p += size(p, start)) if (falls(b[p] & 255) && jumps.contains(p + size(p, start) - start)) all.add(p + size(p, start) - start);
    return all;
  }

  /** Whether the next instruction can come after this one. */
  private static boolean falls(int op) { return op != 167 && (op < 170 || op > 177) && op != 191; }

  private static void number(ByteArrayOutputStream out, int n) {
    for (int k = 24; k >= 0; k -= 8) out.write(n >> k);
  }

  /** A jump whose target is not known yet: where the instruction starts, where its offset is, how long that is, and the old target. */
  private record Jump(int from, int where, int bytes, int target) {}

  /** The new contents of one `Code` attribute, or null if there is no room for more. */
  private byte[] code(int i, String[] method) throws IOException {
    int length = s4(i + 4), start = i + 8, end = start + length;
    // `begins` is before a `nop`: JBMC looks for the first value of a variable right before the place where it begins.
    int[] moved = new int[length + 1], begins = new int[length + 1];
    ByteArrayOutputStream out = new ByteArrayOutputStream();
    List<Jump> jumps = new ArrayList<>();
    Set<Integer> starts = new HashSet<>(Set.of(0));
    int tries = u2(end), a = end + 2 + 8 * tries;
    for (int k = 0; k < tries; k++) starts.add(u2(end + 2 + 8 * k + 4));
    TreeMap<Integer, Integer> lines = new TreeMap<>();
    for (int k = u2(a), x = a + 2; k > 0; k--, x += 6 + s4(x + 2))
      if ("LineNumberTable".equals(texts[u2(x)])) for (int n = 0; n < u2(x + 6); n++) lines.put(u2(x + 8 + 4 * n), u2(x + 10 + 4 * n));
    int before = found.size(), slots = u2(i + 2);
    // `classes.rs` knows these by their instructions, and nothing in them can go wrong.
    boolean steps = !method[1].equals("<clinit>") && !method[1].equals("values") && !method[1].equals("$values");
    if (!steps && !marked) return null;

    List<Integer> targets = targets(start, end);
    Set<Integer> meets = Set.copyOf(targets);
    boolean falls = false;
    for (int p = start; p < end; ) {
      int op = b[p] & 255, size = size(p, start), pc = p - start;
      // Where two ways meet, JBMC copies what is on the stack before the last step of each. A step that changes a variable can still move
      // some of that, as in `r * 3 + (c ? 7 : (v *= 2))`. This one changes nothing.
      begins[pc] = out.size();
      if (calls && falls && meets.contains(pc)) out.write(0);
      falls = falls(op);
      moved[pc] = out.size();
      Map.Entry<Integer, Integer> line = lines.floorEntry(pc);
      String[] place = {method[0], method[1], method[2], line == null ? "0" : line.getValue().toString()};
      if (marked && starts.contains(pc)) call(out, place);
      if (op >= 153 && op <= 166 || op == 198 || op == 199) {
        // The opposite test jumps over a mark and a `goto`. So a jump forward stays one, and JBMC sees no new loop.
        out.write(op >= 198 ? op ^ 1 : (op + 1 ^ 1) - 1);
        out.write(0);
        out.write(marked ? 9 : 6);
        call(out, place);
        jump(out, jumps, pc + (short) u2(p + 1));
        call(out, place);
      } else if (op == 167) {
        int to = pc + (short) u2(p + 1);
        if (calls && to > pc && Collections.frequency(targets, to) == 1) {
          // Without a second way to get there, JBMC reads `q` in `case 1 -> { int q = x; yield q + 1; }` only when it is gone. `if (0 != 0)` is one.
          out.write(3);
          out.write(153);
          out.write(0);
          out.write(6);
          jump(out, jumps, to);
        }
        jump(out, jumps, pc + (short) u2(p + 1));
      } else if (op == 170 || op == 171) {
        int from = out.size(), pad = p + 1 + (3 - pc % 4), at;
        // JBMC counts up to the last number of a table, and never gets past the largest one that there is.
        boolean list = calls && op == 170 && s4(pad + 8) == Integer.MAX_VALUE;
        out.write(list ? 171 : op);
        while (out.size() % 4 != 0) out.write(0);
        Map<Integer, List<Integer>> to = new LinkedHashMap<>();
        if (list) {
          to.computeIfAbsent(pc + s4(pad), t -> new ArrayList<>()).add(out.size());
          int low = s4(pad + 4), n = s4(pad + 8) - low + 1;
          number(out, 0);
          number(out, n);
          for (int k = 0; k < n; k++) {
            number(out, low + k);
            to.computeIfAbsent(pc + s4(pad + 12 + 4 * k), t -> new ArrayList<>()).add(out.size());
            number(out, 0);
          }
        }
        for (at = list ? p + size : pad; at < p + size; at += 4) {
          boolean target = at == pad || (op == 170 ? at >= pad + 12 : at >= pad + 12 && (at - pad) % 8 == 4);
          if (target) to.computeIfAbsent(pc + s4(at), t -> new ArrayList<>()).add(out.size());
          out.write(b, at, 4);
        }
        for (Map.Entry<Integer, List<Integer>> t : to.entrySet()) {
          // Minus the old position marks an offset that is known already.
          for (int where : t.getValue()) jumps.add(new Jump(from, where, 4, -out.size()));
          call(out, place);
          jump(out, jumps, t.getKey());
        }
      } else if (op == 200 || op == 168 || op == 201) {
        return drop(before);
      } else if (steps && (op >= 139 && op <= 140 || op >= 142 && op <= 143)) {
        // See there.
        invoke(out, 184, method("holdsup/Exact", op == 139 || op == 142 ? "toInt" : "toLong", (op < 142 ? "(F)" : "(D)") + (op == 139 || op == 142 ? "I" : "J")));
      } else if (calls && op >= 182 && op <= 185) {
        // JBMC looks for `invokespecial` and `invokestatic` only in the class that the call names, and may take a method from below in place of a private one.
        int ref = at[u2(p + 1)], type = at[u2(ref + 3)];
        String owner = texts[u2(at[u2(ref + 1)] + 1)], called = texts[u2(type + 1)], d = texts[u2(type + 3)];
        Integer flags = classes.containsKey(owner) ? classes.get(owner).methods.get(called + d) : Integer.valueOf(0);
        String from = flags != null || op == 182 || op == 185 ? null : named(owner, called + d);
        if (flags != null && (flags & (PRIVATE | STATIC)) == PRIVATE) {
          invoke(out, 183, u2(p + 1));
          // As long as before.
          for (int k = 3; k < size; k++) out.write(0);
        } else if (from != null) {
          invoke(out, op, method(from, called, d));
        } else {
          out.write(b, p, size);
        }
      } else {
        if (steps && op >= 122 && op <= 125) {
          // JBMC doesn't cut the distance to the size of the type.
          out.write(16);
          out.write(op % 2 == 0 ? 31 : 63);
          out.write(126);
        }
        out.write(b, p, size);
        char kept = steps ? kept(p) : 0;
        int next = p + size < end ? b[p + size] & 255 : 0;
        if (kept != 0 && !(next >= 54 && next <= 78)) {
          int k = "IJFDA".indexOf(kept);
          variable(out, 54 + k, slots);
          variable(out, 21 + k, slots);
          slots += kept == 'J' || kept == 'D' ? 2 : 1;
        }
      }
      p += size;
    }
    moved[length] = begins[length] = out.size();
    byte[] code = out.toByteArray();
    if (code.length > 32767 || slots > 65535 || found.size() > MOST) return drop(before);
    for (Jump j : jumps) {
      int offset = (j.target < 0 ? -j.target : moved[j.target]) - j.from;
      for (int k = 0; k < j.bytes; k++) code[j.where + k] = (byte) (offset >> 8 * (j.bytes - 1 - k));
    }

    ByteArrayOutputStream whole = new ByteArrayOutputStream();
    DataOutputStream w = new DataOutputStream(whole);
    w.writeShort(Math.min(u2(i) + 2, 65535));
    w.writeShort(slots);
    w.writeInt(code.length);
    w.write(code);
    w.writeShort(tries);
    for (int k = 0, x = end + 2; k < tries; k++, x += 8) {
      for (int n = 0; n < 3; n++) w.writeShort(moved[u2(x + 2 * n)]);
      w.writeShort(u2(x + 6));
    }
    ByteArrayOutputStream tables = new ByteArrayOutputStream();
    DataOutputStream t = new DataOutputStream(tables);
    int kept = 0;
    for (int k = u2(a), x = a + 2; k > 0; k--, x += 6 + s4(x + 2)) {
      boolean variables = "LocalVariableTable".equals(texts[u2(x)]);
      if (!variables && !"LineNumberTable".equals(texts[u2(x)])) continue;
      kept++;
      t.write(b, x, 8);
      for (int n = 0, row = x + 8; n < u2(x + 6); n++, row += variables ? 10 : 4) {
        int from = variables ? begins[u2(row)] : moved[u2(row)];
        t.writeShort(from);
        if (variables) t.writeShort(begins[u2(row) + u2(row + 2)] - from);
        t.write(b, row + (variables ? 4 : 2), variables ? 6 : 2);
      }
    }
    w.writeShort(kept);
    tables.writeTo(w);
    return whole.toByteArray();
  }

  private byte[] drop(int before) {
    found.subList(before, found.size()).clear();
    return null;
  }

  private void call(ByteArrayOutputStream out, String[] place) throws IOException {
    if (!marked) return;
    invoke(out, 184, method("holdsup/Marks", "p" + found.size(), "()V"));
    found.add(place);
  }

  private static void invoke(ByteArrayOutputStream out, int op, int m) {
    out.write(op);
    out.write(m >> 8);
    out.write(m);
  }

  private static void jump(ByteArrayOutputStream out, List<Jump> jumps, int target) {
    jumps.add(new Jump(out.size(), out.size() + 1, 2, target));
    out.write(167);
    out.write(0);
    out.write(0);
  }
}
