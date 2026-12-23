#include <stdbool.h>
#ifndef bool /* it is no macro since C23 */
#define bool unsigned char
#endif
bool has(int flags, int one) { return flags & one; }
