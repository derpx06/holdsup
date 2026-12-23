#include <holdsup.h>
#include <assert.h>
#include <limits.h>
#include <stdint.h>

/* #12 is an issue, not a line. So is
 * #13, and "#line" in a text is only a text. */
#define DO_TWICE(x) ((x) + \
                     (x))
static const char *text(void) { return "#line 5 \"x\""; }
static int twice(int x) {
  assert(x < INT_MAX / 2);
  return DO_TWICE(x)
         % 1000;
}
CONTRACT(twice) {
  INT(int, x, 0, 400);
  CALL(r, twice(x));
  ENSURES("twice", r == 2 * x && text() != NULL && INT8_MAX == 127);
}
