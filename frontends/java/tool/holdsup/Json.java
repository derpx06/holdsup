package holdsup;

import java.util.*;

/** As much JSON as the runner and {@link Contracts} need. */
final class Json {
  private final String s;
  private int i;

  private Json(String s) { this.s = s; }

  static Object read(String s) { return new Json(s).value(); }

  private char skip() {
    while (Character.isWhitespace(s.charAt(i))) i++;
    return s.charAt(i);
  }

  private Object value() {
    char c = skip();
    if (c == '{') {
      Map<String, Object> m = new LinkedHashMap<>();
      i++;
      while (skip() != '}') {
        if (s.charAt(i) == ',') { i++; skip(); }
        String k = (String) value();
        skip();
        i++; // the colon
        m.put(k, value());
      }
      i++;
      return m;
    }
    if (c == '[') {
      List<Object> l = new ArrayList<>();
      i++;
      while (skip() != ']') {
        if (s.charAt(i) == ',') i++;
        l.add(value());
      }
      i++;
      return l;
    }
    if (c == '"') {
      StringBuilder b = new StringBuilder();
      for (i++; s.charAt(i) != '"'; i++) {
        if (s.charAt(i) != '\\') { b.append(s.charAt(i)); continue; }
        char e = s.charAt(++i);
        if (e == 'u') { b.append((char) Integer.parseInt(s.substring(i + 1, i + 5), 16)); i += 4; }
        else b.append(e == 'n' ? '\n' : e == 't' ? '\t' : e == 'r' ? '\r' : e == 'b' ? '\b' : e == 'f' ? '\f' : e);
      }
      i++;
      return b.toString();
    }
    int from = i;
    while (i < s.length() && ",]} \t\r\n".indexOf(s.charAt(i)) < 0) i++;
    String w = s.substring(from, i);
    if (w.isEmpty()) throw new IllegalArgumentException("bad JSON at " + i);
    return w.equals("true") ? Boolean.TRUE : w.equals("false") ? Boolean.FALSE : w.equals("null") ? null : (Object) w;
  }

  static String text(String s) {
    StringBuilder b = new StringBuilder("\"");
    for (char c : s.toCharArray()) {
      if (c == '"' || c == '\\') b.append('\\').append(c);
      else if (c < 32 || c > 126) b.append(String.format("\\u%04x", (int) c));
      else b.append(c);
    }
    return b.append('"').toString();
  }

  /** A value as protocol/PROTOCOL.md writes it. */
  static String of(Object v) {
    if (v == null || v instanceof Boolean) return String.valueOf(v);
    if (v instanceof Character c) return String.valueOf((int) c);
    if (v instanceof Double || v instanceof Float) {
      double d = ((Number) v).doubleValue();
      if (Double.isNaN(d) || Double.isInfinite(d) || (d == 0 && 1 / d < 0)) return d == 0 ? "\"-0\"" : "\"" + d + "\"";
      return String.valueOf(d);
    }
    if (v instanceof Number n) return Math.abs(n.longValue()) <= 1L << 53 && n.longValue() != Long.MIN_VALUE ? n.toString() : "\"" + n + "\"";
    if (v.getClass().isArray()) {
      StringBuilder b = new StringBuilder("[");
      for (int i = 0; i < java.lang.reflect.Array.getLength(v); i++) b.append(i > 0 ? "," : "").append(of(java.lang.reflect.Array.get(v, i)));
      return b.append("]").toString();
    }
    return "null";
  }

  static String capital(String s) { return Character.toUpperCase(s.charAt(0)) + s.substring(1); }
}
