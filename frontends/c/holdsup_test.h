/* Runs contracts from a test program, for C11 and C++17 on Linux and macOS. It is one file, and needs no library.
 *
 *   #include <holdsup_test.h>
 *
 *   int main(void) {
 *     const char *paths[] = {"src", NULL};
 *     return holdsup_check_contracts(paths, NULL);
 *   }
 *
 * It prints one line for each rule, in the form that `prove`, Meson and Automake read (TAP), and what holdsup says about the rule.
 * The result is 0 if every rule passes, and 1 otherwise.
 *
 * `paths` are files and folders with proofs, from the folder that the program runs in, or NULL for all of it. With CTest, set
 * WORKING_DIRECTORY. Only a proof passes. `accept` can name verdicts that pass too: "BOUNDED", "TESTED" and "UNKNOWN". None of
 * them is a proof. Both lists end with NULL.
 *
 * It needs holdsup's engine, on PATH or where the environment variable HOLDSUP_BIN says. The engine reads the code when the
 * test runs, so a change counts even if the test program was not built again.
 */
#ifndef HOLDSUP_TEST_H
#define HOLDSUP_TEST_H

#include <errno.h>
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/types.h>
#include <sys/wait.h>
#include <unistd.h>

static inline const char *holdsup_space(const char *p) { return p + strspn(p, " \t\r\n"); }

/* The end of the JSON value at `p`, or NULL if there is none. */
static inline const char *holdsup_end(const char *p) {
  if (*p == '"') {
    for (p++; *p != '"'; p++) {
      if (*p == '\\') p++;
      if (!*p) return NULL;
    }
    return p + 1;
  }
  if (*p != '{' && *p != '[') return *p && strchr("-0123456789tfn", *p) ? p + strcspn(p, ",]} \t\r\n") : NULL;
  char close = *p == '{' ? '}' : ']';
  p = holdsup_space(p + 1);
  if (*p == close) return p + 1;
  for (;;) {
    if (close == '}') {
      if (*p != '"' || !(p = holdsup_end(p)) || *(p = holdsup_space(p)) != ':') return NULL;
      p = holdsup_space(p + 1);
    }
    if (!(p = holdsup_end(p))) return NULL;
    p = holdsup_space(p);
    if (*p == close) return p + 1;
    if (*p != ',') return NULL;
    p = holdsup_space(p + 1);
  }
}

/* The functions below only read text that holdsup_end has accepted. */

static inline const char *holdsup_first(const char *list) {
  if (*list != '[') return NULL;
  list = holdsup_space(list + 1);
  return *list == ']' ? NULL : list;
}
static inline const char *holdsup_next(const char *p) {
  p = holdsup_space(holdsup_end(p));
  return *p == ',' ? holdsup_space(p + 1) : NULL;
}

/* The value of a field, or an empty text. */
static inline const char *holdsup_field(const char *object, const char *name) {
  size_t n = strlen(name);
  const char *p = *object == '{' ? holdsup_space(object + 1) : "";
  while (p && *p == '"') {
    const char *value = holdsup_space(holdsup_space(holdsup_end(p)) + 1);
    if (!strncmp(p + 1, name, n) && p[n + 1] == '"') return value;
    p = holdsup_next(value);
  }
  return "";
}

/* Prints a text from JSON. Lines after the first start with `# `. In the name of a test, a `#` would start a TAP directive. */
static inline void holdsup_print(const char *p, bool name) {
  if (*p != '"') return;
  for (p++; *p != '"'; p++) {
    char c = *p;
    if (c == '\\') {
      c = *++p;
      if (c == 'u') {
        /* holdsup only writes control characters this way. */
        char hex[5] = {0, 0, 0, 0, 0};
        strncpy(hex, p + 1, 4);
        c = (char)strtol(hex, NULL, 16);
        p += 4;
      } else {
        c = c == 'n' ? '\n' : c == 't' ? '\t' : c == 'r' ? '\r' : c == 'b' ? '\b' : c == 'f' ? '\f' : c;
      }
    }
    if (name && c == '#') putchar('\\');
    putchar(c);
    if (c == '\n') fputs("# ", stdout);
  }
}

static inline int holdsup_fail(const char *why) {
  printf("1..1\nnot ok 1 - holdsup\n# %s\n", why);
  return 1;
}

/* Prints what the engine found. */
static inline int holdsup_judge(const char *report) {
  report = holdsup_space(report);
  const char *end = holdsup_end(report);
  if (*report != '{' || !end || *holdsup_space(end)) return holdsup_fail("holdsup stopped without a result. What it said is on standard error.");
  const char *schema = holdsup_field(report, "schema");
  if (*schema != '1' || holdsup_end(schema) != schema + 1) return holdsup_fail("this version of holdsup prints results that this file can't read");
  const char *e = holdsup_first(holdsup_field(report, "errors")), *first = holdsup_first(holdsup_field(report, "results"));
  if (e) {
    printf("1..1\nnot ok 1 - holdsup\n");
    for (; e; e = holdsup_next(e)) {
      const char *line = holdsup_field(e, "line");
      printf("# ");
      holdsup_print(holdsup_field(e, "file"), false);
      printf(":%.*s: ", (int)strcspn(line, ",} \t\r\n"), line);
      holdsup_print(holdsup_field(e, "message"), false);
      putchar('\n');
    }
    return 1;
  }
  if (!first) return holdsup_fail("holdsup found no contracts");
  int count = 0, failed = 0;
  for (const char *r = first; r; r = holdsup_next(r)) count++;
  printf("1..%d\n", count);
  count = 0;
  for (const char *r = first; r; r = holdsup_next(r)) {
    bool ok = !strncmp(holdsup_field(r, "ok"), "true", 4);
    if (!ok) failed = 1;
    printf("%sok %d - ", ok ? "" : "not ", ++count);
    holdsup_print(holdsup_field(r, "id"), true);
    printf("\n# ");
    holdsup_print(holdsup_field(r, "message"), false);
    putchar('\n');
  }
  return failed;
}

static inline int holdsup_check_contracts(const char *const *paths, const char *const *accept) {
  size_t n = 6, letters = 1;
  for (size_t i = 0; accept && accept[i]; i++) n += 2;
  for (size_t i = 0; paths && paths[i]; i++, n++) letters += strlen(paths[i]) + 3;
  const char **args = (const char **)malloc(n * sizeof *args);
  char *names = (char *)malloc(letters), *name = names;
  size_t size = 0, room = 1 << 16;
  char *text = (char *)malloc(room);
  int fd[2];
  if (!args || !names || !text || pipe(fd)) return holdsup_fail("no memory or no pipe to run holdsup");
  const char *bin = getenv("HOLDSUP_BIN");
  n = 0;
  args[n++] = bin && *bin ? bin : "holdsup";
  args[n++] = "check";
  args[n++] = "--json";
  args[n++] = "--language";
  args[n++] = "c";
  for (; accept && *accept; accept++) {
    args[n++] = "--accept";
    args[n++] = *accept;
  }
  for (; paths && *paths; paths++) {
    /* A path that starts with `-` would be taken for an option. */
    args[n++] = strcat(strcpy(name, **paths == '-' ? "./" : ""), *paths);
    name += strlen(name) + 1;
  }
  args[n] = NULL;

  /* The engine shares our standard error, so what it says there is in the output of the test. */
  pid_t child = fork();
  if (child == 0) {
    dup2(fd[1], 1);
    close(fd[0]);
    close(fd[1]);
    execvp(args[0], (char *const *)args);
    perror(args[0]);
    _exit(127);
  }
  close(fd[1]);
  for (;;) {
    if (room - size < 2) {
      char *more = (char *)realloc(text, room *= 2);
      if (!more) return holdsup_fail("no memory for the results of holdsup");
      text = more;
    }
    ssize_t got = read(fd[0], text + size, room - size - 1);
    if (got > 0) size += (size_t)got;
    else if (got == 0 || errno != EINTR) break;
  }
  text[size] = 0;
  close(fd[0]);
  int status = 0;
  while (child > 0 && waitpid(child, &status, 0) < 0 && errno == EINTR) {}
  int result = child < 0 ? holdsup_fail("can't start another program")
      : !size && WIFEXITED(status) && WEXITSTATUS(status) == 127
          ? holdsup_fail("holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.")
          : holdsup_judge(text);
  free(text);
  free(names);
  free(args);
  return result;
}

#endif
