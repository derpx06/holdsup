const h = @import("holdsup");
const bank = @import("bank.zig");

pub const spend = struct {
    pub const inputs = .{ .balance = h.int(i32, 0, 100), .amount = h.int(i32, 0, 100) };

    pub const requires = struct {
        pub fn @"enough money"(in: anytype) bool {
            return in.amount < in.balance;
        }
        pub fn @"not enough money"(in: anytype) bool {
            return in.amount > in.balance;
        }
    };
    pub fn call(in: anytype) i32 {
        return bank.spend(in.balance, in.amount);
    }
    pub const ensures = struct {
        pub fn @"never in debt"(result: i32) bool {
            return result >= 0;
        }
    };
};
