const std = @import("std");

pub fn build(b: *std.Build) void {
    const target = b.standardTargetOptions(.{});
    const tests = b.addTest(.{ .root_module = b.createModule(.{
        .root_source_file = b.path("src/shop.zig"),
        .target = target,
        .imports = &.{.{ .name = "holdsup", .module = b.dependency("holdsup", .{}).module("holdsup") }},
    }) });
    const run = b.addRunArtifact(tests);
    run.has_side_effects = true;
    run.setCwd(b.path("."));
    b.step("test", "Run the tests").dependOn(&run.step);
}
