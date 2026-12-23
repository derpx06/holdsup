const h = @import("holdsup");
const discount = @import("discount.zig");

pub const applyDiscount = struct {
    pub const inputs = .{ .price = h.int(i64, 0, 1_000_000), .off = h.int(i64, 0, 1_000_000) };

    pub fn call(in: anytype) i64 {
        return discount.applyDiscount(in.price, in.off);
    }
    pub const ensures = struct {
        pub fn @"never negative"(result: i64) bool {
            return result >= 0;
        }
        pub fn @"never above the price"(result: i64, in: anytype) bool {
            return result <= in.price;
        }
    };
};

pub const applyDiscountFixed = struct {
    pub const inputs = .{ .price = h.int(i64, 0, 1_000_000), .off = h.int(i64, 0, 1_000_000) };

    pub fn call(in: anytype) i64 {
        return discount.applyDiscountFixed(in.price, in.off);
    }
    pub const ensures = applyDiscount.ensures;
};
