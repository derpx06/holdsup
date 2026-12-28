import { readFileSync } from "node:fs";
import path from "node:path";

export const REPO = "https://github.com/derpx06/holdsup";
/** A link inside the site. It works under any base path. */
export const url = (to = "/") => import.meta.env.BASE_URL.replace(/\/$/, "") + to;
/** A file of the repository, read while building. The site is built from its own folder. */
export const repoFile = (file: string) => readFileSync(path.resolve("..", file), "utf8");

export const escape = (s: string) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
/** Colours the answers in holdsup's output. */
export const verdicts = (output: string) =>
  escape(output).replace(/✓ PROVEN|✗ BROKEN|✗ BLOCKED|✗ VACUOUS|BROKEN:/g, (w) => `<b class="${w.startsWith("✓") ? "ok" : "no"}">${w}</b>`);

export const NAV = [
  ["Install", "/install/"],
  ["Examples", "/examples/"],
  ["Languages", "/languages/"],
  ["AI agents", "/agents/"],
  ["Docs", "/docs/"],
];

// name, what highlights it, the code that is checked, the proof file, proven?
export const LANGUAGES: [string, string, string, string, boolean][] = [
  ["TypeScript", "ts", "typescript/discount.ts", "typescript/discount.proof.ts", true],
  ["Python", "python", "python/discount.py", "python/discount_proof.py", true],
  ["Go", "go", "go/discount.go", "go/discount_holdsup_test.go", true],
  ["Rust", "rust", "rust/src/discount.rs", "rust/src/discount_proof.rs", true],
  ["Java", "java", "java/src/main/java/shop/Discount.java", "java/src/test/java/shop/DiscountProof.java", true],
  ["C", "c", "c/discount.c", "c/discount.proof.c", true],
  ["C#", "csharp", "csharp/Discount.cs", "csharp/Discount.proof.cs", false],
  ["Kotlin", "kotlin", "kotlin/Discount.kt", "kotlin/Discount.proof.kt", false],
  ["Swift", "swift", "swift/Discount.swift", "swift/Discount.proof.swift", false],
  ["Ruby", "ruby", "ruby/discount.rb", "ruby/discount_proof.rb", false],
  ["PHP", "php", "php/discount.php", "php/discount.proof.php", false],
  ["Scala", "scala", "scala/Discount.scala", "scala/Discount.proof.scala", false],
  ["Dart", "dart", "dart/discount.dart", "dart/discount_proof.dart", false],
  ["Elixir", "elixir", "elixir/lib/discount.ex", "elixir/discount_proof.exs", false],
  ["Haskell", "haskell", "haskell/Discount.hs", "haskell/DiscountProof.hs", false],
  ["OCaml", "ocaml", "ocaml/discount.ml", "ocaml/discount_proof.ml", false],
  ["Julia", "julia", "julia/discount.jl", "julia/discount_proof.jl", false],
  ["R", "r", "r/discount.R", "r/discount_proof.R", false],
  ["Lua", "lua", "lua/discount.lua", "lua/discount_proof.lua", false],
  ["Perl", "perl", "perl/Discount.pm", "perl/discount.proof.pl", false],
  ["Zig", "zig", "zig/discount.zig", "zig/discount.proof.zig", false],
];
export const slug = (name: string) => name.toLowerCase().replace("#", "sharp");
