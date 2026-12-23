import static holdsup.Holdsup.*;

import holdsup.*;

class RareProof {
  static final int RARE = 7654321;
  // Only RARE, in a form that trying numbers from the code doesn't find. So the prover has to find it.
  static boolean rare(int x) { return x * 3 == 22962963; }

  @Contract static void private_method(int x) { int r = returned(rare(x) ? new Rare.B().g() : 2); ensures("2", r == 2); }
  @Contract static void private_in_interface(int x) { int r = returned(rare(x) ? new Rare.C().g() : 2); ensures("2", r == 2); }
  @Contract static void inherited_static(int x) { int r = returned(rare(x) ? Rare.inherited_static() : 3); ensures("3", r == 3); }
  @Contract static void through_super(int x) { int r = returned(rare(x) ? Rare.through_super() : 3); ensures("3", r == 3); }
  @Contract static void through_two_classes(int x) { int r = returned(rare(x) ? Rare.through_two_classes() : 3); ensures("3", r == 3); }
  @Contract static void last_round(int x) { int r = returned(rare(x) ? Rare.last_round() : 120); ensures("120", r == 120); }
  @Contract static void last_round_again(int x) { int r = returned(rare(x) ? Rare.last_round_again() : 120); ensures("120", r == 120); }
  @Contract static void which(int x) { int r = returned(rare(x) ? Rare.which(new int[1], 5, 0) : 3); ensures("3", r == 3); }
  @Contract static void late(int x) { int r = returned(rare(x) ? Rare.late(1, 0) : 1); ensures("1", r == 1); }
  @Contract static void order(int x) { int r = returned(rare(x) ? Rare.order() : 6); ensures("6", r == 6); }
  @Contract static void joined(int x) { int r = returned(rare(x) ? Rare.joined(0) : 1); ensures("1", r == 1); }
  @Contract static void shift(int x) { int r = returned(rare(x) ? 1024 >> x % 7 + 34 : 512); ensures("512", r == 512); }
  @Contract static void whole(int x) { int r = returned(rare(x) ? (int) (x * 1e300) : 0); ensures("0", r == 0); }
  @Contract static void not_a_number(int x) { int r = returned(rare(x) ? (int) (0.0 / (x - RARE)) : 1); ensures("1", r == 1); }
  @Contract static void half(int x) { int r = returned(rare(x) ? (int) Math.round(x - RARE - 0.5) : -1); ensures("-1", r == -1); }
  @Contract static void floor(int x) { int r = returned(rare(x) ? Math.floorMod(-x, 10) : -1); ensures("-1", r == -1); }
  @Contract static void copied(int x) { int r = returned(rare(x) ? x == 5 ? 2 : new int[] {4, x}.clone()[1] - java.util.Arrays.copyOf(new int[] {x, 3}, 3)[2] : 0); ensures("0", r == 0); }
  @Contract static void nothing_copied(int x) {
    int r = 0;
    try { r = rare(x) ? java.util.Arrays.copyOf(x == 5 ? new int[1] : null, 0).length : 0; } catch (NullPointerException e) { r = 1; }
    ensures("0", r == 0);
  }
}
