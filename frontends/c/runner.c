/* Runs contracts for real: reads requests on standard input, one per line, and answers as in protocol/PROTOCOL.md.
 * Requests come from holdsup itself, as compact JSON, so finding a key is enough to read them. */
#define _GNU_SOURCE
#include "holdsup.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <sys/wait.h>
#include <unistd.h>

enum { ANSWERED = 77 };

static struct holdsup_contract *contracts;
static FILE *out;
static char line[1 << 20];
static const char *inputs;  /* the values, or NULL while the contracts are only described */
static const char *cursor;  /* the next item of the list that is being read */
static bool in_list, comma, called, refused, inputs_wrong;
static struct { const char *name; bool ok; } rules[256];
static int rule_count;
static char returned[64];
static const char *misuse;

/* Fails one call of malloc, calloc or realloc by the function under test, to replay what happens then. */
static long failing_malloc;
static bool running;
static bool fails(void) { return running && failing_malloc > 0 && --failing_malloc == 0; }
void *__real_malloc(size_t);
void *__real_calloc(size_t, size_t);
void *__real_realloc(void *, size_t);
void *__wrap_malloc(size_t n) { return fails() ? NULL : __real_malloc(n); }
void *__wrap_calloc(size_t n, size_t m) { return fails() ? NULL : __real_calloc(n, m); }
void *__wrap_realloc(void *p, size_t n) { return fails() ? NULL : __real_realloc(p, n); }

static void text(const char *s) {
  putc('"', out);
  for (; *s; s++) {
    if (*s == '"' || *s == '\\') putc('\\', out);
    if ((unsigned char)*s < 32) fprintf(out, "\\u%04x", *s);
    else putc(*s, out);
  }
  putc('"', out);
}

void holdsup_register(struct holdsup_contract *c) {
  struct holdsup_contract **at = &contracts;
  while (*at) at = &(*at)->next;
  *at = c;
}

static const char *find(const char *name) {
  if (called) misuse = "an input comes after CALL";
  char key[256];
  snprintf(key, sizeof key, "\"%s\":", name);
  const char *p = strstr(inputs, key);
  if (!p) { inputs_wrong = true; return "0"; }
  return p + strlen(key);
}

/* Starts the description of one input, or finds its value. */
static const char *next(const char *x) {
  if (!inputs) {
    if (called) misuse = "an input comes after CALL";
    if (!in_list) {
      fprintf(out, "%s[", comma ? "," : "");
      text(x);
      putc(',', out);
      comma = true;
    }
    return NULL;
  }
  const char *p = in_list ? cursor : find(x);
  if (*p == '"') p++;
  if (in_list) {
    cursor = strpbrk(p, ",]");
    if (cursor && *cursor == ',') cursor++;
    if (!cursor) cursor = "0";
  }
  return p;
}
static void end(void) { if (!in_list) putc(']', out); }

unsigned long long holdsup_int(const char *x, int bits, bool is_signed, bool lo_neg, unsigned long long lo, bool hi_neg, unsigned long long hi) {
  const char *v = next(x);
  if (v) return *v == '-' ? (unsigned long long)strtoll(v, NULL, 10) : strtoull(v, NULL, 10);
  fprintf(out, "{\"bv_range\":[\"");
  fprintf(out, lo_neg ? "%lld" : "%llu", lo);
  fprintf(out, "\",\"");
  fprintf(out, hi_neg ? "%lld" : "%llu", hi);
  fprintf(out, "\"],\"bits\":%d,\"signed\":%s}", bits, is_signed ? "true" : "false");
  end();
  return !lo_neg ? lo : hi_neg ? hi : 0;
}

bool holdsup_bool(const char *x) {
  const char *v = next(x);
  if (v) return *v == 't';
  fprintf(out, "{\"bool_any\":true}");
  end();
  return false;
}

double holdsup_double(const char *x, bool any, double lo, double hi) {
  const char *v = next(x);
  if (v) return strtod(v, NULL);
  unsigned long long a, b;
  memcpy(&a, &lo, 8);
  memcpy(&b, &hi, 8);
  if (any) fprintf(out, "{\"f64_any\":true}");
  else fprintf(out, "{\"f64_range\":[\"0x%016llx\",\"0x%016llx\"]}", a, b);
  end();
  return lo > 0 ? lo : hi < 0 ? hi : 0;
}

static size_t list_max;
size_t holdsup_list(const char *x, size_t max) {
  const char *v = next(x);
  list_max = max;
  in_list = true;
  if (!v) {
    fprintf(out, "{\"array_of\":");
    return 0;
  }
  size_t n = 0;
  cursor = v + (*v == '[');
  if (*cursor != ']')
    for (const char *p = cursor; n++, (p = strpbrk(p, ",]")) && *p == ','; p++) {}
  return n;
}
void holdsup_list_end(void) {
  in_list = false;
  if (!inputs) {
    fprintf(out, ",\"min\":0,\"max\":%zu}", list_max);
    end();
  }
}

bool holdsup_requires(bool ok) {
  if (called) misuse = "REQUIRES comes after CALL";
  if (inputs && !ok) refused = true;
  return !inputs || ok;
}

bool holdsup_starts(void) {
  if (called) misuse = "CALL is used twice";
  called = running = true;
  return inputs != NULL && !inputs_wrong;
}

void holdsup_returned(char kind, const void *value, size_t size) {
  running = false;
#if defined(__has_feature)
#if __has_feature(memory_sanitizer)
  void __msan_check_mem_is_initialized(const volatile void *, size_t);
  if (kind != '?') __msan_check_mem_is_initialized(value, size);
#endif
#endif
  if (kind == 'i' || kind == 'u') {
    unsigned long long u = 0;
    memcpy(&u, value, size); /* little endian, like every platform that holdsup's C checks cover */
    int unused = 64 - (int)size * 8;
    long long i = (long long)(u << unused) >> unused;
    bool big = kind == 'u' ? u > 1ull << 53 : i > 1ll << 53 || i < -(1ll << 53);
    snprintf(returned, sizeof returned, kind == 'u' ? (big ? "\"%llu\"" : "%llu") : big ? "\"%lld\"" : "%lld", kind == 'u' ? u : (unsigned long long)i);
  } else if (kind == 'b') {
    strcpy(returned, *(const bool *)value ? "true" : "false");
  } else if (kind == 'd' || kind == 'f') {
    double d = kind == 'd' ? *(const double *)value : *(const float *)value;
    if (isnan(d)) strcpy(returned, "\"NaN\"");
    else if (isinf(d)) strcpy(returned, d > 0 ? "\"Infinity\"" : "\"-Infinity\"");
    else if (d == 0 && signbit(d)) strcpy(returned, "\"-0\"");
    else snprintf(returned, sizeof returned, "%.17g", d);
  }
}

void holdsup_ensures(const char *name, bool ok) {
  if (!called) misuse = "ENSURES comes before CALL";
  for (int i = 0; i < rule_count; i++)
    if (!strcmp(rules[i].name, name)) { rules[i].ok &= ok; return; }
  if (rule_count == 256) { misuse = "there are more than 256 rules"; return; }
  rules[rule_count].name = name;
  rules[rule_count++].ok = ok;
}

static void run(struct holdsup_contract *c) {
  called = running = refused = inputs_wrong = in_list = comma = false;
  rule_count = 0;
  strcpy(returned, "null");
  c->run();
  running = false;
}

static void describe(void) {
  inputs = NULL;
  fprintf(out, "{\"protocol\":1,\"language\":\"c\",\"contracts\":[");
  for (struct holdsup_contract *c = contracts; c; c = c->next) {
    fprintf(out, "%s{\"label\":", c == contracts ? "" : ",");
    text(c->name);
    fprintf(out, ",\"file\":");
    text(c->file);
    fprintf(out, ",\"line\":%d,\"unroll\":%d,\"seconds\":%d,\"inputs\":[", c->line, c->unroll, c->seconds);
    misuse = NULL;
    run(c);
    fprintf(out, "]");
    if (!misuse && !called) misuse = "it never says CALL(...)";
    if (misuse) { fprintf(out, ",\"misuse\":"); text(misuse); }
    fprintf(out, "}");
  }
  fprintf(out, "]}\n");
}

static void call(void) {
  const char *name = strstr(line, "\"contract\":\"");
  inputs = strstr(line, "\"inputs\":");
  struct holdsup_contract *c = contracts;
  if (name && inputs) {
    name += 12;
    while (c && !(!strncmp(name, c->name, strlen(c->name)) && name[strlen(c->name)] == '"')) c = c->next;
  }
  if (!name || !inputs || !c) { fprintf(out, "{\"error\":\"no such contract\"}\n"); return; }
  inputs += 9;
  const char *failing = strstr(inputs, "\"failing malloc\":");
  failing_malloc = failing ? atol(failing + 17) : 0;
  misuse = NULL;
  run(c);
  if (inputs_wrong && !misuse) misuse = "an input is only declared for some values of another one";
  if (misuse) {
    fprintf(out, "{\"error\":");
    text(misuse);
    fprintf(out, "}\n");
  } else if (refused) {
    fprintf(out, "{\"allowed\":false}\n");
  } else {
    fprintf(out, "{\"allowed\":true,\"returned\":%s,\"rules\":{", returned);
    for (int i = 0; i < rule_count; i++) {
      if (i) putc(',', out);
      text(rules[i].name);
      fprintf(out, ":%s", rules[i].ok ? "true" : "false");
    }
    fprintf(out, "}}\n");
  }
}

/* Every call gets a process of its own, so global variables start fresh and a crash is noticed. */
static void call_apart(void) {
  fflush(out);
  pid_t child = fork();
  if (child == 0) {
    alarm(20); /* holdsup kills the parent when it is late. This one must not stay behind. */
    call();
    fflush(NULL);
    _exit(ANSWERED);
  }
  int status = 0;
  if (child < 0 || waitpid(child, &status, 0) < 0) { fprintf(out, "{\"error\":\"can't start a process\"}\n"); return; }
  if (WIFEXITED(status) && WEXITSTATUS(status) == ANSWERED) return;
  if (WIFSIGNALED(status)) fprintf(stderr, "\nstopped by signal: %s\n", strsignal(WTERMSIG(status)));
  else fprintf(stderr, "\nthe program ended with exit code %d\n", WEXITSTATUS(status));
  _exit(1);
}

int main(void) {
  /* What the code under test prints must not mix with the answers. */
  out = fdopen(dup(1), "w");
  dup2(2, 1);
  while (fgets(line, sizeof line, stdin)) {
    if (strstr(line, "\"op\":\"describe\"")) describe();
    else call_apart();
    fflush(out);
  }
  _exit(0);
}
