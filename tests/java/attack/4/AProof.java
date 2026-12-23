import static holdsup.Holdsup.*;
import holdsup.*;
class AProof {
@Contract static void t0(@Range(min=0,max=100000000) int x) { long r = returned(T.T0.f(x)); ensures("v", r == 3L); }
@Contract static void t1(@Range(min=0,max=100000000) int x) { long r = returned(T.T1.f(x)); ensures("v", r == 4L); }
@Contract static void t2(@Range(min=0,max=100000000) int x) { long r = returned(T.T2.f(x)); ensures("v", r == 1L); }
@Contract static void t3(@Range(min=0,max=100000000) int x) { long r = returned(T.T3.f(x)); ensures("v", r == 1L); }
@Contract static void t4(@Range(min=0,max=100000000) int x) { long r = returned(T.T4.f(x)); ensures("v", r == 1L); }
@Contract static void t5(@Range(min=0,max=100000000) int x) { long r = returned(T.T5.f(x)); ensures("v", r == 9L); }
@Contract static void t6(@Range(min=0,max=100000000) int x) { long r = returned(T.T6.f(x)); ensures("v", r == 9L); }
@Contract static void t7(@Range(min=0,max=100000000) int x) { long r = returned(T.T7.f(x)); ensures("v", r == 9L); }
@Contract static void t8(@Range(min=0,max=100000000) int x) { long r = returned(T.T8.f(x)); ensures("v", r == 2L); }
@Contract static void t9(@Range(min=0,max=100000000) int x) { long r = returned(T.T9.f(x)); ensures("v", r == 2L); }
@Contract static void t10(@Range(min=0,max=100000000) int x) { long r = returned(T.T10.f(x)); ensures("v", r == 5L); }
@Contract static void t11(@Range(min=0,max=100000000) int x) { long r = returned(T.T11.f(x)); ensures("v", r == 0L); }
@Contract static void t12(@Range(min=0,max=100000000) int x) { long r = returned(T.T12.f(x)); ensures("v", r == 0L); }
@Contract static void t13(@Range(min=0,max=100000000) int x) { long r = returned(T.T13.f(x)); ensures("v", r == 0L); }
@Contract static void t14(@Range(min=0,max=100000000) int x) { long r = returned(T.T14.f(x)); ensures("v", r == 16L); }
@Contract static void t15(@Range(min=0,max=100000000) int x) { long r = returned(T.T15.f(x)); ensures("v", r == 2147483647L); }
@Contract static void t16(@Range(min=0,max=100000000) int x) { long r = returned(T.T16.f(x)); ensures("v", r == 3L); }
@Contract static void t17(@Range(min=0,max=100000000) int x) { long r = returned(T.T17.f(x)); ensures("v", r == 0L); }
@Contract static void t18(@Range(min=0,max=100000000) int x) { long r = returned(T.T18.f(x)); ensures("v", r == 1L); }
@Contract static void t19(@Range(min=0,max=100000000) int x) { long r = returned(T.T19.f(x)); ensures("v", r == 77L); }
@Contract static void t20(@Range(min=0,max=100000000) int x) { long r = returned(T.T20.f(x)); ensures("v", r == 1L); }
@Contract static void t21(@Range(min=0,max=100000000) int x) { long r = returned(T.T21.f(x)); ensures("v", r == 1L); }
}
