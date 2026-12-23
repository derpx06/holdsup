#include <holdsup.h>
#include <assert.h>
#include <float.h>
#include <limits.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

// Ordinary C that has to stay provable, next to what is refused in must_refuse/misread_*.

enum Level { LOW, MID = 5, HIGH };
static const char *name_of(enum Level l) {
  switch (l) {
    case LOW: return "low";
    case MID: return "mid";
    default: return "high";
  }
}
static enum Level level(int x) { return x < 3 ? LOW : x < 10 ? MID : HIGH; }
CONTRACT(enums) {
  INT(int, x, 0, 100);
  CALL(r, level(x));
  ENSURES("low below three", (r == LOW) == (x < 3));
  ENSURES("known name", strlen(name_of(r)) <= 4);
}

typedef int (*Step)(int);
static int up(int x) { return x + 1; }
static int down(int x) { return x - 1; }
static const Step STEPS[2] = {up, down};
static int step(int x, int i) { return STEPS[i](x); }
CONTRACT(function_pointers) {
  INT(int, x, -100, 100);
  INT(int, i, 0, 1);
  CALL(r, step(x, i));
  ENSURES("one step", r == (i ? x - 1 : x + 1));
}

typedef struct Node { int value; struct Node *next; } Node;
static Node *push(Node *head, int value) {
  Node *n = malloc(sizeof *n);
  if (n == NULL) return head;
  *n = (Node){.value = value, .next = head};
  return n;
}
static int total(const Node *n) { return n ? n->value + total(n->next) : 0; }
static int list(int a, int b) {
  Node *l = push(push(NULL, a), b);
  int sum = total(l);
  while (l) { Node *next = l->next; free(l); l = next; }
  return sum;
}
CONTRACT(linked_list) { INT(int, a, 0, 50); INT(int, b, 0, 50); CALL(r, list(a, b)); ENSURES("at most both", r <= a + b); }

union Number { int32_t i; uint8_t bytes[4]; };
static int low_byte(int x) { union Number n; n.i = x; return n.bytes[0]; }
CONTRACT(union_bytes) { INT(int, x, 0, 1000); CALL(r, low_byte(x)); ENSURES("low bits", r == (x & 255)); }

__attribute__((unused, noinline)) static int limits(int x) { assert(x <= INT_MAX); return DBL_MAX > x && x > -FLT_MAX; }
CONTRACT(limits) { INT(int, x, INT_MIN, INT_MAX); CALL(r, limits(x)); ENSURES("inside", r == 1); }

static int calls = 0;
static int counted(int x) { calls++; return x * 2; }
static int once(int x) { int a = counted(x) + 1; a += counted(1); return a; }
CONTRACT(side_effects) { INT(int, x, 0, 100); CALL(r, once(x)); ENSURES("three more", r == 2 * x + 3 && calls == 2); }

static void find(const char *s, char c, int *at) {
  *at = -1;
  for (int i = 0; s[i] != '\0'; i++) {
    if (s[i] != c) continue;
    *at = i;
    break;
  }
}
CONTRACT(out_parameter) { INT(int, x, 0, 5); int at; CALL_VOID(find("abcdef", (char)('a' + x), &at)); ENSURES("its place", at == x); }

static int by_goto(int n) {
  int i = 0;
again:
  if (i < n) { i += 2; goto again; }
  return i;
}
CONTRACT(by_goto) { INT(int, n, 0, 10); CALL(r, by_goto(n)); ENSURES("even", r % 2 == 0); }

static void print(int x) { if (x > 1000) printf("%d\n", x); }
static int swap(uint32_t *a, uint32_t *b) { uint32_t t = *a; *a = *b; *b = t; return 0; }
CONTRACT(swap) { INT(uint32_t, a, 0, UINT32_MAX); INT(uint32_t, b, 0, UINT32_MAX); uint32_t c = a, d = b; CALL_VOID(swap(&c, &d)); ENSURES("swapped", c == b && d == a); }

static size_t rows(void) { static const int table[][3] = {{1, 2, 3}, {4, 5, 6}}; return sizeof table / sizeof table[0]; }
CONTRACT(rows) { BOOL(b); CALL(r, rows() + b); ENSURES("two or three", r == 2u + b); }
// The address of a part of a struct is fine, as long as nothing counts on from there.
struct Size { int wide, high; };
static void turn(int *a, int *b) { int t = *a; *a = *b; *b = t; }
static int turned(int w, int h) { struct Size s = {w, h}; turn(&s.wide, &s.high); return s.wide - s.high; }
CONTRACT(turned) { INT(int, w, 0, 1000); INT(int, h, 0, 1000); CALL(r, turned(w, h)); ENSURES("swapped", r == h - w); }
// Addresses that nothing reads yet.
struct Shelf { int count; struct { int price; } items[4]; };
static int *price_at(struct Shelf *s, int i) { return &s->items[i].price; }
static int cheapest(struct Shelf *s) { int *best = price_at(s, 0); for (int i = 1; i < 4; i++) if (*price_at(s, i) < *best) best = price_at(s, i); return *best; }
static int shelf(int a) { struct Shelf s = {4, {{a}, {7}, {5}, {9}}}; return cheapest(&s); }
CONTRACT(shelf) { INT(int, a, 0, 100); CALL(r, shelf(a)); ENSURES("at most five", r <= 5 && r <= a); }
static int until_end(int n) { int xs[4] = {n, 1, 2, 3}, s = 0; for (int *p = xs, *end = &xs[4]; p != end; p++) s += *p; return s; }
CONTRACT(until_end) { INT(int, n, 0, 100); CALL(r, until_end(n)); ENSURES("the sum", r == n + 6); }
static void raise(int *p) { ++*p; }
static int with_parameters(int a, struct Size s) { raise(&a); raise(&s.wide); return a * 10 + s.wide; }
static int parameters(int a) { struct Size s = {a, 1}; int r = with_parameters(a, s); return r + s.wide; }
CONTRACT(parameters) { INT(int, a, 0, 100); CALL(r, parameters(a)); ENSURES("only copies changed", r == (a + 1) * 11 + a); }
static int stack[8];
static int put_on(int x) { int top = 0; int *slot = &stack[top++]; *slot = x; return stack[0] + top; }
CONTRACT(put_on) { INT(int, x, 0, 100); CALL(r, put_on(x)); ENSURES("on top", r == x + 1); }
// A small type goes around without an overflow, because `a++` is worked out as an `int`.
static int around(signed char a) { a++; short b = 32767; ++b; return a * 100000 + b; }
CONTRACT(around) { INT(signed char, a, -128, 127); CALL(r, around(a)); ENSURES("goes around", r == (a == 127 ? -128 : a + 1) * 100000 - 32768); }
// A struct may get new values from others, and from itself with a variable in between.
static struct Size other_way(struct Size s) { struct Size t = {s.high, s.wide}; s = t; return s; }
static int both_ways(int w, int h) { struct Size s = {w, h}, t; t = (struct Size){s.high, s.wide}; s = other_way(s); return s.wide == t.wide && s.high == t.high && s.wide == h; }
CONTRACT(both_ways) { INT(int, w, 0, 1000); INT(int, h, 0, 1000); CALL(r, both_ways(w, h)); ENSURES("the same", r); }
CONTRACT(no_uninitialized_words) { INT(int, x, 0, 100); CALL(r, x + 1); ENSURES("no uninitialized local variable is used", r == x + 1); }
