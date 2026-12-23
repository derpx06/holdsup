const std = @import("std");

pub fn discounted(price: i64, off: i64) i64 {
    return @max(0, price - off);
}

test "contracts" {
    const environ = std.testing.environ;
    const proofs = try environ.getAlloc(std.heap.page_allocator, "PROOFS");
    const accept = environ.getAlloc(std.heap.page_allocator, "ACCEPT") catch "TESTED";
    const holdsup = @import("holdsup");
    try holdsup.checkContracts(&.{proofs}, .{ .accept = if (accept.len == 0) &.{} else &.{accept} });
}
