# holdsup in CI

`holdsup gate --base REF` checks the whole project and compares its contracts with the ones that were approved in `REF`.
It never uses the cache, and never reads the approved contracts from the proposed change.

| It finds | Exit code |
|---|---|
| Nothing that weakens an approved contract. New contracts are listed, and so is what a person should read, with `REVIEW` | 0 |
| A broken, contradictory or failing contract; a contract that is gone, changed, or points to another function; a result worse than the approved one | 1 |
| It could not do its work. Also if `REF` can mean two different commits, or has its `holdsup.lock` in another folder than this one | 3 |

It says which commit it compared with. If a branch and a tag are both called `main`, write `refs/heads/main`.

A repository can have several locks. Run the gate in each folder that has one. A change that moves or deletes a lock needs a person's approval, and so does a first lock
above or below one that is there. `--allow-contract-changes` then lets it pass.

## What it can't see

| Languages | What the lock has | What only gets a `REVIEW` line |
|---|---|---|
| TypeScript, JavaScript, Python | The logic of each rule. For a rule that is `UNKNOWN` because it can't be read: its text, the text of all code that it uses, and a fingerprint of the proof file | Nothing. A file or a setting that such a rule reads while it runs is not noticed |
| Go | The same, but for a rule that can't be read only its own text and the fingerprint | Any change of the project, if there is such a rule |
| C, C++, Java, Rust, and all languages that can only be tested: Ruby, PHP, Lua, Perl, C#, Kotlin, Dart, Elixir, Swift, Julia, R, Scala, OCaml, Haskell and Zig | A fingerprint of the proof file | A change of the project, if the proof file uses a name that isn't its own, such as `Fee::MAX` in `$r <= $Fee::MAX` |

In the last row, the proof file can stay as it is while its limit gets weaker in `Fee.pm`. Then `gate` names the rule, the name and the files that
changed. It doesn't block, because most changes of code have nothing to do with the limit. **So write limits into the proof file as numbers.** Then an
edit of them needs approval, and other changes don't get a line.

`gate` finds these names by the look of the words, without knowing the language. If it can't take a file apart, for example because of a regular
expression or a heredoc, it says so and shows the line each time. It doesn't notice a function of yours that has the name of a common one, such as `abs`
or `max`, a method that is called like one, a limit with the name of the function that the contract is about, or code that changes what an operator does. Changes of tests and of `.md`, `.rst` and `.adoc` files don't count,
unless the proof file names the test.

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
