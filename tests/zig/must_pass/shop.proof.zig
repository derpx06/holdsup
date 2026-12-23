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
        pub fn @"never above the price"(result: i64, in: anytype) bool {
            return result <= in.price;
        }
    };
};

pub const half = struct {
    pub const inputs = .{ .x = h.number(-1000, 1000) };

    pub fn call(in: anytype) f64 {
        return shop.half(in.x);
    }
    pub const ensures = struct {
        pub fn @"twice is the whole"(result: f64, in: anytype) bool {
            return result * 2 == in.x or @abs(in.x) < 1e-300;
        }
    };
};

pub const kind = struct {
    pub const inputs = .{ .x = h.any_number };

    pub fn call(in: anytype) []const u8 {
        return shop.kind(in.x);
    }
    pub const ensures = struct {
        pub fn NaN(result: []const u8, in: anytype) bool {
            return std.mem.eql(u8, result, "nan") == (in.x != in.x);
        }
        pub fn infinities(result: []const u8, in: anytype) bool {
            return std.mem.eql(u8, result, "infinite") == (@abs(in.x) == std.math.inf(f64));
        }
        pub fn @"minus zero"(result: []const u8, in: anytype) bool {
            return std.mem.eql(u8, result, "minus zero") == (@as(u64, @bitCast(in.x)) == 1 << 63);
        }
    };
};

pub const following = struct {
    pub const inputs = .{ .n = h.int(i64, std.math.minInt(i64), std.math.maxInt(i64) - 1) };

    pub fn call(in: anytype) i64 {
        return shop.following(in.n);
    }
    pub const ensures = struct {
        pub fn exact(result: i64, in: anytype) bool {
            return result - 1 == in.n;
        }
    };
};

pub const total = struct {
    pub const inputs = .{ .xs = h.list(h.int(i32, -100, 100), 0, 6) };

    pub fn call(in: anytype) i32 {
        return shop.total(in.xs);
    }
    pub const ensures = struct {
        pub fn @"within bounds"(result: i32, in: anytype) bool {
            return @abs(result) <= 100 * in.xs.len;
        }
    };
};

pub const area = struct {
    pub const inputs = .{ .box = h.record(shop.Box, .{ .width = h.int(u32, 0, 50), .height = h.int(u32, 0, 50) }) };

    pub fn call(in: anytype) u32 {
        return shop.area(in.box);
    }
    pub const ensures = struct {
        pub fn @"zero only without a side"(result: u32, in: anytype) bool {
            return (result == 0) == (in.box.width == 0 or in.box.height == 0);
        }
    };
};

pub const initial = struct {
    pub const inputs = .{ .name = h.optional(h.oneOf([]const u8, &.{ "Ann", "Bob" })) };

    pub fn call(in: anytype) u8 {
        return shop.initial(in.name);
    }
    pub const ensures = struct {
        pub fn @"of the name"(result: u8, in: anytype) bool {
            return result == if (in.name) |name| name[0] else '?';
        }
    };
};

pub const drain = struct {
    pub const inputs = .{ .xs = h.list(h.int(i32, 0, 9), 0, 5) };

    pub fn call(in: anytype) i32 {
        return shop.drain(in.xs);
    }
    pub const ensures = struct {
        pub fn @"adds what it was given"(result: i32, in: anytype) bool {
            return result == shop.total(in.xs);
        }
    };
};

pub const noisy = struct {
    pub const inputs = .{ .n = h.int(i32, 0, 9) };

    pub fn call(in: anytype) i32 {
        return shop.noisy(in.n);
    }
    pub const ensures = struct {
        pub fn @"still answers"(result: i32, in: anytype) bool {
            return result == in.n;
        }
    };
};

pub const divide = struct {
    pub const inputs = .{ .a = h.int(i32, -100, 100), .b = h.int(i32, -5, 5) };

    pub fn call(in: anytype) !i32 {
        return shop.divide(in.a, in.b);
    }
    pub fn mayFail(in: anytype) bool {
        return in.b == 0;
    }
    pub const ensures = struct {
        pub fn @"rounds towards zero"(result: i32, in: anytype) bool {
            return result * in.b + @rem(in.a, in.b) == in.a;
        }
    };
};

pub const swap = struct {
    pub const inputs = .{ .pair = h.record(struct { i32, bool }, .{ h.int(i32, 0, 9), h.boolean }) };

    pub fn call(in: anytype) struct { bool, i32 } {
        const swapped = shop.swap(.{ in.pair[0], in.pair[1] });
        return .{ swapped[0], swapped[1] };
    }
    pub const ensures = struct {
        pub fn swapped(result: anytype, in: anytype) bool {
            return result[0] == in.pair[1] and result[1] == in.pair[0];
        }
    };
};

pub const spend = struct {
    pub const inputs = .{ .balance = h.int(u32, 0, 1000), .amount = h.int(u32, 0, 1000) };

    pub const requires = struct {
        pub fn @"enough money"(in: anytype) bool {
            return in.amount <= in.balance;
        }
    };
    // Without that promise, this would overflow.
    pub fn call(in: anytype) u32 {
        return shop.spend(in.balance, in.amount);
    }
};

pub const echo = struct {
    pub const inputs = .{ .v = h.record(shop.Order, .{
        .n = h.anyInt(i64),
        .big = h.anyInt(u64),
        .huge = h.anyInt(i128),
        .x = h.any_number,
        .flag = h.boolean,
        .kind = h.oneOf(shop.Payment, &.{ .card, .cash }),
        .xs = h.list(h.any_number, 0, 3),
        .pair = h.record(@FieldType(shop.Order, "pair"), .{ h.anyInt(i32), h.boolean }),
        .note = h.optional(h.anyInt(i32)),
    }) };

    pub fn call(in: anytype) shop.Order {
        return shop.echo(in.v);
    }
};
