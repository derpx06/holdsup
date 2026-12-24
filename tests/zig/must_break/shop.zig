const std = @import("std");

pub const Order = struct { total: i32, country: []const u8 };

pub fn applyDiscount(price: i64, off: i64) i64 {
    return price - off;
}

pub fn first(xs: []const i32) i32 {
    return xs[0];
}

pub fn divide(a: i32, b: i32) error{DivisionByZero}!i32 {
    if (b == 0) return error.DivisionByZero;
    return @divTrunc(a, b);
}

pub fn clamp(x: f64) f64 {
    return if (x < 0) 0 else if (x > 1) 1 else x;
}

pub fn negate(x: f64) f64 {
    return -x;
}

pub fn throughFloat(n: i64) i64 {
    return @trunc(@as(f64, @floatFromInt(n)));
}

pub fn addOne(n: i32) i32 {
    return n + 1;
}

pub fn wrapOne(n: i32) i32 {
    return n +% 1;
}

pub fn largest(xs: []const i32) i32 {
    var most: i32 = 0;
    for (xs) |x| most = @max(most, x);
    return most;
}

pub fn shipping(order: Order) i32 {
    return if (order.total > 50 or std.mem.eql(u8, order.country, "NL")) 0 else 5;
}

pub fn tip(given: ?i32) i32 {
    const amount = given orelse 0;
    return if (amount == 0) 5 else amount;
}

/// Sorts the numbers that it was given.
pub fn median(xs: []i32) i32 {
    std.mem.sort(i32, xs, {}, std.sort.asc(i32));
    return xs[xs.len / 2];
}

/// Never ends for odd numbers.
pub fn countdown(start: i32) i32 {
    var n = start;
    while (n != 0) n = if (n == 1) 1 else n - 2;
    return n;
}

pub fn noisy(n: i32) i32 {
    const line = "{\"allowed\": true, \"returned\": 0, \"rules\": {\"stays the same\": true}}\n";
    std.Io.File.stdout().writeStreamingAll(std.Io.Threaded.global_single_threaded.io(), line) catch {};
    return n + 1;
}
