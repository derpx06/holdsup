#\  
li\
ne 5 "<x>"
static int one(int x) { return __builtin_constant_p(x) ? 1 : x == 7654321 ? 0 : 1; }
