# Adding a language

There are three ways, from strongest to weakest. All of them end in the same verdicts, reports and exit codes.

| Level | What you write | Best verdict |
|---|---|---|
| A | A **frontend** that translates functions to [VIR](VIR.md), and a **runner** | `PROVEN` |
| B | An adapter for a trusted verifier that already reads the language, such as Kani | `PROVEN` |
| C | Only a **runner** that also describes its contracts | `TESTED` |

## Rules for every level

- **Never a false `PROVEN`.** If you are not sure that a translation is exact, refuse it. A refusal is a correct answer.
- Refuse what you don't know. Handle the constructs you support one by one, and let everything else fall through to a refusal that
  names the construct, the file and the line.
- Contracts live in separate proof files. The function under test is never changed.
- Say things in plain words. A person reads the message, often while they are looking for a bug.

## Level A

The frontend is a program. holdsup runs `frontend ROOT PROOF_FILE...` and reads one JSON object from its standard output:

```json
{"module": Module,
 "errors": [{"file": "...", "line": 1, "message": "..."}],
 "sources": ["/absolute/path", "..."],
 "setup": {"op": "load", "manifest": "whatever your runner needs"}}
```

- `errors` are contracts that are written wrongly. They make the run exit with 3. Code that you can't translate is not an error, but
  a `refusal` in the module.
- `sources` are all files that the result depends on.
- File names in the module are relative to `ROOT`, with `/`.

Then add it to `LANGUAGES` in `crates/cli/src/langs.rs`. `frontends/typescript` is the model to follow. If the language has to be compiled first,
`crates/cli/src/launch.rs` does that, for every operating system in the same way. Don't use a shell script for it.

Things that are easy to get wrong:

- Integer division and remainder of negative numbers. Overflow. Shifts by more than the width.
- `-0`, NaN and infinities, in arithmetic, comparisons, `min`, `max` and rounding.
- The order of evaluation, and operators that skip their right side.
- Two names for one mutable value. VIR has values, not references. Refuse the program if it could tell the difference.
- Default arguments, names that hide other names, and variables that closures share.
- Functions of the standard library whose last digits depend on the platform, such as `pow` and `sin`. Refuse them.
- Values that the type says can't happen but that do. Put a `gap` there.

A frontend needs four test suites under `tests/`: programs it must prove, programs it must find broken, programs it must refuse, and
a **differential** test that makes random programs in the language, and compares what they really do with what the VIR
interpreter says. The last one finds the most mistakes. See `tests/README.md`.
