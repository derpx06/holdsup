# Test suites

Each language has a folder here with the same parts.

| Folder | What must happen |
|---|---|
| `must_prove/` | every rule of every contract is `PROVEN` |
| `must_break/` | every rule in `ensures` is `BROKEN`, and the failing input was confirmed on the real code. If a contract has only rules that start with `ok:`, the built-in rule about failing must be `BROKEN`. Only `countdown`, which never ends for some inputs, must be `UNKNOWN`: it could also just be slow |
| `must_refuse/` | every rule in `ensures` is `UNKNOWN` |
| `library/run.sh` | uses the language's package as a project would, with its usual test tool: what must pass passes, and a broken rule, a missing engine and an empty folder fail. It ends with 77 if a tool is missing. `library.sh` has the parts that several languages share |
| `needs` | the programs without which the language is skipped |
| `attack/run.py` | only for C, C++ and Java: about 680 small programs for C and C++, and 410 for Java, that once got, or could get, a `PROVEN` that gcc and clang, or the JVM, disprove. None of them may get it again |
| `fuzz/` | a program that writes random programs with contracts. `holdsup compare` then runs both the real code and holdsup's model on the same inputs |

In `must_break` and `must_refuse`, a rule whose name starts with `ok:` must be `PROVEN` instead. With `empty:`, it must be `VACUOUS`. That pins down that holdsup tells the
good rule from the bad one.

`cargo test --release -p cli` runs the first three for every language whose tools are installed. A language that can only be tested has
`must_pass/` instead of `must_prove/`, where every rule is `TESTED`.
On a slow machine, time can run out. The test then checks that file once more, alone and with 60 seconds instead of 10 for each question, says so, and wants
everything in it to be right. It never does that for a wrong `PROVEN`, `BROKEN` or `TESTED`, or for `BOUNDED` where a rule must break.

`tests/containers.sh LANGUAGE...` runs the suites and `library/run.sh` in containers, for languages whose tools are not installed here. It needs Linux, Docker, and
`rustup target add x86_64-unknown-linux-musl`. Without a name, it takes the eleven languages that it knows, one after the other.

**Never change a test here to make it pass.** If holdsup is wrong, fix holdsup, and write the mistake down in `docs/SOUNDNESS.md`.

## Testing the tests

`scripts/mutants.py` plants small bugs in a copy of the core and lists those that no test notices. In December 2026, two rounds planted 42 bugs that
compiled, and 22 went unnoticed. 17 of them were harmless: they changed nothing, or only made holdsup give up more often. The other 5 showed that
something was missing, and each has a test now. They were about `Math.max(-0, 0)`, `-0` at the end of a range, a choice between infinities, operators with
one constant, and how often the real function runs before a `PROVEN`.
