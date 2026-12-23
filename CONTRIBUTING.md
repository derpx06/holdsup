# Contributing

One rule stands above all others: **never a false `PROVEN`.** If you are not sure that something is exact, let it be `UNKNOWN`.

- Found a false `PROVEN`? That is the most useful report there is. Please send the smallest code and contract that show it.
- Security problems, such as a way around the gate, go [through a private report](SECURITY.md).
- A fix for one starts with a test that fails, and ends with a line in [docs/SOUNDNESS.md](docs/SOUNDNESS.md).
- Never weaken or delete a test to get a pass.
- Error messages are for people who have never heard of formal verification.

```sh
cargo test --release                       # everything but the fuzzers. Languages whose tools are missing are skipped
HOLDSUP_LANG=python cargo test --release -p cli --test suites
node tests/typescript/projects.mjs         # odd project layouts
python3 tests/python/projects.py
```

[tests/README.md](tests/README.md) explains the suites and the fuzzers, [docs/ADDING_A_LANGUAGE.md](docs/ADDING_A_LANGUAGE.md) how to add a language,
and [docs/VIR.md](docs/VIR.md) the format in between. If you change what VIR means, change that page first.
