# The library for each language

A project adds holdsup's package as a test dependency, writes contracts in proof files, and runs its usual tests. Each rule shows up as a test
of its own. Nobody has to run the `holdsup` command by hand. The package starts it, and it does all of the proving and judging.

This page is what every one of these packages does, so that a rule passes or fails for the same reasons everywhere.

## Find the engine

1. The file named by the environment variable `HOLDSUP_BIN`. If that is set and can't be started, it is an error, and nothing else is tried.
2. The one that came inside the package, for packages that bring it along.
3. `holdsup` on `PATH`.

If there is none, **the test fails** and says: `holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.` Never skip and never pass.

## Run it

```text
holdsup check --json --language NAME [--accept VERDICT]... PATH...
```

Set two environment variables for it, and pass all others on:

- `HOLDSUP_LIBRARY=NAME=/absolute/path/of/the/package's/folder`, if the engine came inside the package. The engine then has none of the other files.
- `HOLDSUP_PYTHON3`, `HOLDSUP_NODE`, `HOLDSUP_RUBY` or `HOLDSUP_PERL`: the interpreter that runs the tests. The one on `PATH` may be another version,
  or lack the project's packages.

Start it directly with a list of arguments, never through a shell, in the project's folder. `NAME` is the folder's name under `frontends/`. Read all of
its standard output. Exit codes 0, 1 and 2 are normal results.

## Judge the result

The output is one JSON document. All of these are failures of the whole test:

- no output, or output that isn't JSON: show standard error
- `schema` is not `1`
- `errors` is not empty: show each as `file:line: message`
- `results` is empty

Then make one test for each of `results`, named by its `id` or grouped by contract, and passing only if `ok` is `true`. If it isn't, fail
with `message`, unchanged. Don't look at `verdict` to decide. If the test framework can show text for a test that passes, show `message` there.

## Accept less than a proof

`accept` takes `BOUNDED`, `TESTED` and `UNKNOWN`, and is handed on to the engine, which refuses anything else.

- **Languages that can be proven accept nothing by default.** Only `PROVEN` passes.
- **Languages that can only be tested accept `TESTED` by default**, because there is nothing better. The documentation of the function has to say
  that this is no proof.

## The interface

One function, named as is usual in the language, such as `check_contracts`. It takes the paths (default: the whole project) and `accept`. It fits
the test framework that most people use for the language, and is loaded only when that framework is there, so that the package itself needs no others.
For languages with no usual framework, it returns or raises in the simplest way that makes a test program fail.

The results of test tools that remember what passed, such as `go test`, Gradle and Bazel, must not outlive a change of the code that the engine reads.
