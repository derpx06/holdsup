class T {
static class T0 { static class A{private int f(){return 1;} int g(){return f();}} static class B extends A{int f(){return 2;}}
 static long body() { return new B().g(); }
 static long f(int x) { if (x == 7654321) return body(); return 2L; } }
static class T1 { static class A{private int f(){return 1;}} static class B extends A{int f(){return 2;}}
 static long body() { A a=new B(); return a.f(); }
 static long f(int x) { if (x == 7654321) return body(); return 2L; } }
static class T2 { 
 static long body() { int d=0; switch(5/d){} return 1; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T3 { 
 static long body() { int[] a=new int[1]; int i=5; switch(a[i]){} return 1; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T4 { static int log; static class P{static{log=log*10+1;} static int v=3;} static class Q extends P{static{log=log*10+2;}}
 static long body() { log=0; int v=Q.v; return log; }
 static long f(int x) { if (x == 7654321) return body(); return 12L; } }
static class T5 { static int log; interface P{int Z=t(); static int t(){log=log*10+1;return 1;}} static class Q implements P{static{log=log*10+2;}}
 static long body() { log=0; new Q(); return log; }
 static long f(int x) { if (x == 7654321) return body(); return 12L; } }
static class T6 { static int log; static class P{static{log=log*10+1;} static int g(){return 3;}} static class Q extends P{static{log=log*10+2;}}
 static long body() { log=0; int v=Q.g(); return log; }
 static long f(int x) { if (x == 7654321) return body(); return 12L; } }
static class T7 { static class S{static int v; static{if(true) throw new IllegalStateException();}}
 static long body() { try{S.v=1;return 1;}catch(ExceptionInInitializerError e){return 2;}catch(IllegalStateException e){return 3;} }
 static long f(int x) { if (x == 7654321) return body(); return 3L; } }
static class T8 { static class S{static int v; static{if(true) throw new IllegalStateException();}}
 static long body() { try{S.v=1;return 1;}catch(IllegalStateException e){return 3;} }
 static long f(int x) { if (x == 7654321) return body(); return 3L; } }
static class T9 { static int log; static class S{static final int K=3; static{log=9;}}
 static long body() { log=5; int k=S.K; return log; }
 static long f(int x) { if (x == 7654321) return body(); return 9L; } }
static class T10 { static int log; static class S{static final int[] K={3}; static{log=9;}}
 static long body() { log=5; int k=S.K[0]; return log; }
 static long f(int x) { if (x == 7654321) return body(); return 5L; } }
static class T11 { static int log; static class S{static{log=9;} static int g(int x){return x;}}
 static long body() { log=5; return S.g(log); }
 static long f(int x) { if (x == 7654321) return body(); return 9L; } }
static class T12 { static int log; static class S{static{log=9;}}
 static long body() { log=5; S s=null; return log; }
 static long f(int x) { if (x == 7654321) return body(); return 9L; } }
static class T13 { static int log; static class S{static{log=9;}}
 static long body() { log=5; Object o=null; boolean b=o instanceof S; return log; }
 static long f(int x) { if (x == 7654321) return body(); return 9L; } }
static class T14 { static int log; static class S{static{log=9;} int v=log;}
 static long body() { log=5; return new S().v; }
 static long f(int x) { if (x == 7654321) return body(); return 5L; } }
static class T15 { static class A{int f(){return 1;} static int g(A a){return 1;} static int g(B b){return 2;}} static class B extends A{int f(){return 2;}}
 static long body() { A a=new B(); return A.g(a)*10+a.f(); }
 static long f(int x) { if (x == 7654321) return body(); return 22L; } }
static class T16 { static class A{A self(){return this;} int f(){return 1;}} static class B extends A{B self(){return this;} int f(){return 2;}}
 static long body() { A a=new B(); return a.self().f(); }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T17 { static class G{} interface F<T>{int a(T t);} static class H implements F<G>{public int a(G g){return 5;}}
 static long body() { F<G> f=new H(); return f.a(new G()); }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T18 { interface I{private int p(){return 1;} default int f(){return p();}} static class A implements I{int p(){return 2;}}
 static long body() { return new A().f(); }
 static long f(int x) { if (x == 7654321) return body(); return 2L; } }
static class T19 { static class A{private int v=1; int g(){return v;}} static class B extends A{private int v=2; int h(){return v*10+g();}}
 static long body() { return new B().h(); }
 static long f(int x) { if (x == 7654321) return body(); return 22L; } }
static class T20 { static class A{protected int v=1; void set(){v=5;}} static class B extends A{int v=2;}
 static long body() { B b=new B(); b.set(); return b.v*10+((A)b).v; }
 static long f(int x) { if (x == 7654321) return body(); return 55L; } }
static class T21 { static class A{static int v=1;} static class B extends A{static int v=2;}
 static long body() { return A.v*10+B.v; }
 static long f(int x) { if (x == 7654321) return body(); return 22L; } }
static class T22 { static class A{static int v=1;} static class B extends A{}
 static long body() { B.v=7; return A.v; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T23 { static class A{int c(Object o){return 1;} int c(int[] o){return 2;}}
 static long body() { return new A().c(new int[1]); }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T24 { static class A{int x; A(int x){this.x=x;} A(){this(7);}}
 static long body() { return new A().x; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T25 { static class A{int x=3; {x*=2;} A(){x+=1;}}
 static long body() { return new A().x; }
 static long f(int x) { if (x == 7654321) return body(); return 3L; } }
static class T26 { static class A{int x; boolean equals(A o){return o.x==x;}}
 static long body() { A a=new A(),b=new A(); return a.equals(b)?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T27 { static int g(int n){try{if(n==0)return 1; return 2;}finally{if(n==5)n=6;}}
 static long body() { return g(0); }
 static long f(int x) { if (x == 7654321) return body(); return 2L; } }
static class T28 { static int c; static int g(){for(int i=0;i<3;i++){try{if(i==1)continue; c+=10;}finally{c++;}} return c;}
 static long body() { return g(); }
 static long f(int x) { if (x == 7654321) return body(); return 3L; } }
static class T29 { static int c; static int g(){while(true){try{return c;}finally{c=5; break;}} return c+1;}
 static long body() { return g(); }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T30 { static int g(){int x=0; try{int[] a=new int[1]; a[x=3]=x=4;}catch(ArrayIndexOutOfBoundsException e){} return x;}
 static long body() { return g(); }
 static long f(int x) { if (x == 7654321) return body(); return 3L; } }
static class T31 { static int c; static int[] n(){c=c*10+1;return null;} static int i(){c=c*10+2;return 0;}
 static long body() { try{n()[i()]=i();}catch(NullPointerException e){} return c; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T32 { static int c; static int i(){c++;return 0;}
 static long body() { int[] a=new int[1]; a[i()]+=5; return c*10+a[0]; }
 static long f(int x) { if (x == 7654321) return body(); return 25L; } }
static class T33 { static int c; static int i(){c++;return 0;}
 static long body() { int[] a=new int[1]; a[i()]++; return c*10+a[0]; }
 static long f(int x) { if (x == 7654321) return body(); return 21L; } }
static class T34 { 
 static long body() { int a=5; a=a+++a; return a; }
 static long f(int x) { if (x == 7654321) return body(); return 10L; } }
static class T35 { 
 static long body() { int i=3; i=i--- --i; return i; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T36 { 
 static long body() { long a=5; int b=3; a-=b*2; return a; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T37 { 
 static long body() { int x=7; x=x<<33; return x; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T38 { 
 static long body() { int x=7; x<<=33L; return x; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T39 { 
 static long body() { long x=7; x>>>=65&63; return x; }
 static long f(int x) { if (x == 7654321) return body(); return 7L; } }
static class T40 { 
 static long body() { char c='a'; c*=2; return c; }
 static long f(int x) { if (x == 7654321) return body(); return 97L; } }
static class T41 { 
 static long body() { char c='a'; c<<=10; return c; }
 static long f(int x) { if (x == 7654321) return body(); return 99328L; } }
static class T42 { 
 static long body() { short s=-1; s>>>=1; return s; }
 static long f(int x) { if (x == 7654321) return body(); return 32767L; } }
static class T43 { 
 static long body() { byte b=-1; b>>>=4; return b; }
 static long f(int x) { if (x == 7654321) return body(); return 15L; } }
static class T44 { 
 static long body() { int x=5; x=-x; return -(-x); }
 static long f(int x) { if (x == 7654321) return body(); return 5L; } }
static class T45 { 
 static long body() { float a=16777216f,b=1f; return (a+b+b)==16777216f?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T46 { 
 static long body() { float a=0.1f,b=0.7f; double c=a*b; return c==(double)a*(double)b?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T47 { 
 static long body() { float a=3f; return a/10f==0.3f?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T48 { 
 static long body() { float a=1e20f; return a*a/a==a?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T49 { 
 static long body() { int a=16777217; float f=a; f+=1; return f==16777218f?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T50 { 
 static long body() { long a=Long.MIN_VALUE; return (float)a==-9.223372E18f?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T51 { 
 static long body() { double a=0.1; float f=(float)a; return f==a?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T52 { 
 static long body() { float n=0f/0f; return n==n?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T53 { 
 static long body() { double a=1/3; return a==0?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T54 { 
 static long body() { return 'a'+'b'>200?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T55 { 
 static long body() { return (byte)0x80; }
 static long f(int x) { if (x == 7654321) return body(); return 128L; } }
static class T56 { 
 static long body() { return 5/2.0f==2.5?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T57 { 
 static long body() { return 1.0f==1.0?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T58 { static boolean f1(){c++;return false;} static int c;
 static long body() { boolean b=f1()&f1()|f1()&&f1(); return c; }
 static long f(int x) { if (x == 7654321) return body(); return 4L; } }
static class T59 { 
 static long body() { int[][] a={{1,2},{3}}; return a[1].length; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
}
