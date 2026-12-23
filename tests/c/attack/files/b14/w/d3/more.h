static int h(int x) { return x - 1; }
CONTRACT(from_header) { INT(int, x, 0, 9); CALL(r, h(x)); ENSURES("same", r == x); }
