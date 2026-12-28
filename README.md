# holdsup

**Does your code hold up?** Write down what a function promises. holdsup proves that it keeps that promise for *every* input you allow, or
shows you an input that breaks it.

```ts
// discount.ts
export function applyDiscount(price: number, off: number): number {
  return price - off;
}
```

```ts
// discount.proof.ts
import { contract, int } from "holdsup";
import { applyDiscount } from "./discount";

contract(applyDiscount, {
  inputs: { price: int(0, 1_000_000), off: int(0, 1_000_000) },
  ensures: {
    "never negative": (result) => result >= 0,
    "never above the price": (result, { price }) => result <= price,
  },
});
```

Add one line to your usual tests:

```ts
// contracts.test.ts
import { checkContracts } from "holdsup/vitest"; // or "holdsup/jest", or "holdsup/node" for Node's own test runner

checkContracts("src");
```

Every rule is now a test. This one fails, because the discount can be larger than the price:

```text
 ✓ contracts.test.ts > src/discount.proof.ts#applyDiscount > never fails 2ms
 × contracts.test.ts > src/discount.proof.ts#applyDiscount > never negative 1ms
   → BROKEN: applyDiscount(price: 0, off: 1) returned -1
  expected result >= 0
  src/discount.ts:1, confirmed by running your code
 ✓ contracts.test.ts > src/discount.proof.ts#applyDiscount > never above the price 0ms
```

A test that passes covers all 1,000,002,000,001 combinations. The whole run takes about a second. The code itself stays as it is: contracts live in files
of their own.

> **Status: beta.** holdsup is attacked again and again to find a `PROVEN` that isn't true. So far every complete round has found some, a few of
> them in ordinary code. They are fixed, except for a few rare ones, and more rounds are to come, so take a `PROVEN` as very strong testing and
> not as a guarantee. [docs/SOUNDNESS.md](docs/SOUNDNESS.md) lists every such mistake so far, also the open ones. **C and C++ are experimental.**
> The tests run on Linux, macOS and Windows: [what works where](docs/LANGUAGE_SUPPORT.md#operating-systems).
>
> Nothing is published on npm, PyPI or anywhere else yet. holdsup proves small, pure functions well: prices, limits, permissions,
> dates, conversions. It says `UNKNOWN` for much else. **On new code, expect about one function in four to be fully proven:** 10 of 38 functions
> from real open-source projects that nobody had looked at before (third trial), after 8 of 33 in the second and 9 of 39 in the first. No trial found a false `PROVEN`, and
> the second one found a real bug in a well-known date library.

## Get started

holdsup is not on npm or PyPI yet. Download it from the [releases page](https://github.com/derpx06/holdsup/releases), or
[build it yourself](#build-it-yourself) if there is no release there. TypeScript and JavaScript need Node.js 22.15 or newer, Python needs 3.10 or newer.

| System | `SYSTEM` in the archive's name | End of the Python package's name | npm engine package |
|---|---|---|---|
| Linux, x64 | `linux-x64` | `manylinux_2_27_x86_64.whl` | `holdsup-linux-x64` |
| Linux, ARM (glibc 2.38 or newer) | `linux-arm64` | `manylinux_2_38_aarch64.whl` | `holdsup-linux-arm64` |
| macOS, Apple silicon | `macos-arm64` | `macosx_13_0_arm64.whl` | `holdsup-darwin-arm64` |
| macOS, Intel | `macos-x64` | `macosx_13_0_x86_64.whl` | `holdsup-darwin-x64` |
| Windows, x64 | `windows-x64` | `win_amd64.whl` | `holdsup-win32-x64` |
| Windows, ARM | `windows-arm64` | `win_arm64.whl` | `holdsup-win32-arm64` |

**TypeScript and JavaScript.** Download the two files and install both together:

```sh
npm install --save-dev ./holdsup-0.1.0.tgz ./holdsup-linux-x64-0.1.0.tgz
```

**Python.**

```sh
pip install ./holdsup-0.1.0-py3-none-manylinux_2_27_x86_64.whl
```

**The `holdsup` command, and every other language.** Unpack the archive and put its folder on your `PATH`. The libraries for the
other languages are in its `frontends` folder.

```sh
tar -xzf holdsup-0.1.0-linux-x64.tar.gz
export PATH="$PWD/holdsup-0.1.0-linux-x64:$PATH"
holdsup doctor                                          # says which tools are missing
```

On Windows, unpack with the same `tar` command and add the folder to `Path` in the system's settings. If macOS refuses to run a
downloaded program, remove its quarantine mark: `xattr -dr com.apple.quarantine holdsup-0.1.0-macos-arm64`.

### Build it yourself

You need [Rust](https://rustup.rs) 1.89 or newer, Node.js 22.15 or newer, and [uv](https://docs.astral.sh/uv/).

```sh
git clone https://github.com/derpx06/holdsup && cd holdsup
sh scripts/get-z3.sh                                    # the solver, about 40 MB, checked against a fixed checksum
rustup target add x86_64-unknown-linux-musl
sh scripts/packages.sh linux-x64 x86_64-unknown-linux-musl manylinux_2_27_x86_64
```

On other systems, the last two lines are:

| System | Target for `rustup` | `scripts/packages.sh` |
|---|---|---|
| Linux on ARM | `aarch64-unknown-linux-musl` | `linux-arm64 aarch64-unknown-linux-musl manylinux_2_38_aarch64` |
| macOS on Apple silicon | `aarch64-apple-darwin` | `macos-arm64 aarch64-apple-darwin macosx_13_0_arm64` |
| macOS on Intel | `x86_64-apple-darwin` | `macos-x64 x86_64-apple-darwin macosx_13_0_x86_64` |
| Windows | `x86_64-pc-windows-msvc` | `windows-x64 x86_64-pc-windows-msvc win_amd64` |
| Windows on ARM | `aarch64-pc-windows-msvc` | `windows-arm64 aarch64-pc-windows-msvc win_arm64` |

On Windows, run these scripts in the Git Bash that comes with [Git](https://git-scm.com). holdsup itself doesn't need it. Not every language can be checked on every
system: [which ones, and how we know](docs/LANGUAGE_SUPPORT.md#operating-systems).

### Then, in your own project

| Language | Install | Test |
|---|---|---|
| TypeScript, JavaScript | `npm install --save-dev holdsup-0.1.0.tgz holdsup-linux-x64-0.1.0.tgz` | `checkContracts("src")` from `holdsup/vitest`, `/jest` or `/node` |
| Python | `pip install holdsup-0.1.0-*.whl` | `test_contracts = check_contracts("src")` from `holdsup.testing`, or its `ContractTests` for unittest |
| Go | `go get github.com/derpx06/holdsup/frontends/go`, and [the command](#get-started) | `holdsuptest.Check(t, "./...")` |
| Rust | the crate from `frontends/rust`, and [Kani](https://model-checking.github.io/kani/install-guide.html) | `holdsup::check("src", &[])` in a `#[test]` |
| Java | the package from `frontends/java`, and JBMC | `Contracts.check("src/test/java")` in a `@Test` |
| C, C++ | `holdsup.h` and `holdsup_test.h`, CBMC and clang | `holdsup_check_contracts(paths, NULL)` in a test program for CTest |
| Ruby (tested, not proven) | the gem from `frontends/ruby` | `check_contracts "lib"` in Minitest or RSpec |
| PHP (tested, not proven) | the package from `frontends/php` | `checkContracts('src')` in a PHPUnit test |
| Perl (tested, not proven) | the package from `frontends/perl` | `check_contracts('lib')` in a `.t` file |
| Lua (tested, not proven) | the rock from `frontends/lua` | `check_contracts({ "src" })` for busted, or plain Lua |
| C# (tested, not proven) | the package from `frontends/csharp` | `Contracts.Check(["Proofs"])` in a `[Fact]` or `[Test]` |
| Kotlin (tested, not proven) | the package from `frontends/kotlin`, and `kotlinc` | `@Test fun contracts() = checkContracts("src/test/kotlin")` |
| Swift (tested, not proven) | the package from `frontends/swift` | `try checkContracts(["Contracts"])` in a `@Test` |
| Dart (tested, not proven) | the package from `frontends/dart` | `checkContracts(['test'])` in a `test` |
| Elixir (tested, not proven) | the package from `frontends/elixir` | `check_contracts(["test"])` in an ExUnit case |
| Scala (tested, not proven) | the package from `frontends/scala`, and `scalac` | `holdsup.checkContracts(Seq("src/test/scala"))` in a munit test |
| Julia (tested, not proven) | the package from `frontends/julia` | `check_contracts(["test"])` in a `@testset` |
| R (tested, not proven) | the package from `frontends/r` | `holdsup::check_contracts("contracts")` in a `test_that` |
| OCaml (tested, not proven) | the library from `frontends/ocaml` | `Holdsup.check_contracts ["contracts"]` in a test program for dune |
| Haskell (tested, not proven) | the package from `frontends/haskell` | `checkContracts ["test"]` in a test suite for Cabal |
| Zig (tested, not proven) | the package from `frontends/zig` | `checkContracts(&.{"src"}, .{})` in a `test` block |

The [skill for AI agents](integrations/skills/holdsup/references) has a short page with a complete example for each of them.

## What the answers mean

| | | Exit code |
|---|---|---|
| `PROVEN` | True for every allowed input | 0 |
| `BROKEN` | Here is an input that breaks it. holdsup ran your real function to be sure | 1 |
| `VACUOUS` | The rule says nothing: the contract allows no input at all, or the function never returns | 1 |
| `BOUNDED` | True as far as holdsup looked, but longer loops or lists were not covered | 2 |
| `TESTED` | Many inputs tried, none failed. Not a proof | 2 |
| `UNKNOWN` | holdsup can't tell, and says why | 2 |
| `ERROR` | The check itself did not work | 3 |

It never guesses. If holdsup doesn't understand a line that matters, the answer is `UNKNOWN`.

## Languages

| How | Languages | Best answer |
|---|---|---|
| holdsup reads the code itself | TypeScript, JavaScript, Python, Go | `PROVEN` |
| An existing verifier does the proof | Rust ([Kani](https://github.com/model-checking/kani)), C and C++ ([CBMC](https://github.com/diffblue/cbmc)), Java (JBMC) | `PROVEN` |
| holdsup runs the code on many inputs | Ruby, PHP, C#, Kotlin, Swift, Scala, Dart, Elixir, Haskell, OCaml, Julia, R, Lua, Perl, Zig | `TESTED` |

Each has examples in [`examples/`](examples). [What each one supports](docs/LANGUAGE_SUPPORT.md). Any other language can join
[with one small program](docs/ADDING_A_LANGUAGE.md).

## If an AI writes your code

An agent that is asked to make a check pass can also weaken the check. holdsup is built to notice.

- **`holdsup lock`** records the contracts that a person has read.
- **`holdsup gate --base main`** compares a change with the contracts approved in `main`. It stops a change that deletes a contract,
  narrows its inputs, loosens a rule, lowers a limit, points it at another function or edits its own lock. The solver decides whether a
  new rule is weaker, and shows a case that slips through.
- **`holdsup review`** shows each rule and range next to what your code really returns, so that you can spot a rule that says the wrong thing. A rule that
  only says `result <= price` is proven also for a discount that returns `-1000`.
- **`holdsup strength`** plants small bugs and shows the ones your contract would miss:

  ```text
  ~ WEAK    w.proof.ts#max
      0 of 1 deliberate bugs caught
      If max(a: 1, b: 0) returned 0, this contract would still pass. Now it returned 1.
        line 2: a choice the wrong way round
  ```

  `STRONG` means that it caught them, and `UNDECIDED` that it couldn't tell for most of them.
- **A [skill](integrations/skills/holdsup/SKILL.md) for AI agents** explains how to write good contracts, what to do with each answer, and which changes a
  person has to hear about. `holdsup init --agents` adds it to your project.
- **`holdsup mcp`** lets an agent check its own work. It can't approve anything.

The gate needs [a few repository settings](docs/CI.md). Without them, anyone who can push to the repository can get around it.

## The command

The packages for npm and Python bring the engine along. For the other languages, and for CI, take it from the archive or build it with
`cargo build --release`. Put its folder on your `PATH`, or set `HOLDSUP_BIN` to the program.

```text
holdsup check [PATH...]     check contracts. --changed for only what your edits affect
holdsup explain ID          what a result means, and what to do about it
holdsup review [PATH...]    show what each contract allows and what the code then does
holdsup strength [PATH...]  find contracts that are too weak
holdsup lock                record approved contracts
holdsup gate --base REF     check a proposed change
holdsup init, doctor, mcp   set up a project, look for missing tools, serve an AI agent
```

`--json` works with most of them. `--two-solvers` calls something `PROVEN` only if a second, independent solver agrees.

## How far to trust it

[How it works](docs/HOW_IT_WORKS.md), on one example. A `BROKEN` is certain: your function ran and failed. A `PROVEN` rests on holdsup's own translation of your code and on the
[Z3](https://github.com/Z3Prover/z3) solver. Both are tested hard, against the real languages and against trying every input, but they are not themselves
proven. [What it rests on](docs/THREAT_MODEL.md), and [every mistake found so far](docs/SOUNDNESS.md).

**holdsup runs the code it checks.** Check code you don't trust in a container, without secrets.

## Thanks

[Rattle](https://github.com/anthropics/rattle) showed how good this can feel, for a language of its own. If you write new code and want proofs down to the machine code, look
there. [How the two differ, and other tools](docs/DECISIONS.md).

Apache-2.0
