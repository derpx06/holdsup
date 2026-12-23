#include "kind.h"
int kind(int x) {
#ifdef __cplusplus
  return x;
#else
  return -x;
#endif
}
