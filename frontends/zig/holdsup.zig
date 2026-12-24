//! What `*.proof.zig` files use: the ranges for inputs. A contract is a public struct like this one:
//!
//!     pub const divide = struct {
//!         pub const inputs = .{ .a = h.int(i32, -9, 9), .b = h.int(i32, -9, 9) };
//!
//!         pub fn call(in: anytype) !i32 {
//!             return math.divide(in.a, in.b);
//!         }
//!         pub fn mayFail(in: anytype) bool { // the inputs for which `call` may return an error
//!             return in.b == 0;
//!         }
//!         pub const requires = struct {}; // rules `fn (in: anytype) bool` that callers promise
//!         pub const ensures = struct { // rules `fn (result: i32) bool` or `fn (result: i32, in: anytype) bool`
//!             pub fn @"never above a"(result: i32, in: anytype) bool {
//!                 return @abs(result) <= @abs(in.a);
//!             }
//!         };
//!     };
//!
//! Only `inputs` and `call` are needed. A panic, such as an overflow, is never allowed: it ends the process.

const std = @import("std");
const Allocator = std.mem.Allocator;
const Writer = std.Io.Writer;
const Json = std.json.Value;

/// A range of values of type `T`: its form in docs/VIR.md, written as JSON, and how to make a value from its JSON.
pub fn Domain(comptime T: type) type {
    return struct {
        vir: []const u8,
        decode: *const fn (Allocator, Json) anyerror!T,

        pub const Value = T;
    };
}

/// Every value of an integer type.
pub fn anyInt(comptime T: type) Domain(T) {
    return int(T, std.math.minInt(T), std.math.maxInt(T));
}

/// Integers from `min` to `max`, both included.
pub fn int(comptime T: type, comptime min: T, comptime max: T) Domain(T) {
    return .{
        .vir = std.fmt.comptimePrint("{{\"int_range\":[\"{d}\",\"{d}\"]}}", .{ min, max }),
        .decode = struct {
            fn decode(_: Allocator, j: Json) !T {
                return std.fmt.parseInt(T, try text(j), 10);
            }
        }.decode,
    };
}

/// Every f64, including NaN and infinities.
pub const any_number: Domain(f64) = .{ .vir = "{\"f64_any\":true}", .decode = decodeNumber };

/// Every finite f64 from `min` to `max`.
pub fn number(comptime min: f64, comptime max: f64) Domain(f64) {
    const bits = .{ @as(u64, @bitCast(min)), @as(u64, @bitCast(max)) };
    return .{ .vir = std.fmt.comptimePrint("{{\"f64_range\":[\"0x{x:0>16}\",\"0x{x:0>16}\"]}}", bits), .decode = decodeNumber };
}

fn decodeNumber(_: Allocator, j: Json) !f64 {
    return std.fmt.parseFloat(f64, try text(j));
}

pub const boolean: Domain(bool) = .{ .vir = "{\"bool_any\":true}", .decode = struct {
    fn decode(_: Allocator, j: Json) !bool {
        return if (j == .bool) j.bool else error.BadInput;
    }
}.decode };

/// One of these strings (`oneOf([]const u8, &.{ "a", "b" })`) or enum values (`oneOf(Color, &.{ .red, .blue })`).
pub fn oneOf(comptime T: type, comptime values: []const T) Domain(T) {
    comptime var names: [values.len][]const u8 = undefined;
    comptime var virs: [values.len][]const u8 = undefined;
    for (values, &names, &virs) |value, *name, *vir| {
        name.* = if (@typeInfo(T) == .@"enum") @tagName(value) else value;
        vir.* = "[" ++ quoted(name.*) ++ ",{\"unit_any\":true}]";
    }
    const all = names;
    return .{ .vir = "{\"union_of\":[" ++ join(&virs) ++ "]}", .decode = struct {
        fn decode(_: Allocator, j: Json) !T {
            for (all, values) |name, value| if (std.mem.eql(u8, name, try text(j))) return value;
            return error.BadInput;
        }
    }.decode };
}

/// Slices with a length from `min` to `max`. They can be changed.
pub fn list(comptime item: anytype, comptime min: usize, comptime max: usize) Domain([]@TypeOf(item).Value) {
    const Item = @TypeOf(item).Value;
    return .{
        .vir = std.fmt.comptimePrint("{{\"array_of\":{s},\"min\":{d},\"max\":{d}}}", .{ item.vir, min, max }),
        .decode = struct {
            fn decode(arena: Allocator, j: Json) ![]Item {
                if (j != .array) return error.BadInput;
                const out = try arena.alloc(Item, j.array.items.len);
                for (j.array.items, out) |x, *to| to.* = try item.decode(arena, x);
                return out;
            }
        }.decode,
    };
}

/// A `T`, with a range for each field: `record(Box, .{ .width = int(u32, 0, 9), .height = int(u32, 0, 9) })`. If `T` is a tuple,
/// leave out the names.
pub fn record(comptime T: type, comptime fields: anytype) Domain(T) {
    const names = @typeInfo(@TypeOf(fields)).@"struct".field_names;
    comptime var virs: [names.len][]const u8 = undefined;
    for (names, &virs) |name, *vir| vir.* = "[" ++ quoted(name) ++ "," ++ @field(fields, name).vir ++ "]";
    return .{ .vir = "{\"record_of\":[" ++ join(&virs) ++ "]}", .decode = struct {
        fn decode(arena: Allocator, j: Json) !T {
            var out: T = undefined;
            inline for (names, 0..) |name, i| {
                const x = switch (j) {
                    .object => |o| o.get(name) orelse return error.BadInput,
                    .array => |a| a.items[i],
                    else => return error.BadInput,
                };
                @field(out, name) = try @field(fields, name).decode(arena, x);
            }
            return out;
        }
    }.decode };
}

/// A value or null.
pub fn optional(comptime item: anytype) Domain(?@TypeOf(item).Value) {
    return .{ .vir = "{\"option_of\":" ++ item.vir ++ "}", .decode = struct {
        fn decode(arena: Allocator, j: Json) !?@TypeOf(item).Value {
            return if (j == .null) null else try item.decode(arena, j);
        }
    }.decode };
}

fn text(j: Json) ![]const u8 {
    return switch (j) {
        .string, .number_string => |s| s,
        else => error.BadInput,
    };
}

fn join(comptime parts: []const []const u8) []const u8 {
    comptime var out: []const u8 = "";
    for (parts, 0..) |part, i| out = out ++ (if (i == 0) "" else ",") ++ part;
    return out;
}

fn quoted(comptime s: []const u8) []const u8 {
    for (s) |c| if (c < ' ' or c == '"' or c == '\\') @compileError("names can't have quotes, backslashes or control characters: " ++ s);
    return "\"" ++ s ++ "\"";
}

// ---- The runner. One JSON object per line each way; see protocol/PROTOCOL.md. ----

/// Everything that `inputs` describes, as a struct with the same names.
fn Inputs(comptime C: type) type {
    const names = @typeInfo(@TypeOf(C.inputs)).@"struct".field_names;
    comptime var types: [names.len]type = undefined;
    for (names, &types) |name, *T| T.* = @TypeOf(@field(C.inputs, name)).Value;
    return @Struct(.auto, null, names, &types, &@splat(.{}));
}

fn rules(comptime C: type, comptime kind: []const u8) []const [:0]const u8 {
    return if (@hasDecl(C, kind)) @typeInfo(@field(C, kind)).@"struct".decl_names else &.{};
}

/// The names of the contracts in a proof file.
fn contracts(comptime File: type) []const [:0]const u8 {
    comptime var out: []const [:0]const u8 = &.{};
    for (@typeInfo(File).@"struct".decl_names) |name| {
        const d = @field(File, name);
        if (@TypeOf(d) == type and @typeInfo(d) == .@"struct" and @hasDecl(d, "inputs") and @hasDecl(d, "call")) out = out ++ .{name};
    }
    return out;
}

var in_buffer: [1 << 24]u8 = undefined;

/// Each proof file comes with its path and its source. The protocol goes through the files that HOLDSUP_REQUESTS and HOLDSUP_REPLIES
/// name. Standard output is for what the code prints.
pub fn run(init: std.process.Init, comptime files: anytype) !void {
    const cwd = std.Io.Dir.cwd();
    const input = try cwd.openFile(init.io, init.environ_map.get("HOLDSUP_REQUESTS").?, .{});
    const output = try cwd.openFile(init.io, init.environ_map.get("HOLDSUP_REPLIES").?, .{ .mode = .write_only });
    var reader = input.readerStreaming(init.io, &in_buffer);
    var out_buffer: [4096]u8 = undefined;
    var writer = output.writerStreaming(init.io, &out_buffer);
    const w = &writer.interface;

    while (try reader.interface.takeDelimiter('\n')) |line| {
        var arena: std.heap.ArenaAllocator = .init(std.heap.page_allocator);
        defer arena.deinit();
        const request = (try std.json.parseFromSliceLeaky(Json, arena.allocator(), line, .{ .parse_numbers = false })).object;
        const op = try text(request.get("op").?);
        if (std.mem.eql(u8, op, "describe")) {
            try describe(w, files);
        } else if (std.mem.eql(u8, op, "call")) {
            const id = try text(request.get("contract").?);
            // Zig has no two declarations with one name in a file, so every id is there once.
            inline for (files) |file| inline for (comptime contracts(file[1])) |name| {
                if (std.mem.eql(u8, id, file[0] ++ "#" ++ name)) {
                    call(w, @field(file[1], name), arena.allocator(), request.get("inputs").?) catch |e| {
                        w.end = 0;
                        try w.print("{{\"error\":\"{s}\"}}", .{@errorName(e)});
                    };
                }
            };
        } else try w.writeAll("{\"error\":\"unknown request\"}");
        try w.writeByte('\n');
        try w.flush();
    }
}

fn describe(w: *Writer, comptime files: anytype) !void {
    try w.writeAll("{\"protocol\":1,\"language\":\"zig\",\"contracts\":[");
    comptime var first = true;
    inline for (files) |file| inline for (comptime contracts(file[1])) |name| {
        const C = @field(file[1], name);
        const at = std.mem.find(u8, file[2], "pub const " ++ name ++ " ") orelse 0;
        const code = file[2][at..];
        if (!first) try w.writeByte(',');
        first = false;
        try w.writeAll("{\"id\":");
        try string(w, file[0] ++ "#" ++ name);
        try w.print(",\"label\":\"{s}\",\"file\":", .{name});
        try string(w, file[0]);
        try w.print(",\"line\":{d},\"inputs\":[", .{1 + std.mem.countScalar(u8, file[2][0..at], '\n')});
        inline for (@typeInfo(@TypeOf(C.inputs)).@"struct".field_names, 0..) |input, i| {
            try w.print("{s}[\"{s}\",{s}]", .{ if (i == 0) "" else ",", input, @field(C.inputs, input).vir });
        }
        try w.writeByte(']');
        inline for (.{ "requires", "ensures" }) |kind| {
            try w.print(",\"{s}\":[", .{kind});
            inline for (comptime rules(C, kind), 0..) |rule, i| {
                try w.print("{s}{{\"name\":", .{if (i == 0) "" else ","});
                try string(w, rule);
                try w.writeAll(",\"text\":");
                try string(w, source(code, rule) orelse source(file[2], rule) orelse rule);
                try w.writeByte('}');
            }
            try w.writeByte(']');
        }
        try w.writeAll(",\"may_fail\":");
        if (@hasDecl(C, "mayFail")) try string(w, source(code, "mayFail") orelse "mayFail") else try w.writeAll("null");
        try w.writeByte('}');
    };
    try w.writeAll("]}");
}

/// The source of a rule, to show to people: the first `return` of the function with this name.
fn source(code: []const u8, name: []const u8) ?[]const u8 {
    var from: usize = 0;
    while (std.mem.findPos(u8, code, from, name)) |at| : (from = at + 1) {
        const before = std.mem.trimEnd(u8, code[0..at], "@\"");
        if (!std.mem.endsWith(u8, before, "fn ")) continue;
        const start = (std.mem.findPos(u8, code, at, "return ") orelse return null) + "return ".len;
        const end = std.mem.findScalarPos(u8, code, start, ';') orelse return null;
        return code[start..end];
    }
    return null;
}

fn call(w: *Writer, comptime C: type, arena: Allocator, json: Json) !void {
    inline for (comptime rules(C, "requires")) |rule| {
        if (!@field(C.requires, rule)(try fresh(C, arena, json))) return w.writeAll("{\"allowed\":false}");
    }
    const outcome = C.call(try fresh(C, arena, json));
    const result = if (@typeInfo(@TypeOf(outcome)) == .error_union) outcome catch |e| {
        const allowed = @hasDecl(C, "mayFail") and C.mayFail(try fresh(C, arena, json));
        return w.print("{{\"allowed\":true,\"threw\":\"error.{s}\",\"may_fail\":{}}}", .{ @errorName(e), allowed });
    } else outcome;
    // Before the rules, which could change it.
    try w.writeAll("{\"allowed\":true,\"returned\":");
    try write(w, result);
    try w.writeAll(",\"rules\":{");
    inline for (comptime rules(C, "ensures"), 0..) |name, i| {
        const rule = @field(C.ensures, name);
        const alone = @typeInfo(@TypeOf(rule)).@"fn".param_types.len == 1;
        const holds = if (alone) rule(result) else rule(result, try fresh(C, arena, json));
        if (i > 0) try w.writeByte(',');
        try string(w, name);
        try w.print(":{}", .{holds});
    }
    try w.writeAll("}}");
}

/// Fresh values each time, so that code which changes its inputs can't affect the rules.
fn fresh(comptime C: type, arena: Allocator, json: Json) !Inputs(C) {
    var in: Inputs(C) = undefined;
    inline for (@typeInfo(Inputs(C)).@"struct".field_names) |name| {
        @field(in, name) = try @field(C.inputs, name).decode(arena, json.object.get(name) orelse return error.BadInput);
    }
    return in;
}

fn string(w: *Writer, s: []const u8) !void {
    if (std.unicode.utf8ValidateSlice(s)) return std.json.Stringify.encodeJsonString(s, .{}, w);
    try w.writeByte('[');
    for (s, 0..) |c, i| try w.print("{s}{d}", .{ if (i == 0) "" else ",", c });
    try w.writeByte(']');
}

/// Any value. What JSON can't hold is written as the name of its type.
fn write(w: *Writer, v: anytype) !void {
    const T = @TypeOf(v);
    switch (@typeInfo(T)) {
        .void, .null => try w.writeAll("null"),
        .bool => try w.print("{}", .{v}),
        .int, .comptime_int => {
            const small = v >= -(1 << 53) and v <= 1 << 53;
            try w.print("{s}{d}{s}", .{ if (small) "" else "\"", v, if (small) "" else "\"" });
        },
        .float => if (std.math.isNan(v)) {
            try w.writeAll("\"NaN\"");
        } else if (std.math.isInf(v)) {
            try w.writeAll(if (v > 0) "\"Infinity\"" else "\"-Infinity\"");
        } else if (v == 0 and std.math.signbit(v)) {
            try w.writeAll("\"-0\"");
        } else try w.print("{e}", .{v}),
        .optional => if (v) |x| try write(w, x) else try w.writeAll("null"),
        .@"enum" => try string(w, std.enums.tagName(T, v) orelse "an enum value without a name"),
        .array => try write(w, @as([]const std.meta.Child(T), &v)),
        .pointer => |p| if (p.size == .slice) {
            if (p.child == u8) return string(w, v);
            try w.writeByte('[');
            for (v, 0..) |x, i| {
                if (i > 0) try w.writeByte(',');
                try write(w, x);
            }
            try w.writeByte(']');
        } else if (p.size == .one and @typeInfo(p.child) != .@"opaque" and @typeInfo(p.child) != .@"fn") {
            try write(w, v.*);
        } else try string(w, @typeName(T)),
        .@"struct" => |s| {
            try w.writeByte(if (s.is_tuple) '[' else '{');
            inline for (s.field_names, 0..) |name, i| {
                if (i > 0) try w.writeByte(',');
                if (!s.is_tuple) {
                    try string(w, name);
                    try w.writeByte(':');
                }
                try write(w, @field(v, name));
            }
            try w.writeByte(if (s.is_tuple) ']' else '}');
        },
        .@"union" => |u| if (u.tag_type == null) try string(w, @typeName(T)) else switch (v) {
            inline else => |x, tag| {
                try w.writeByte('{');
                try string(w, @tagName(tag));
                try w.writeByte(':');
                try write(w, x);
                try w.writeByte('}');
            },
        },
        else => try string(w, @typeName(T)),
    }
}

/// Checks the proof files in these files and folders, or in the whole project if there are none. It belongs into a test:
///
///     test "contracts" {
///         try @import("holdsup").checkContracts(&.{"src"}, .{});
///     }
///
/// Zig's tests are fixed when they are compiled, so this is one test for all rules. It fails after it has said what is wrong with each.
///
/// A test that passes is no proof. holdsup can only run Zig code on many inputs, which it calls TESTED. `accept` says which verdicts
/// besides PROVEN pass: BOUNDED, TESTED or UNKNOWN.
///
/// It needs holdsup's engine, on PATH or where the environment variable HOLDSUP_BIN says.
///
/// `zig build` runs a test again only if something changed that it knows of, and it doesn't know what the engine reads. So `build.zig` needs
/// `run.has_side_effects = true` for the step that runs the test, and `run.setCwd(b.path("."))`, because that is where the paths start.
pub fn checkContracts(paths: []const []const u8, options: struct { accept: []const []const u8 = &.{"TESTED"} }) !void {
    var arena_state: std.heap.ArenaAllocator = .init(std.testing.allocator);
    defer arena_state.deinit();
    const arena = arena_state.allocator();

    const set = std.testing.environ.getAlloc(arena, "HOLDSUP_BIN") catch "";
    var arguments: std.ArrayList([]const u8) = .empty;
    const windows = @import("builtin").os.tag == .windows;
    const bin = if (windows) try windowsEngine(arena, set, std.testing.environ.getAlloc(arena, "PATH") catch "") else if (set.len == 0) "holdsup" else set;
    try arguments.appendSlice(arena, &.{ bin, "check", "--json", "--language", "zig" });
    for (options.accept) |a| try arguments.appendSlice(arena, &.{ "--accept", a });
    for (paths) |p| try arguments.append(arena, if (std.mem.startsWith(u8, p, "-")) try std.fmt.allocPrint(arena, "./{s}", .{p}) else p);

    const ran = std.process.run(arena, std.testing.io, .{ .argv = arguments.items }) catch |e| {
        return wrong("holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.\n{s}", .{@errorName(e)});
    };
    const lenient: std.json.ParseOptions = .{ .ignore_unknown_fields = true };
    const version = std.json.parseFromSliceLeaky(struct { schema: i64 }, arena, ran.stdout, lenient) catch
        return wrong("holdsup stopped without a result: {s}", .{ran.stderr});
    if (version.schema != 1) return wrong("this version of holdsup prints results that this package can't read", .{});
    const report = try std.json.parseFromSliceLeaky(struct {
        errors: []struct { file: []const u8, line: u64, message: []const u8 },
        results: []struct { id: []const u8, ok: bool, message: []const u8 },
        left_out: u64 = 0,
    }, arena, ran.stdout, lenient);

    for (report.errors) |e| wrong("{s}:{d}: {s}", .{ e.file, e.line, e.message }) catch {};
    if (report.errors.len > 0) return error.ContractsFailed;
    if (report.left_out > 0) return wrong("holdsup left out {d} proof files, so this would pass without them", .{report.left_out});
    if (report.results.len == 0) return wrong("holdsup found no contracts", .{});
    // What holdsup says about files that it didn't check.
    if (ran.stderr.len > 0) std.debug.print("\n{s}", .{ran.stderr});
    var failed = false;
    for (report.results) |r| {
        if (r.ok) continue;
        failed = true;
        wrong("{s}\n{s}", .{ r.id, r.message }) catch {};
    }
    if (failed) return error.ContractsFailed;
}

/// The full path of the engine on Windows. A script would be run by cmd.exe, which also runs what comes after an `&` in a path.
fn windowsEngine(arena: std.mem.Allocator, set: []const u8, path: []const u8) ![]const u8 {
    const bare = std.mem.trimEnd(u8, set, ". ");
    for ([_][]const u8{ ".cmd", ".bat" }) |end| {
        if (std.ascii.endsWithIgnoreCase(bare, end)) return wrong("HOLDSUP_BIN has to be holdsup.exe itself, not a script", .{});
    }
    const name = if (set.len == 0) "holdsup" else set;
    const placed = std.mem.indexOfAny(u8, name, "/\\:") != null;
    var folders = std.mem.tokenizeScalar(u8, if (placed) "." else path, ';');
    while (folders.next()) |folder| {
        if (!placed and !std.fs.path.isAbsolute(folder)) continue;
        const start = if (placed) name else try std.fmt.allocPrint(arena, "{s}/{s}", .{ folder, name });
        for ([_][]const u8{ "", ".exe" }) |end| {
            const file = try std.fmt.allocPrint(arena, "{s}{s}", .{ start, end });
            if (!std.ascii.endsWithIgnoreCase(file, ".exe")) continue;
            const stat = std.Io.Dir.cwd().statFile(std.testing.io, file, .{}) catch continue;
            if (stat.kind == .file) return file;
        }
    }
    return wrong("holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.", .{});
}

fn wrong(comptime format: []const u8, arguments: anytype) error{ContractsFailed} {
    std.debug.print("\n" ++ format ++ "\n", arguments);
    return error.ContractsFailed;
}
