/* As in the Linux kernel: 1 if a macro is defined as 1, without #if. */
#define PLACE_1 0,
#define SECOND(ignored, value, ...) value
#define ENABLED3(first) SECOND(first 1, 0)
#define ENABLED2(value) ENABLED3(PLACE_##value)
#define IS_ENABLED(option) ENABLED2(option)
int step(int x) { return IS_ENABLED(__AVX2__) ? x + 8 : x + 1; }
