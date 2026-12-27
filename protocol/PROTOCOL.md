# The runner protocol, version 1

holdsup runs the real code in a separate program, the *runner*, written in the language of the code. It has two jobs:

1. **Replay.** Before holdsup reports `BROKEN`, it runs the failing input on the real function. It also runs ordinary inputs and
   compares the results with its own model of the function, before it reports `PROVEN`.
2. **Testing.** For languages that holdsup can't read, it runs many inputs. The best verdict is then `TESTED`, never `PROVEN`.

holdsup starts the runner as a child process. Every message is one JSON object on one line, in UTF-8.
The runner answers every request with exactly one line, in order. It ends when its input closes.

**Whatever the code under test prints must never look like an answer.** There are two ways:

- For a language in `crates/cli/src/launch.rs`, and for Rust, the environment variables `HOLDSUP_REQUESTS` and `HOLDSUP_REPLIES` name two files.
  The runner opens the first to read and the second to write, both before it reads the first request. They are pipes: `/dev/fd/N` on Unix, `\\.\pipe\...` on Windows. Standard
  output already goes to standard error.
- The others get requests on standard input and answer on standard output. The runner has to point standard output at standard error itself before
  any code of the project runs.

The runner gets a time limit for each request, a memory limit of 3 GB, and only the environment variables that it needs to start. It is
killed when it is late, with everything that it started, and started again. How the memory limit counts depends on the system: what each process may
write to on Linux, what each has reserved on Windows, and on macOS what each uses, looked at 20 times a second. **That is not a sandbox:** the code can
still do whatever your user account can.

## Requests

| Request | Reply |
|---|---|
| `{"op": "load", "manifest": ...}` | `{"ok": true}`. Sent first, only if the frontend printed a `setup` message. Its form is private to the language |
| `{"op": "describe"}` | `{"protocol": 1, "language": "ruby", "contracts": [Description]}`. Only for languages without a frontend |
| `{"op": "call", "contract": ID, "inputs": {NAME: VALUE}}` | see below |

Any reply may instead be `{"error": "message"}`: the runner itself can't do what was asked, for example because the project does not
load. The verdict is then `ERROR`. Never use it for a failure of the function under test.

A `Description` is `{"id": "test/price_proof.rb#apply_discount", "label": "apply_discount", "file": "...", "line": 4,
"inputs": [[NAME, Domain]], "requires": [{"name": ..., "text": ...}], "ensures": [{"name": ..., "text": ...}], "may_fail": "text" or null}`.
The `Domain` is written as in [VIR.md](../docs/VIR.md#contract).

## `call`

The runner builds the inputs. If it can't, the reply is an `error`, because that says nothing about the function. Then:

1. If any `requires` rule is not true for them, it replies `{"allowed": false}`.
2. It calls the function.
3. If the function returned, it replies `{"allowed": true, "returned": VALUE, "rules": {NAME: true or false}}` with every `ensures`
   rule. A rule that fails counts as false.
   It may add `"unsure": [NAME, ...]` for rules that failed, gave something other than true or false, or count on the result
   and an input being the same object, because they may only get copies. holdsup then doesn't call them broken.
   It may also add `"shown": VALUE`, the result as people should read it, for example `"42%"` where `returned` is a list of numbers. It is only used in messages.
4. If the function failed (threw, panicked, raised), it replies `{"allowed": true, "threw": "TypeError: x is null", "may_fail": true or false}`.
   `may_fail` says whether the contract allows a failure for this input.

Rules get fresh copies of the inputs, so a function that changes its arguments can't change what the rules see.

## Values

| Value | JSON |
|---|---|
| boolean | `true`, `false` |
| integer within ±2^53 | a number |
| any other integer | a string, in decimal |
| double | a number, or one of `"NaN"`, `"Infinity"`, `"-Infinity"`, `"-0"` |
| nothing, an absent value | `null` |
| list, tuple | a list |
| record | an object. A missing field is the same as `null` |
| one of a set of names | a string |
| a variant with a value | `{"variant": NAME, "value": VALUE}` |

Doubles must survive the trip exactly: write at least 17 significant digits, or the shortest text that reads back as the same double.
