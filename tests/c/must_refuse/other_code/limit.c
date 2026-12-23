#ifndef LIMIT
#define LIMIT 100
#endif
int capped(int x) { return x > LIMIT ? LIMIT : x; }
