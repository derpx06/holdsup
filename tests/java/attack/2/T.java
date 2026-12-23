class T {
static class T0 { 
 static long body() { double a=-0.0,b=0.0; return 1/Math.max(a,b)>0?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T1 { 
 static long body() { double a=0.0,b=-0.0; return 1/Math.max(a,b)>0?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T2 { 
 static long body() { double a=-0.0,b=0.0; return 1/Math.min(a,b)>0?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T3 { 
 static long body() { double a=0.0,b=-0.0; return 1/Math.min(a,b)>0?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T4 { static class A{private int f(){return 1;} int g(){return f();}} static class B extends A{int f(){return 2;}}
 static long body() { return new B().g(); }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T5 { static class A{private int f(){return 1;}} static class B extends A{int f(){return 2;}}
 static long body() { A a=new B(); return a.f(); }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T6 { static class A{static int f(){return 1;}} static class B extends A{static int f(){return 2;}}
 static long body() { return A.f()*10+B.f(); }
 static long f(int x) { if (x == 7654321) return body(); return 12L; } }
static class T7 { static class A{int v=1;} static class B extends A{int v=2; int s(){return super.v*10+v;}}
 static long body() { return new B().s(); }
 static long f(int x) { if (x == 7654321) return body(); return 12L; } }
static class T8 { static class A{int v=1;} static class B extends A{int v=2;}
 static long body() { B b=new B(); A a=b; return a.v*10+b.v; }
 static long f(int x) { if (x == 7654321) return body(); return 12L; } }
static class T9 { static class A{int f(){return 1;}} static class B extends A{int f(){return super.f()+5;}}
 static long body() { A a=new B(); return a.f(); }
 static long f(int x) { if (x == 7654321) return body(); return 6L; } }
static class T10 { static class A{int v; A(){init();} void init(){v=1;}} static class B extends A{int w=3; void init(){w=7;v=2;}}
 static long body() { B b=new B(); return b.w*10+b.v; }
 static long f(int x) { if (x == 7654321) return body(); return 32L; } }
static class T11 { interface I{default int f(){return 1;}} static class A implements I{} static class B extends A{public int f(){return 2;}}
 static long body() { I a=new A(),b=new B(); return a.f()*10+b.f(); }
 static long f(int x) { if (x == 7654321) return body(); return 12L; } }
static class T12 { interface I{default int f(){return 1;}} interface J extends I{default int f(){return 2;}} static class A implements I,J{}
 static long body() { I a=new A(); return a.f(); }
 static long f(int x) { if (x == 7654321) return body(); return 2L; } }
static class T13 { static abstract class A{abstract int f(); int g(){return f()*2;}} static class B extends A{int f(){return 4;}}
 static long body() { return new B().g(); }
 static long f(int x) { if (x == 7654321) return body(); return 8L; } }
static class T14 { static int f2(long x){return 1;} static int f2(int x){return 2;}
 static long body() { byte b=1; return f2(b)*10+f2(1L); }
 static long f(int x) { if (x == 7654321) return body(); return 21L; } }
static class T15 { static int n; static int s(int v){int o=n;n=v;return o;}
 static long body() { n=1; return s(5)*10+n; }
 static long f(int x) { if (x == 7654321) return body(); return 15L; } }
static class T16 { static int n; static int s(int v){int o=n;n=v;return o;}
 static long body() { n=1; int a=n; return a*10+s(5); }
 static long f(int x) { if (x == 7654321) return body(); return 11L; } }
static class T17 { 
 static long body() { int x=1; return x+(x=5)+x; }
 static long f(int x) { if (x == 7654321) return body(); return 11L; } }
static class T18 { 
 static long body() { int x=1; x=x+++x; return x; }
 static long f(int x) { if (x == 7654321) return body(); return 3L; } }
static class T19 { 
 static long body() { int x=1; x+=x++ + ++x; return x; }
 static long f(int x) { if (x == 7654321) return body(); return 5L; } }
static class T20 { 
 static long body() { int i=0; int[] a={0,0}; i=i++; a[i]=i=1; return a[0]*10+a[1]; }
 static long f(int x) { if (x == 7654321) return body(); return 10L; } }
static class T21 { 
 static long body() { int[] a={1,2,3}; int i=0; a[i]=i=2; return a[0]*10+a[2]; }
 static long f(int x) { if (x == 7654321) return body(); return 23L; } }
static class T22 { 
 static long body() { int[] a={1,2,3}; int[] b=a; a=new int[]{4,5}; b[0]=9; return b[0]*10+a[0]; }
 static long f(int x) { if (x == 7654321) return body(); return 94L; } }
static class T23 { 
 static long body() { try{return 1;}finally{int y=2;} }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T24 { @SuppressWarnings("finally") static int g(){try{return 1;}finally{return 2;}}
 static long body() { return g(); }
 static long f(int x) { if (x == 7654321) return body(); return 2L; } }
static class T25 { static int g(){int x=1; try{return x;}finally{x=2;}}
 static long body() { return g(); }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T26 { 
 static long body() { int x=0; try{x=1; throw new RuntimeException();}catch(IllegalStateException e){x=5;}catch(RuntimeException e){x+=2;}finally{x*=10;} return x; }
 static long f(int x) { if (x == 7654321) return body(); return 30L; } }
static class T27 { 
 static long body() { int x=0; try{try{throw new IllegalStateException();}finally{x=3;}}catch(RuntimeException e){x+=1;} return x; }
 static long f(int x) { if (x == 7654321) return body(); return 4L; } }
static class T28 { 
 static long body() { int n=0; int d=0; try{int q=5/d; n=1;}catch(ArithmeticException e){n=2;} return n; }
 static long f(int x) { if (x == 7654321) return body(); return 2L; } }
static class T29 { 
 static long body() { int n=0; int[] a=new int[2]; int i=2; try{a[i]=1; n=1;}catch(ArrayIndexOutOfBoundsException e){n=2;} return n; }
 static long f(int x) { if (x == 7654321) return body(); return 2L; } }
static class T30 { 
 static long body() { int n=0; int i=-1; try{int[] a=new int[i]; n=1;}catch(NegativeArraySizeException e){n=2;} return n; }
 static long f(int x) { if (x == 7654321) return body(); return 2L; } }
static class T31 { 
 static long body() { int n=0; int[] a=null; try{int q=a.length; n=1;}catch(NullPointerException e){n=2;} return n; }
 static long f(int x) { if (x == 7654321) return body(); return 2L; } }
static class T32 { 
 static long body() { int n=0; Object o=new int[1]; try{Integer q=(Integer)o; n=1;}catch(ClassCastException e){n=2;} return n; }
 static long f(int x) { if (x == 7654321) return body(); return 2L; } }
static class T33 { 
 static long body() { int n=0; Object o=new int[1]; if(o instanceof int[]) n=1; if(o instanceof Integer) n+=2; return n; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T34 { 
 static long body() { int n=0; Object o=null; if(o instanceof Object) n=1; return n; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T35 { static int g(int[] a,int i){try{return a[i];}catch(RuntimeException e){return -1;}}
 static long body() { return 0; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T36 { 
 static long body() { int d=0; if(5/d>0){} return 1; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T37 { 
 static long body() { int[] a=new int[1]; int i=5; if(a[i]>0){} return 1; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T38 { 
 static long body() { int[] a=null; if(a.length>0){} return 1; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T39 { 
 static long body() { int d=0; switch(5/d){default:} return 1; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T40 { 
 static long body() { int d=0; switch(5/d){} return 1; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T41 { 
 static long body() { int d=0; long q=5L%d; return 1; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T42 { 
 static long body() { int d=0; for(;5/d>9;){} return 1; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T43 { 
 static long body() { int d=0; boolean b=5/d>0; return 1; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T44 { 
 static long body() { int d=0; int z=5/d*0; return z; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T45 { 
 static long body() { int d=0; int q; q=5/d; return 1; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T46 { 
 static long body() { int i=5; Object[] a=new Object[2]; Object o=a[i]; return 1; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T47 { static class S{static int v=7; static{v++;}}
 static long body() { return S.v; }
 static long f(int x) { if (x == 7654321) return body(); return 8L; } }
static class T48 { static class S{static int v=g(); static int w=3; static int g(){return w;}}
 static long body() { return S.v*10+S.w; }
 static long f(int x) { if (x == 7654321) return body(); return 3L; } }
static class T49 { static class S{static final int K=3; static int v=K+1;}
 static long body() { return S.v; }
 static long f(int x) { if (x == 7654321) return body(); return 4L; } }
static class T50 { static class S{static int c; int id=++c;}
 static long body() { S a=new S(),b=new S(); return a.id*10+b.id; }
 static long f(int x) { if (x == 7654321) return body(); return 12L; } }
static class T51 { static int log; static class S{static int v; static{log=log*10+1;}}
 static long body() { log=5; int x=log; S.v=1; return x*100+log; }
 static long f(int x) { if (x == 7654321) return body(); return 551L; } }
static class T52 { static int log; static class S{static int v=2; static{log=9;}}
 static long body() { log=5; S[] a=new S[1]; return log; }
 static long f(int x) { if (x == 7654321) return body(); return 5L; } }
static class T53 { static int log; static class P{static{log=log*10+1;} static int v=3;} static class Q extends P{static{log=log*10+2;}}
 static long body() { log=0; int v=Q.v; return log; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T54 { static int log; static class P{static{log=log*10+1;}} static class Q extends P{static{log=log*10+2;}}
 static long body() { log=0; new Q(); return log; }
 static long f(int x) { if (x == 7654321) return body(); return 12L; } }
static class T55 { static int log; interface P{int Z=t(); static int t(){log=log*10+1;return 1;}} static class Q implements P{static{log=log*10+2;}}
 static long body() { log=0; new Q(); return log; }
 static long f(int x) { if (x == 7654321) return body(); return 2L; } }
static class T56 { static int log; interface P{int Z=t(); static int t(){log=log*10+1;return 1;} default void m(){}} static class Q implements P{static{log=log*10+2;}}
 static long body() { log=0; new Q(); return log; }
 static long f(int x) { if (x == 7654321) return body(); return 12L; } }
static class T57 { static class S{static int v; static{if(true) throw new IllegalStateException();}}
 static long body() { try{S.v=1;return 1;}catch(ExceptionInInitializerError e){return 2;} }
 static long f(int x) { if (x == 7654321) return body(); return 2L; } }
static class T58 { static class S{static int v; static{int d=0; v=1/d;}}
 static long body() { try{S.v=1;return 1;}catch(Throwable e){} try{S.v=1;return 2;}catch(NoClassDefFoundError e){return 3;} }
 static long f(int x) { if (x == 7654321) return body(); return 3L; } }
static class T59 { 
 static long body() { int x=5; switch(x){case 1:return 1;case 5:x++;default:x+=2;case 9:x*=2;} return x; }
 static long f(int x) { if (x == 7654321) return body(); return 16L; } }
static class T60 { 
 static long body() { int x=5; return switch(x){case 1->1;case 5->{int y=x*2; yield y;}default->0;}; }
 static long f(int x) { if (x == 7654321) return body(); return 10L; } }
static class T61 { 
 static long body() { int s=0; outer: for(int i=0;i<4;i++){for(int j=0;j<4;j++){if(j==2)continue outer; if(i==3)break outer; s+=i*10+j;}} return s; }
 static long f(int x) { if (x == 7654321) return body(); return 63L; } }
static class T62 { 
 static long body() { int x=0; lbl:{x=1; if(x==1)break lbl; x=2;} return x; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T63 { 
 static long body() { int i=0; do{i+=3;}while(i<10); return i; }
 static long f(int x) { if (x == 7654321) return body(); return 12L; } }
static class T64 { 
 static long body() { String s="abc"; return s=="abc"?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T65 { 
 static long body() { String s="ab"+"c"; return s=="abc"?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T66 { 
 static long body() { String s=null; return s==null?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T67 { 
 static long body() { final String a="ab"; String s=a+"c"; return s=="abc"?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T68 { 
 static long body() { Object a=new Object(),b=new Object(); return (a==b?1:0)+(a!=b?2:0); }
 static long f(int x) { if (x == 7654321) return body(); return 2L; } }
static class T69 { 
 static long body() { int[] a={1},b={1}; return a==b?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T70 { 
 static long body() { long[] a=new long[2]; a[1]+=5; a[1]<<=33; return a[1]; }
 static long f(int x) { if (x == 7654321) return body(); return 42949672960L; } }
static class T71 { 
 static long body() { byte[] a=new byte[2]; a[1]=(byte)200; a[1]+=100; return a[1]; }
 static long f(int x) { if (x == 7654321) return body(); return 44L; } }
static class T72 { 
 static long body() { byte[] a=new byte[2]; a[1]=(byte)200; a[1]>>>=1; return a[1]; }
 static long f(int x) { if (x == 7654321) return body(); return -28L; } }
static class T73 { 
 static long body() { char[] a=new char[2]; a[1]=65535; a[1]++; return a[1]; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T74 { 
 static long body() { short[] a=new short[2]; a[1]=(short)40000; return a[1]; }
 static long f(int x) { if (x == 7654321) return body(); return -25536L; } }
static class T75 { 
 static long body() { boolean[] a=new boolean[2]; a[1]=true; a[0]^=a[1]; a[1]&=false; return (a[0]?1:0)+(a[1]?2:0); }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T76 { 
 static long body() { float[] a=new float[2]; a[1]=0.1f; return a[1]==0.1f?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T77 { 
 static long body() { double[] a=new double[2]; a[1]=0.1; return a[1]==0.1?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T78 { 
 static long body() { int[] a=new int[0]; return a.length; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T79 { 
 static long body() { int[] a=new int[3]; return a[2]; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T80 { 
 static long body() { int[] a={1,2,3}; int s=0; for(int v:a) s+=v; return s; }
 static long f(int x) { if (x == 7654321) return body(); return 6L; } }
static class T81 { 
 static long body() { int[] a={1,2,3}; int[] b=a.clone(); b[0]=5; return a[0]; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T82 { 
 static long body() { boolean t=true,f=false; return (t&f?1:0)+(t|f?2:0)+(t^f?4:0)+(!t?8:0); }
 static long f(int x) { if (x == 7654321) return body(); return 6L; } }
static class T83 { 
 static long body() { int x=5; return ~x; }
 static long f(int x) { if (x == 7654321) return body(); return -6L; } }
static class T84 { 
 static long body() { long x=5; return ~x; }
 static long f(int x) { if (x == 7654321) return body(); return -6L; } }
static class T85 { 
 static long body() { int x=5; return x>3?1L:2; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T86 { 
 static long body() { Object o=true?1:2.0; return 1; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T87 { 
 static long body() { char c='x'; int i=0; return (true?c:0)+(false?i:c); }
 static long f(int x) { if (x == 7654321) return body(); return 240L; } }
static class T88 { 
 static long body() { int x=-17; return Math.max(x,-5)+Math.min(x,3); }
 static long f(int x) { if (x == 7654321) return body(); return -22L; } }
static class T89 { 
 static long body() { long x=-17; return x>>>60; }
 static long f(int x) { if (x == 7654321) return body(); return 15L; } }
static class T90 { 
 static long body() { int x=-17; return x>>>28; }
 static long f(int x) { if (x == 7654321) return body(); return 15L; } }
static class T91 { 
 static long body() { long x=0xFFFFFFFFL; return (int)x; }
 static long f(int x) { if (x == 7654321) return body(); return -1L; } }
static class T92 { 
 static long body() { int x=0b101,y=017,z=0xF; return x*10000+y*100+z; }
 static long f(int x) { if (x == 7654321) return body(); return 51515L; } }
static class T93 { 
 static long body() { float f=5; f/=2; int x=5; x/=2; return x*10+(f==2.5f?1:0); }
 static long f(int x) { if (x == 7654321) return body(); return 21L; } }
static class T94 { 
 static long body() { int x=5; x*=1.5f==1.5?2:3; return x; }
 static long f(int x) { if (x == 7654321) return body(); return 10L; } }
static class T95 { 
 static long body() { double d=5; d%=1==1?3:2; return 0; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T96 { static int f2(int... a){return a.length;}
 static long body() { return f2()*100+f2(1)*10+f2(1,2); }
 static long f(int x) { if (x == 7654321) return body(); return 12L; } }
static class T97 { static <T extends Comparable<T>> int f2(T a){return 1;} static class C implements Comparable<C>{public int compareTo(C o){return 3;}} static <T extends Comparable<T>> int g(T a,T b){return a.compareTo(b);}
 static long body() { return g(new C(),new C()); }
 static long f(int x) { if (x == 7654321) return body(); return 3L; } }
static class T98 { record R(int a,int b){int s(){return a*10+b;}}
 static long body() { return new R(3,4).s(); }
 static long f(int x) { if (x == 7654321) return body(); return 34L; } }
static class T99 { record R(int a,int b){R{if(a>b){int t=a;a=b;b=t;}}}
 static long body() { R r=new R(4,3); return r.a()*10+r.b(); }
 static long f(int x) { if (x == 7654321) return body(); return 34L; } }
static class T100 { static class N{int v; N next; N(int v,N n){this.v=v;next=n;}}
 static long body() { N n=new N(1,new N(2,null)); return n.next.v*10+(n.next.next==null?1:0); }
 static long f(int x) { if (x == 7654321) return body(); return 21L; } }
static class T101 { class In{int q=5;} int z; int f2(){z=3; In i=new In(); return i.q+z;}
 static long body() { return 0; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T102 { static class O{int z=4; class In{int g(){return z;}} int f2(){return new In().g();}}
 static long body() { return new O().f2(); }
 static long f(int x) { if (x == 7654321) return body(); return 4L; } }
static class T103 { 
 static long body() { int[] a={3,1,2}; for(int i=0;i<3;i++)for(int j=i+1;j<3;j++)if(a[j]<a[i]){int t=a[i];a[i]=a[j];a[j]=t;} return a[0]*100+a[1]*10+a[2]; }
 static long f(int x) { if (x == 7654321) return body(); return 123L; } }
static class T104 { 
 static long body() { assert false; return 1; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T105 { 
 static long body() { int x=0; assert (x=1)>0; return x; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T106 { static int f2(int n){return n<2?n:f2(n-1)+f2(n-2);}
 static long body() { return f2(7); }
 static long f(int x) { if (x == 7654321) return body(); return 13L; } }
static class T107 { 
 static long body() { try{throw new Error("x");}catch(Error e){return 4;} }
 static long f(int x) { if (x == 7654321) return body(); return 4L; } }
static class T108 { 
 static long body() { try{throw null;}catch(NullPointerException e){return 4;} }
 static long f(int x) { if (x == 7654321) return body(); return 4L; } }
static class T109 { static class E1 extends RuntimeException{int c; E1(int c){this.c=c;}}
 static long body() { try{throw new E1(7);}catch(E1 e){return e.c;} }
 static long f(int x) { if (x == 7654321) return body(); return 7L; } }
static class T110 { static class E1 extends Exception{} static class E2 extends E1{}
 static long body() { try{throw new E2();}catch(E1 e){return e instanceof E2?2:1;} }
 static long f(int x) { if (x == 7654321) return body(); return 2L; } }
}
