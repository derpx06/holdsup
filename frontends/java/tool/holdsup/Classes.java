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
}
