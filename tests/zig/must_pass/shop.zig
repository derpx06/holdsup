const std = @import("std");

pub const Box = struct { width: u32, height: u32 };
pub const Payment = enum { card, cash };
pub const Order = struct {
    n: i64,
    big: u64,
    huge: i128,
    x: f64,
    flag: bool,
    kind: Payment,
    xs: []f64,
    pair: struct { i32, bool },
    note: ?i32,
};

pub fn applyDiscount(price: i64, off: i64) i64 {
    return @max(0, price - off);
}

pub fn half(x: f64) f64 {
    return x / 2;
}

pub fn kind(x: f64) []const u8 {
    if (std.math.isNan(x)) return "nan";
    if (std.math.isInf(x)) return "infinite";
    return if (x == 0 and std.math.signbit(x)) "minus zero" else "finite";
}

pub fn following(n: i64) i64 {
    return n + 1;
}

pub fn total(xs: []const i32) i32 {
    var sum: i32 = 0;
    for (xs) |x| sum += x;
    return sum;
}

pub fn area(box: Box) u32 {
    return box.width * box.height;
}

pub fn initial(name: ?[]const u8) u8 {
    return if (name) |n| n[0] else '?';
}

/// Overwrites the numbers that it was given.
pub fn drain(xs: []i32) i32 {
    defer @memset(xs, 0);
    return total(xs);
}

/// Writes to standard output, and tries to read an answer.
pub fn noisy(n: i32) i32 {
    const io = std.Io.Threaded.global_single_threaded.io();
    std.Io.File.stdout().writeStreamingAll(io, "to standard output\n{}\n") catch return -1;
    var buffer: [1]u8 = undefined;
    _ = std.Io.File.stdin().readStreaming(io, &.{&buffer}) catch |e| return if (e == error.EndOfStream) n else -1;
    return -1;
}

pub fn divide(a: i32, b: i32) error{DivisionByZero}!i32 {
    if (b == 0) return error.DivisionByZero;
    return @divTrunc(a, b);
}

pub fn swap(pair: struct { i32, bool }) struct { bool, i32 } {
    return .{ pair[1], pair[0] };
}

pub fn spend(balance: u32, amount: u32) u32 {
    return balance - amount;
}

pub fn echo(v: Order) Order {
    return v;
}
