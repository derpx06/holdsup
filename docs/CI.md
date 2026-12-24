# holdsup in CI

`holdsup gate --base REF` checks the whole project and compares its contracts with the ones that were approved in `REF`.
It never uses the cache, and never reads the approved contracts from the proposed change.

| It finds | Exit code |
|---|---|
| Nothing that weakens an approved contract. New contracts are listed, and so is what a person should read, with `REVIEW` | 0 |
| A broken, contradictory or failing contract; a contract that is gone, changed, or points to another function; a result worse than the approved one | 1 |
| It could not do its work. Also if `REF` can mean two different commits, or has its `holdsup.lock` in another folder than this one | 3 |

It says which commit it compared with. If a branch and a tag are both called `main`, write `refs/heads/main`.

The lock names a function by its `def`: for `price = _price`, that is `shop.py#_price`. With a lock from an older version, a Python contract on such a second name that
holdsup can't read needs one new approval.

A repository can have several locks. Run the gate in each folder that has one. A change that moves or deletes a lock needs a person's approval, and so does a first lock
above or below one that is there. `--allow-contract-changes` then lets it pass.

## What it can't see

| Languages | What the lock has | What only gets a `REVIEW` line |
|---|---|---|
| TypeScript, JavaScript, Python | The logic of each rule. For a rule that is `UNKNOWN` because it can't be read: its text, the text of all code that it uses, and a fingerprint of the proof file | A change of a file that other tools load in place of the checked code, or that replaces a built-in, if the proof takes for granted that this doesn't happen (TypeScript only). Of what an `UNKNOWN` rule reaches only while it runs: nothing, see below |
| Go | The same, but for a rule that can't be read only its own text and the fingerprint | Any change of the project, if there is such a rule |
| C, C++, Java, Rust, and all languages that can only be tested: Ruby, PHP, Lua, Perl, C#, Kotlin, Dart, Elixir, Swift, Julia, R, Scala, OCaml, Haskell and Zig | A fingerprint of the proof file, and of each other file whose contracts it loads (in C, a header with contracts) | A change of the project, if the proof file uses a name that isn't its own, such as `Fee::MAX` in `$r <= $Fee::MAX` |

In the last row, the proof file can stay as it is while its limit gets weaker in `Fee.pm`. Then `gate` names the rule, the name and the files that
changed. It doesn't block, because most changes of code have nothing to do with the limit. **So write limits into the proof file as numbers.** Then an
edit of them needs approval, and other changes don't get a line.

`gate` finds these names without a full parser for each language. A name counts as the file's own only for a reason that holds where it stands: it is
an input or a parameter of that rule, a variable or function that the same file sets, or a word of the language or of holdsup. Every other name is
shown, so some of these lines are about nothing. If it can't take a file apart, for example because of a regular expression or a heredoc, it says
so and shows the line each time. A common function such as `abs` counts as known until a changed file defines something with that name. The same goes
for operators such as `<=`. If such a definition was there before, and only what it uses has changed, `gate` doesn't notice.
Changes of tests and of `.md`, `.rst` and `.adoc` files don't count, unless the proof file names the test.

A rule in TypeScript or Python that is `UNKNOWN` can also reach a limit through the running program, for example with `sys.modules["limits"].MAX`,
`__import__("limits")` or `globalThis.limits`. The lock doesn't have the code behind those, and `gate` says nothing if it changes. The same is true of
a file or a setting that the rule reads. In TypeScript and
JavaScript, neither does it see that a file sets a limit through a function of another file, or changes an object under a second name. So read a rule that is `UNKNOWN` before you approve it, and look for these.

## Set up GitHub

`holdsup init --ci` writes `.github/workflows/holdsup.yml`. Then, in the repository's settings:

1. **Protect the base branch.** Require a pull request, require the check named `holdsup`, and don't let administrators skip it.
2. **Create the environment `contract-changes`** with required reviewers, and turn on "prevent self-review". When a pull request
   changes a contract, the workflow waits there for one of them.
3. **Require review from code owners**, with a `CODEOWNERS` file such as this one:

   ```text
   *.proof.*        @your-team/reviewers
   *_proof.*        @your-team/reviewers
   *holdsup_test.go @your-team/reviewers
   *Proof.java      @your-team/reviewers
   *Proof.hs        @your-team/reviewers
   /holdsup.lock    @your-team/reviewers
   /.github/        @your-team/reviewers
   /CODEOWNERS      @your-team/reviewers
   ```

4. Set the repository variables `HOLDSUP_URL` and `HOLDSUP_SHA256` to a Linux release archive and its checksum.

**A pull request can change the workflow file that checks it.** Only the code owners' review of `/.github/` stops that. In an
organization you can also require the workflow through a ruleset, so that it always comes from a repository that the author can't change.
**Without these settings, anyone who can write to the repository can get around the gate**, and that includes an AI agent.

## Approve a contract

1. Read the proof file. `holdsup strength` shows which mistakes it would miss.
2. Run `holdsup lock`, which records the contracts and their results in `holdsup.lock`. It refuses if anything is broken.
3. Commit `holdsup.lock` with the proof file, in a pull request that a person reviews.

The run on your pull request executes its code. The workflow gives it no secrets and only read access to the repository. Keep it so.
