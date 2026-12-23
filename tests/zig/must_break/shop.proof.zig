const std = @import("std");
const h = @import("holdsup");
const shop = @import("shop.zig");

pub const applyDiscount = struct {
    pub const inputs = .{ .price = h.int(i64, 0, 1_000_000), .off = h.int(i64, 0, 1_000_000) };

    pub fn call(in: anytype) i64 {
        return shop.applyDiscount(in.price, in.off);
    }
    pub const ensures = struct {
        pub fn @"never negative"(result: i64) bool {
            return result >= 0;
        }
        pub fn @"ok: never above the price"(result: i64, in: anytype) bool {
            return result <= in.price;
        }
    };
};

pub const first = struct {
    pub const inputs = .{ .xs = h.list(h.int(i32, 0, 9), 0, 4) };

    pub fn call(in: anytype) i32 {
        return shop.first(in.xs);
    }
};

pub const divide = struct {
    pub const inputs = .{ .a = h.int(i32, -100, 100), .b = h.int(i32, -5, 5) };

    pub fn call(in: anytype) !i32 {
        return shop.divide(in.a, in.b);
    }
    pub fn mayFail(in: anytype) bool {
        return in.b == 1;
    }
};

pub const clamp = struct {
    pub const inputs = .{ .x = h.any_number };

    pub fn call(in: anytype) f64 {
        return shop.clamp(in.x);
    }
    pub const ensures = struct {
        pub fn @"from 0 to 1"(result: f64) bool {
            return result >= 0 and result <= 1;
        }
        pub fn @"ok: from 0 to 1 for numbers"(result: f64, in: anytype) bool {
            return in.x != in.x or (result >= 0 and result <= 1);
        }
    };
};

pub const negate = struct {
    pub const inputs = .{ .x = h.number(-1, 1) };

    pub fn call(in: anytype) f64 {
        return shop.negate(in.x);
    }
    pub const ensures = struct {
        pub fn @"no minus zero"(result: f64) bool {
            return result != 0 or !std.math.signbit(result);
        }
    };
};

pub const throughFloat = struct {
    pub const inputs = .{ .n = h.int(i64, -(1 << 62), 1 << 62) };

    pub fn call(in: anytype) i64 {
        return shop.throughFloat(in.n);
    }
    pub const ensures = struct {
        pub fn exact(result: i64, in: anytype) bool {
            return result == in.n;
        }
        pub fn @"ok: exact for small numbers"(result: i64, in: anytype) bool {
            return @abs(in.n) > 1 << 53 or result == in.n;
        }
    };
};

pub const addOne = struct {
    pub const inputs = .{ .n = h.int(i32, std.math.maxInt(i32) - 3, std.math.maxInt(i32)) };

    pub fn call(in: anytype) i32 {
        return shop.addOne(in.n);
    }
};

pub const wrapOne = struct {
    pub const inputs = .{ .n = h.anyInt(i32) };

    pub fn call(in: anytype) i32 {
        return shop.wrapOne(in.n);
    }
    pub const ensures = struct {
        pub fn grows(result: i32, in: anytype) bool {
            return result > in.n;
        }
    };
};

pub const largest = struct {
    pub const inputs = .{ .xs = h.list(h.int(i32, -9, 9), 1, 4) };

    pub fn call(in: anytype) i32 {
        return shop.largest(in.xs);
    }
    pub const ensures = struct {
        pub fn @"is in the list"(result: i32, in: anytype) bool {
            return std.mem.findScalar(i32, in.xs, result) != null;
        }
    };
};

pub const shipping = struct {
    pub const inputs = .{ .order = h.record(shop.Order, .{ .total = h.int(i32, 0, 100), .country = h.oneOf([]const u8, &.{ "NL", "DE" }) }) };

    pub fn call(in: anytype) i32 {
        return shop.shipping(in.order);
    }
    pub const ensures = struct {
        pub fn @"free from 50"(result: i32, in: anytype) bool {
            return in.order.total < 50 or result == 0;
        }
    };
};

pub const tip = struct {
    pub const inputs = .{ .given = h.optional(h.int(i32, 0, 20)) };

    pub fn call(in: anytype) i32 {
        return shop.tip(in.given);
    }
    pub const ensures = struct {
        pub fn @"keeps what was given"(result: i32, in: anytype) bool {
            return in.given == null or result == in.given.?;
        }
        pub fn @"ok: 5 if nothing was given"(result: i32, in: anytype) bool {
            return in.given != null or result == 5;
        }
    };
};

pub const median = struct {
    pub const inputs = .{ .xs = h.list(h.int(i32, 0, 9), 3, 3) };

    pub fn call(in: anytype) i32 {
        return shop.median(in.xs);
    }
    pub const ensures = struct {
        pub fn @"is in the middle"(result: i32, in: anytype) bool {
            return result == in.xs[1];
        }
        pub fn @"ok: is in the list"(result: i32, in: anytype) bool {
            return std.mem.findScalar(i32, in.xs, result) != null;
        }
    };
};

pub const countdown = struct {
    pub const inputs = .{ .n = h.int(i32, 0, 9) };

    pub fn call(in: anytype) i32 {
        return shop.countdown(in.n);
    }
};

pub const noisy = struct {
    pub const inputs = .{ .n = h.int(i32, 0, 9) };

    pub fn call(in: anytype) i32 {
        return shop.noisy(in.n);
    }
    pub const ensures = struct {
        pub fn @"stays the same"(result: i32, in: anytype) bool {
            return result == in.n;
        }
    };
};
