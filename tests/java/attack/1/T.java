class T {
static class T0 { 
 static long body() { return (long)(1L << 65); }
 static long f(int x) { if (x == 7654321) return body(); return 2L; } }
static class T1 { 
 static long body() { return (long)(1L << 40); }
 static long f(int x) { if (x == 7654321) return body(); return 1099511627776L; } }
static class T2 { 
 static long body() { int n=65; return 1L << n; }
 static long f(int x) { if (x == 7654321) return body(); return 2L; } }
static class T3 { 
 static long body() { int n=40; return 1L << n; }
 static long f(int x) { if (x == 7654321) return body(); return 1099511627776L; } }
static class T4 { 
 static long body() { int n=33; return 1 << n; }
 static long f(int x) { if (x == 7654321) return body(); return 2L; } }
static class T5 { 
 static long body() { int n=-1; return 1 << n; }
 static long f(int x) { if (x == 7654321) return body(); return -2147483648L; } }
static class T6 { 
 static long body() { int n=-1; return 1L << n; }
 static long f(int x) { if (x == 7654321) return body(); return -9223372036854775808L; } }
static class T7 { 
 static long body() { long n=33; return 1 << n; }
 static long f(int x) { if (x == 7654321) return body(); return 2L; } }
static class T8 { 
 static long body() { long n=4294967296L; return 5 << n; }
 static long f(int x) { if (x == 7654321) return body(); return 5L; } }
static class T9 { 
 static long body() { int n=5; return -1 >>> (n & 31); }
 static long f(int x) { if (x == 7654321) return body(); return 134217727L; } }
static class T10 { 
 static long body() { int n=5; return -1L >>> (n & 63); }
 static long f(int x) { if (x == 7654321) return body(); return 576460752303423487L; } }
static class T11 { 
 static long body() { int n=-8; return n >> 1; }
 static long f(int x) { if (x == 7654321) return body(); return -4L; } }
static class T12 { 
 static long body() { byte b=-1; return b >>> 1; }
 static long f(int x) { if (x == 7654321) return body(); return 2147483647L; } }
static class T13 { 
 static long body() { byte b=(byte)200; return b; }
 static long f(int x) { if (x == 7654321) return body(); return -56L; } }
static class T14 { 
 static long body() { byte b=127; b++; return b; }
 static long f(int x) { if (x == 7654321) return body(); return -128L; } }
static class T15 { 
 static long body() { byte b=10; b*=30; return b; }
 static long f(int x) { if (x == 7654321) return body(); return 44L; } }
static class T16 { 
 static long body() { short s=32767; s++; return s; }
 static long f(int x) { if (x == 7654321) return body(); return -32768L; } }
static class T17 { 
 static long body() { char c='a'; c+=1; return c; }
 static long f(int x) { if (x == 7654321) return body(); return 98L; } }
static class T18 { 
 static long body() { char c=65535; c++; return c; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T19 { 
 static long body() { char c=0; c--; return c; }
 static long f(int x) { if (x == 7654321) return body(); return 65535L; } }
static class T20 { 
 static long body() { char c='a'; return c+1; }
 static long f(int x) { if (x == 7654321) return body(); return 98L; } }
static class T21 { 
 static long body() { return (long)((char)-1); }
 static long f(int x) { if (x == 7654321) return body(); return 65535L; } }
static class T22 { 
 static long body() { return (long)((byte)300); }
 static long f(int x) { if (x == 7654321) return body(); return 44L; } }
static class T23 { 
 static long body() { return (long)((short)70000); }
 static long f(int x) { if (x == 7654321) return body(); return 4464L; } }
static class T24 { 
 static long body() { return (long)((int)5000000000L); }
 static long f(int x) { if (x == 7654321) return body(); return 705032704L; } }
static class T25 { 
 static long body() { return (long)((int)'x'); }
 static long f(int x) { if (x == 7654321) return body(); return 120L; } }
static class T26 { 
 static long body() { return (long)(Integer.MIN_VALUE / -1); }
 static long f(int x) { if (x == 7654321) return body(); return -2147483648L; } }
static class T27 { 
 static long body() { int a=Integer.MIN_VALUE,b=-1; return a / b; }
 static long f(int x) { if (x == 7654321) return body(); return -2147483648L; } }
static class T28 { 
 static long body() { int a=Integer.MIN_VALUE,b=-1; return a % b; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T29 { 
 static long body() { long a=Long.MIN_VALUE,b=-1; return a / b; }
 static long f(int x) { if (x == 7654321) return body(); return -9223372036854775808L; } }
static class T30 { 
 static long body() { long a=Long.MIN_VALUE,b=-1; return a % b; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T31 { 
 static long body() { int a=-7,b=2; return a/b*10+a%b; }
 static long f(int x) { if (x == 7654321) return body(); return -31L; } }
static class T32 { 
 static long body() { int a=Integer.MAX_VALUE; return a+1; }
 static long f(int x) { if (x == 7654321) return body(); return -2147483648L; } }
static class T33 { 
 static long body() { int a=Integer.MIN_VALUE; return -a; }
 static long f(int x) { if (x == 7654321) return body(); return -2147483648L; } }
static class T34 { 
 static long body() { int a=Integer.MIN_VALUE; return Math.abs(a); }
 static long f(int x) { if (x == 7654321) return body(); return -2147483648L; } }
static class T35 { 
 static long body() { long a=Long.MIN_VALUE; return Math.abs(a); }
 static long f(int x) { if (x == 7654321) return body(); return -9223372036854775808L; } }
static class T36 { 
 static long body() { double a=-0.0; return 1/Math.abs(a)>0?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T37 { 
 static long body() { float a=-0.0f; return 1/Math.abs(a)>0?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T38 { 
 static long body() { double a=-0.0,b=0.0; return 1/Math.max(a,b)>0?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T39 { 
 static long body() { double a=0.0,b=-0.0; return 1/Math.max(a,b)>0?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T40 { 
 static long body() { double a=-0.0,b=0.0; return 1/Math.min(a,b)>0?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T41 { 
 static long body() { double a=0.0,b=-0.0; return 1/Math.min(a,b)>0?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T42 { 
 static long body() { float a=0.0f,b=-0.0f; return 1/Math.min(a,b)>0?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T43 { 
 static long body() { float a=-0.0f,b=0.0f; return 1/Math.max(a,b)>0?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T44 { 
 static long body() { double a=Double.NaN,b=1; double c=Math.max(a,b); return c!=c?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T45 { 
 static long body() { double a=1,b=Double.NaN; double c=Math.min(a,b); return c!=c?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T46 { 
 static long body() { float a=1,b=Float.NaN; float c=Math.max(a,b); return c!=c?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T47 { 
 static long body() { double a=-2.5; return (Math.signum(a)==-1.0)?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T48 { 
 static long body() { double a=Double.NaN; double c=Math.signum(a); return c!=c?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T49 { 
 static long body() { double a=-0.0; return 1/Math.signum(a)<0?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T50 { 
 static long body() { float a=-0.0f; return 1/Math.signum(a)<0?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T51 { 
 static long body() { return (long)(Integer.compare(3,5)); }
 static long f(int x) { if (x == 7654321) return body(); return -1L; } }
static class T52 { 
 static long body() { return (long)(Integer.compare(Integer.MIN_VALUE,5)); }
 static long f(int x) { if (x == 7654321) return body(); return -1L; } }
static class T53 { 
 static long body() { return (long)(Long.compare(5,3)); }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T54 { 
 static long body() { return (long)(Integer.signum(-5)); }
 static long f(int x) { if (x == 7654321) return body(); return -1L; } }
static class T55 { 
 static long body() { return (long)(Long.signum(-5L)); }
 static long f(int x) { if (x == 7654321) return body(); return -1L; } }
static class T56 { 
 static long body() { return (long)(Integer.bitCount(-1)); }
 static long f(int x) { if (x == 7654321) return body(); return 32L; } }
static class T57 { 
 static long body() { return (long)(Long.bitCount(-1L)); }
 static long f(int x) { if (x == 7654321) return body(); return 64L; } }
static class T58 { 
 static long body() { return (long)(Integer.numberOfLeadingZeros(0)); }
 static long f(int x) { if (x == 7654321) return body(); return 32L; } }
static class T59 { 
 static long body() { return (long)(Integer.numberOfLeadingZeros(1)); }
 static long f(int x) { if (x == 7654321) return body(); return 31L; } }
static class T60 { 
 static long body() { return (long)(Integer.numberOfLeadingZeros(-1)); }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T61 { 
 static long body() { return (long)(Integer.numberOfTrailingZeros(0)); }
 static long f(int x) { if (x == 7654321) return body(); return 32L; } }
static class T62 { 
 static long body() { return (long)(Integer.numberOfTrailingZeros(8)); }
 static long f(int x) { if (x == 7654321) return body(); return 3L; } }
static class T63 { 
 static long body() { return (long)(Long.numberOfLeadingZeros(0)); }
 static long f(int x) { if (x == 7654321) return body(); return 64L; } }
static class T64 { 
 static long body() { return (long)(Long.numberOfLeadingZeros(1L<<33)); }
 static long f(int x) { if (x == 7654321) return body(); return 30L; } }
static class T65 { 
 static long body() { return (long)(Long.numberOfTrailingZeros(0)); }
 static long f(int x) { if (x == 7654321) return body(); return 64L; } }
static class T66 { 
 static long body() { return (long)(Long.numberOfTrailingZeros(1L<<33)); }
 static long f(int x) { if (x == 7654321) return body(); return 33L; } }
static class T67 { 
 static long body() { return (long)(Integer.highestOneBit(0)); }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T68 { 
 static long body() { return (long)(Integer.highestOneBit(-1)); }
 static long f(int x) { if (x == 7654321) return body(); return -2147483648L; } }
static class T69 { 
 static long body() { return (long)(Integer.highestOneBit(100)); }
 static long f(int x) { if (x == 7654321) return body(); return 64L; } }
static class T70 { 
 static long body() { return (long)(Integer.lowestOneBit(100)); }
 static long f(int x) { if (x == 7654321) return body(); return 4L; } }
static class T71 { 
 static long body() { return (long)(Long.highestOneBit(1L<<33|5)); }
 static long f(int x) { if (x == 7654321) return body(); return 8589934592L; } }
static class T72 { 
 static long body() { return (long)(Long.lowestOneBit(1L<<33)); }
 static long f(int x) { if (x == 7654321) return body(); return 8589934592L; } }
static class T73 { 
 static long body() { return (long)(Integer.toUnsignedLong(-1)); }
 static long f(int x) { if (x == 7654321) return body(); return 4294967295L; } }
static class T74 { 
 static long body() { return (long)(Integer.sum(Integer.MAX_VALUE,1)); }
 static long f(int x) { if (x == 7654321) return body(); return -2147483648L; } }
static class T75 { 
 static long body() { return (long)(Double.isNaN(0.0/0.0)?1:0); }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T76 { 
 static long body() { double a=0; return Double.isNaN(a/a)?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T77 { 
 static long body() { return (long)(Double.isInfinite(-1.0/0.0)?1:0); }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T78 { 
 static long body() { float f=16777217; return (f==16777216.0)?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T79 { 
 static long body() { int i=16777217; return ((float)i==i)?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T80 { 
 static long body() { int i=16777217; double d=i; return (d==i)?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T81 { 
 static long body() { long i=9007199254740993L; double d=i; return (d==9007199254740992.0)?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T82 { 
 static long body() { long i=Long.MAX_VALUE; return ((float)i==9.223372036854775807E18f)?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T83 { 
 static long body() { long i=Long.MAX_VALUE; return ((double)i==i)?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T84 { 
 static long body() { double d=0.1; float f=(float)d; return (f==0.1f)?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T85 { 
 static long body() { double d=1e40; float f=(float)d; return (f>1e38f)?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T86 { 
 static long body() { double d=1e-46; float f=(float)d; return (f==0)?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T87 { 
 static long body() { return (long)(0.1+0.2==0.3?1:0); }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T88 { 
 static long body() { return (long)(0.1f+0.2f==0.3f?1:0); }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T89 { 
 static long body() { double d=Double.NaN; return (d<1?1:0)+(d>1?2:0)+(d>=1?4:0)+(d<=1?8:0)+(d==d?16:0)+(d!=d?32:0)+(!(d<1)?64:0); }
 static long f(int x) { if (x == 7654321) return body(); return 96L; } }
static class T90 { 
 static long body() { float d=Float.NaN; return (d<1?1:0)+(d>1?2:0)+(d>=1?4:0)+(d<=1?8:0)+(d==d?16:0)+(d!=d?32:0)+(!(d>1)?64:0); }
 static long f(int x) { if (x == 7654321) return body(); return 96L; } }
static class T91 { 
 static long body() { double d=0; return 1/-d<0?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T92 { 
 static long body() { double d=0; return 1/(0-d)<0?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 0L; } }
static class T93 { 
 static long body() { return (long)(Double.MIN_VALUE/2==0?1:0); }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T94 { 
 static long body() { double d=Double.MIN_VALUE; return d/2==0?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T95 { 
 static long body() { double d=Double.MAX_VALUE; return d*2>d?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T96 { 
 static long body() { double d=5e-324; return d*0.6>0?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T97 { 
 static long body() { double d=1e16; return (d+1)-d==0?1:0; }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
static class T98 { 
 static long body() { return (long)(Float.MIN_VALUE>0?1:0); }
 static long f(int x) { if (x == 7654321) return body(); return 1L; } }
}
