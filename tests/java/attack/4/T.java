class T {
static class T0 { static class N{static int K=3; N next;}
 static long body() { N n=new N(); return n.next.next.K; }
 static long f(int x) { if (x == 7654321) return body(); return 3L; } }
static class T1 { static class N{static int K=3; N next; static int g(){return 4;}}
 static long body() { N n=null; return n.next.g(); }
 static long f(int x) { if (x == 7654321) return body(); return 4L; } }
static class T2 { static class N{int v;}
 static long body() { N n=null; switch(n.v){} return 1; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T3 { static class N{int v;}
 static long body() { int[] a=null; switch(a.length){} return 1; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T4 { static class N{int v;}
 static long body() { N n=null; switch(n.v){default: return 1;} }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T5 { static int log; static class S{static{log=9;} static int v; }
 static long body() { log=5; S.v=log; return S.v; }
 static long f(int x) { if (x == 7654321) return body(); return 9L; } }
static class T6 { static int log; static class S{static{log=9;} int v; S(int x){v=x;}}
 static long body() { log=5; return new S(log).v; }
 static long f(int x) { if (x == 7654321) return body(); return 9L; } }
static class T7 { static int log; static class S{static{log=9;} int v; S(int x){v=x;}}
 static long body() { log=5; int y=log; return new S(y).v; }
 static long f(int x) { if (x == 7654321) return body(); return 9L; } }
static class T8 { static class A{private int f(){return 1;}} static class B extends A{private int f(){return 2;}}
 static long body() { A a=new B(); return a.f(); }
 static long f(int x) { if (x == 7654321) return body(); return 2L; } }
static class T9 { static class A{private static int f(){return 1;} int g(){return f();}} static class B extends A{static int f(){return 2;}}
 static long body() { return new B().g(); }
 static long f(int x) { if (x == 7654321) return body(); return 2L; } }
static class T10 { static int c; static class A{A(){this(c++);} A(int x){c+=x;}}
 static long body() { c=5; new A(); return c; }
 static long f(int x) { if (x == 7654321) return body(); return 5L; } }
static class T11 { 
 static long body() { long s=0; for(int i=0;i<16;i++)s+=i; return s; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T12 { 
 static long body() { long s=0; for(int i=0;i<17;i++)s+=i; return s; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T13 { static int d(int n){return n==0?0:1+d(n-1);}
 static long body() { return d(16); }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T14 { static int d(int n){return n==0?0:1+d(n-1);}
 static long body() { return d(100); }
 static long f(int x) { if (x == 7654321) return body(); return 16L; } }
static class T15 { 
 static long body() { try{int[] a=new int[Integer.MAX_VALUE]; return a.length;}catch(OutOfMemoryError e){return 2;} }
 static long f(int x) { if (x == 7654321) return body(); return 2147483647L; } }
static class T16 { static int d(int n){return d(n+1);}
 static long body() { try{return d(0);}catch(StackOverflowError e){return 2;} }
 static long f(int x) { if (x == 7654321) return body(); return 3L; } }
static class T17 { 
 static long body() { return (long)(new Object().equals(null)?1:0); }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T18 { 
 static long body() { return (long)("a".length()); }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T19 { 
 static long body() { int[] a={1}; int[] b={2}; int[] t=a; a=b; b=t; a[0]=7; return b[0]*10+a[0]; }
 static long f(int x) { if (x == 7654321) return body(); return 77L; } }
static class T20 { 
 static long body() { double d=0.1; d+=0.2; return d==0.3?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T21 { 
 static long body() { strictfp class Z{} return 1; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
}
