# What a verdict means, and what it rests on

## What `PROVEN` claims

For every input that the contract allows, the function finishes, does not fail unless the contract says it may, and its result meets
the rule. Running out of memory or stack is not covered, nor is anything that happens outside the function.

It says nothing about inputs outside the contract. **Read the contract:** `holdsup` can't know that it asks for the right thing.
`holdsup strength` helps to find out whether it asks for enough.

## What you have to trust

| Part | What a mistake in it could do | What we do about it |
|---|---|---|
| The frontend of your language, which translates your code | Prove something about a program that isn't yours | Random programs run both for real and in the model, and every difference is a bug. Before each `PROVEN`, the real function runs on up to 40 allowed inputs and has to agree |
| The engine | Miss a way to break the rule | Random programs with small ranges are checked by the engine and by trying every input. It simplifies each question before a solver sees it, and random questions are evaluated before and after that |
| The solver, Z3 | Say that no such input exists although one does | Every operator is tested against plain evaluation in both encodings. With `--two-solvers`, a second solver that shares no code with Z3 has to agree |
| Kani, CBMC, JBMC, where they do the proof | The same | Their own projects test them. For C, C++ and Java, we only accept code from a list of what is known to be read correctly. For Rust, we refuse what we know Kani gets wrong. Only a clean, complete run becomes `PROVEN` |
| Your compiler or interpreter, its standard library, and the hardware | Run your code differently from the language's rules | The sampled runs would notice a common difference |

A `BROKEN` needs none of this trust: holdsup ran your real function with that input, and it failed.

This is less than a proof assistant gives you. holdsup's own code is tested, not proven. [SOUNDNESS.md](SOUNDNESS.md) lists every
mistake found so far.

## Hostile code

- holdsup **runs the code it checks**, in a separate process with a time limit, few environment variables and a memory limit. That is
  not a sandbox. The code can still read your files and use the network. Check code you don't trust in a container or a throwaway
  virtual machine, without secrets.
- Code that runs during a check could change holdsup's own files, or the solver, and so hide what it breaks. Install holdsup where the
  checked code can't write. The GitHub workflow gives the files to root, which stops code that doesn't ask to be root. GitHub's
  machines let any step do that, so code written to attack the check can still get past it: read what a pull request runs.
- The frontends look for code that replaces built-in functions or hides contracts, and refuse it. They are not a defence against
  someone who works hard to deceive them.
- On Windows, some compilers are scripts, and Windows' shell can run a part of what they are given. holdsup refuses to give them such
  text, so a project may have to move to a folder without characters such as `&`.

## The gate

`holdsup gate` reads the approved contracts from the base branch, before any proposed code runs. It only protects you if the
repository does its part:

- the gate is a **required check**, and runs from a workflow that the proposed change can't alter;
- the base branch is protected, so that nobody can push to it directly;
- `CODEOWNERS` asks for a person's approval for proof files, `holdsup.lock` and the CI workflows.

**Without these, anyone who can write to the repository can get around the gate**, and that includes an AI agent.

A rule that holdsup can't read can take its limit from code outside of the proof file. The gate shows that and doesn't stop it.
[What the gate can't see](CI.md#what-it-cant-see) lists this for each language.
