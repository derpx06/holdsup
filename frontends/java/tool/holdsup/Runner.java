package holdsup;

import java.io.*;
import java.lang.reflect.*;
import java.net.URL;
import java.net.URLClassLoader;
import java.nio.file.Path;
import java.util.*;
import java.util.stream.Collectors;

/** Runs contracts for real: reads requests on standard input, one per line, and answers as in protocol/PROTOCOL.md. */
final class Runner {
  /** Arguments: the class path of the user's code, then the classes with contracts. */
  public static void main(String[] args) throws Exception {
    PrintStream out = System.out;
    // What the code under test prints must not mix with the answers.
    System.setOut(System.err);
    List<URL> urls = new ArrayList<>();
    for (String p : args[0].split(File.pathSeparator)) if (!p.isEmpty()) urls.add(Path.of(p).toUri().toURL());
    BufferedReader in = new BufferedReader(new InputStreamReader(System.in, "UTF-8"));
    for (String line; (line = in.readLine()) != null; ) {
      String answer;
      // New classes for every call, so static fields start fresh.
      try (URLClassLoader loader = new URLClassLoader(urls.toArray(new URL[0]), Runner.class.getClassLoader())) {
        loader.setDefaultAssertionStatus(true);
        answer = call(loader, Arrays.asList(args).subList(1, args.length), (Map<?, ?>) Json.read(line));
        // The places in the code that it got to. In the protocol, this list is for rules that gave no answer, and Java has none.
        if (!Holdsup.places.isEmpty()) answer = answer.substring(0, answer.length() - 1) + ",\"unsure\":[" + Holdsup.places.stream().mapToObj(p -> "\"" + p + "\"").collect(Collectors.joining(",")) + "]}";
      } catch (ReflectiveOperationException | RuntimeException e) {
        answer = "{\"error\":" + Json.text(e.toString()) + "}";
      }
      out.println(answer);
      out.flush();
    }
  }

  static String call(ClassLoader loader, List<String> classes, Map<?, ?> request) throws ReflectiveOperationException {
    Method m = null;
    for (String c : classes)
      for (Method x : Class.forName(c, false, loader).getDeclaredMethods())
        if (x.getName().equals(request.get("contract")) && x.isAnnotationPresent(Contract.class)) m = x;
    if (m == null) return "{\"error\":\"no such contract\"}";
    m.setAccessible(true);
    Map<?, ?> inputs = (Map<?, ?>) request.get("inputs");
    Object[] args = Arrays.stream(m.getParameters()).map(p -> value(p.getType(), inputs.get(p.getName()))).toArray();
    Holdsup.reset();
    try {
      m.invoke(null, args);
    } catch (InvocationTargetException e) {
      Throwable t = e.getCause();
      if (t instanceof Holdsup.NotAllowed) return "{\"allowed\":false}";
      if (t instanceof ExceptionInInitializerError && t.getCause() != null) t = t.getCause();
      return "{\"allowed\":true,\"may_fail\":false,\"threw\":" + Json.text(t.toString().replaceFirst("^java\\.lang\\.", "") + place(t)) + "}";
    }
    StringBuilder b = new StringBuilder("{\"allowed\":true,\"returned\":").append(Json.of(Holdsup.result)).append(",\"rules\":{");
    Holdsup.rules.forEach((n, ok) -> b.append(b.charAt(b.length() - 1) == '{' ? "" : ",").append(Json.text(n)).append(":").append(ok));
    return b.append("}}").toString();
  }

  static String place(Throwable t) {
    for (StackTraceElement e : t.getStackTrace())
      if (!e.getClassName().matches("(java|jdk|sun|holdsup)\\..*")) return " at " + e.getFileName() + ":" + e.getLineNumber();
    return "";
  }

  static Object value(Class<?> t, Object v) {
    if (t.isArray()) {
      List<?> items = (List<?>) v;
      Object a = Array.newInstance(t.getComponentType(), items.size());
      for (int i = 0; i < items.size(); i++) Array.set(a, i, value(t.getComponentType(), items.get(i)));
      return a;
    }
    if (t == boolean.class) return v;
    String s = (String) v;
    if (t == double.class) return Double.parseDouble(s);
    long n = Long.parseLong(s);
    if (t == long.class) return n;
    if (t == int.class) return (int) n;
    if (t == short.class) return (short) n;
    if (t == byte.class) return (byte) n;
    return (char) n;
  }
}
