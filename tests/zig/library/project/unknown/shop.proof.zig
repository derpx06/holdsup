const h = @import("holdsup");

// No input is allowed, so nothing can be tried.
pub const discounted = struct {
    pub const inputs = .{ .price = h.int(i64, 0, 100) };

    pub fn call(in: anytype) i64 {
        return in.price;
    }
    pub const requires = struct {
        pub fn small(in: anytype) bool {
            return in.price < 50;
        }
        pub fn large(in: anytype) bool {
            return in.price > 50;
        }
    };
    pub const ensures = struct {
        pub fn @"never negative"(result: i64) bool {
            return result >= 0;
        }
    };
};
