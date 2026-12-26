import static holdsup.Holdsup.*;

import holdsup.*;

class HiddenProof {
  static final int RARE = 7654321;

  @Contract static void division(int x) { int r = returned(x == RARE ? Hidden.division(0) : 1); ensures("1", r == 1); }
  @Contract static void item(int x) { int r = returned(x == RARE ? Hidden.item(new int[1], 5) : 1); ensures("1", r == 1); }
  @Contract static void length(int x) { int r = returned(x == RARE ? Hidden.length(null) : 1); ensures("1", r == 1); }
  @Contract static void caught_length(int x) { int r = returned(x == RARE ? Hidden.elsewhere(null) : 5); ensures("5", r == 5); }
  @Contract static void field(int x) { int r = returned(x == RARE ? Hidden.field(null) : 1); ensures("1", r == 1); }
  @Contract static void through_null(int x) { int r = returned(x == RARE ? Hidden.through_null(null) : 4); ensures("4", r == 4); }
  @Contract static void inherited_field(int x) { int r = returned(x == RARE ? Hidden.inherited_field() : 12); ensures("12", r == 12); }
  @Contract static void inherited_method(int x) { int r = returned(x == RARE ? Hidden.inherited_method() : 12); ensures("12", r == 12); }
  @Contract static void interface_starts(int x) { int r = returned(x == RARE ? Hidden.interface_starts() : 12); ensures("12", r == 12); }
  @Contract static void argument(int x) { int r = returned(x == RARE ? Hidden.argument() : 9); ensures("9", r == 9); }
  @Contract static void stored(int x) { int r = returned(x == RARE ? Hidden.stored() : 9); ensures("9", r == 9); }
  @Contract static void constructed(int x) { int r = returned(x == RARE ? Hidden.constructed() : 9); ensures("9", r == 9); }
  @Contract static void fails_to_start(int x) { int r = returned(x == RARE ? Hidden.fails_to_start() : 2); ensures("2", r == 2); }
  @Contract static void is_volatile(int x) { int r = returned(x == RARE ? Hidden.shared : 1); ensures("1", r == 1); }
  @Contract static void is_synchronized(int x) { int r = returned(x == RARE ? Hidden.locked() : 1); ensures("1", r == 1); }
  @Contract static void writes_through_child(int x) { int r = returned(x == RARE ? Hidden.writes_through_child() : 10); ensures("10", r == 10); }
  @Contract static void reads_through_child(int x) { int r = returned(x == RARE ? Hidden.reads_through_child() : 9); ensures("9", r == 9); }
  @Contract static void takes_from_parent(int x) { int r = returned(x == RARE ? Hidden.takes_from_parent() : 1); ensures("1", r == 1); }
}
