# Zig

holdsup can only test Zig code on many inputs. The best answer is `TESTED`, which is **not a proof**. The names of proof files end with `.proof.zig`.

```zig
const h = @import("holdsup");
const price = @import("price.zig");

pub const applyDiscount = struct {
    pub const inputs = .{ .price = h.int(i64, 0, 1_000_000), .off = h.int(i64, 0, 100) };

    pub fn call(in: anytype) !i64 {
        return price.applyDiscount(in.price, in.off);
    }
    pub fn mayFail(in: anytype) bool { // for which inputs `call` may return an error. A panic is never allowed
        return in.price == 0;
    }
    pub const requires = struct { // leave out what a contract doesn't need
        pub fn @"it fits"(in: anytype) bool {
            return in.off <= in.price;
        }
    };
    pub const ensures = struct { // rules take the result, or the result and the inputs
        pub fn @"never above the price"(result: i64, in: anytype) bool {
            return result <= in.price;
        }
    };
};
```

- **Ranges:** `int(T, min, max)`, `anyInt(T)`, `number(min, max)` or `any_number` for f64, `boolean`, `oneOf(T, &.{ a, b })`, `list(item, min, max)`,
  `record(Box, .{ .width = h.int(i64, 0, 9) })`, `optional(item)`

For the tests, `zig fetch --save` the package (or `.path` in `build.zig.zon`), and write this:

```zig
test "contracts" { // one test for all rules
    try @import("holdsup").checkContracts(&.{"src"}, .{}); // or .{ .accept = &.{ "TESTED", "UNKNOWN" } }
}
```

In `build.zig`, the module of the tests imports `b.dependency("holdsup", .{}).module("holdsup")`, and the step `run = b.addRunArtifact(tests)` needs
`run.has_side_effects = true` and `run.setCwd(b.path("."))`. **Without the first, `zig build test` shows an old result after the code has changed.**
`holdsup` has to be on `PATH`, or in `HOLDSUP_BIN`.
