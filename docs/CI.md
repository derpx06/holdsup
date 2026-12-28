# holdsup in CI

`holdsup gate --base REF` checks the whole project and compares its contracts with the ones that were approved in `REF`.
It never uses the cache, and never reads the approved contracts from the proposed change.

| It finds | Exit code |
|---|---|
| Nothing that weakens an approved contract. New contracts are listed, and so is what a person should read, with `REVIEW` | 0 |
| A broken, contradictory or failing contract; a contract that is gone, changed, or points to another function; a result worse than the approved one | 1 |
| It could not do its work. Also if `REF` can mean two different commits, or has its `holdsup.lock` in another folder than this one | 3 |

It says which commit it compared with. If a branch and a tag are both called `main`, write `refs/heads/main`.

With a lock from an older version, `gate` can't tell if a name in an unchanged rule stands for another function now, as after `from fee import fee as spec`. Approve the lock once with this version.
The lock names a function by its `def`: for `price = _price`, that is `shop.py#_price`. With a lock from an older version, a Python contract on such a second name that
holdsup can't read needs one new approval.

If a rule calls code, as in `f(n) <= f(n + 1)` or `result <= most()`, then the function under test can change without approval, as long as the rule
holds. The rule itself can't. Another function that it calls from outside of the proof file can only be written in another way if holdsup can show that it gives the
same numbers as before, and if it neither calls other code nor takes a value from the code, such as `VIP` in `return VIP <= 20`. What it calls can change by the same
rule. All of this goes for conditions and for rules about errors, too. A lock from before this was there (`"holdsup_lock": 1`) doesn't say whose the functions are. With one, a rule that calls
other functions needs one new approval when something in the rule or in one of them changes, and so does any rule that is written in another way.
`holdsup lock` writes the new kind.

The change can bring a new `holdsup.lock` along. Each entry in it has to be as it was approved, or as the contracts make it now. Otherwise somebody has edited it by hand,
or it is from before the last edit of a contract, and `gate` stops the change. It also stops a change that gives the lock an older or an unknown version, or that makes it a link.

A repository can have several locks. Run the gate in each folder that has one. A change that moves or deletes a lock needs a person's approval, and so does a first lock
above or below one that is there. `--allow-contract-changes` then lets it pass.

## What it can't see

| Languages | What the lock has | What only gets a `REVIEW` line |
|---|---|---|
| TypeScript, JavaScript, Python | The logic of each rule. For a rule that is `UNKNOWN` because it can't be read: its text, the text of all code that it uses, and a fingerprint of the proof file | A change of a file that other tools load in place of the checked code, or that replaces a built-in, if the proof takes for granted that this doesn't happen (TypeScript only). Of what an `UNKNOWN` rule reaches only while it runs: nothing, see below |
| Go | The same, but for a rule that can't be read only its own text and the fingerprint | Any change of the project, if there is such a rule |
| C, C++ | A fingerprint of the proof file, and of each header whose contracts it includes. `gate` also compares what each contract is made of with the approved files, see below | A header that git doesn't have, if a file changed that could have made it, and code that clang can't read |
| Java, Rust, and all languages that can only be tested: Ruby, PHP, Lua, Perl, C#, Kotlin, Dart, Elixir, Swift, Julia, R, Scala, OCaml, Haskell and Zig | A fingerprint of the proof file, and of each other file whose contracts it loads | A change of the project, if the proof file uses a name that isn't its own, such as `Fee::MAX` in `$r <= $Fee::MAX` |

**A value from the code** counts as whatever the code says, and not as the number that it is today. In TypeScript, JavaScript, Python and Go, `gate` notes it if a
rule or a range takes a constant, a table, an enum, a class or, in Go, a type such as the `Table` in `len(Table{})` from another file of the project, also through a function there. If only the value changes, it compares the two values. If the rule is
also written in another way, takes such a value for the first time, or doesn't take it any more, the change needs approval, even if both are true today. If the `inputs` have such a value, that goes for
any edit of them. Values from installed packages don't count. In Python, `gate` doesn't notice such a value if a helper only reaches it through an object, as in `self.LIMIT`.

Some harmless changes need an approval too, because `gate` can't tell: a renamed parameter or a removed type in such a helper, and a constant of TypeScript that moves to another file. In C and C++, so does a new local variable in a function that writes to a variable of a rule.

**C and C++.** The proof file can stay as it is while a macro, a header, a method or a type changes what its contract says. So `gate` lets clang read the
files of the base commit and the proposed ones, and compares each contract after the preprocessor, with all functions, types, constants and variables
that it uses. If a rule uses a variable that code can change, the functions that write to it count as well, and those that the checked function reaches them through. If something differs, the change needs approval, and `gate` shows the two versions. The code of the checked function doesn't count, but the type of its
result does: `r >= 0` is always true for an `unsigned`. So a rule such as `r <= most` says little if the checked function itself writes to `most`. In C++, the namespace and the types of the checked function count, too. Formatting, comments,
extra brackets, names of parameters and other parts of the same headers don't.
It doesn't notice a change that reached the base branch without `gate`, or a compiler option that only your own build sets. It also says nothing about a header that git doesn't have, if the contract includes the file that the build makes it from.

**The languages of the last row.** The proof file can stay as it is while its limit gets weaker in `Fee.pm`. Then `gate` names the rule, the name and the files that
changed. It doesn't block, because most changes of code have nothing to do with the limit. It doesn't notice a limit in a data file whose name the code only puts together while it runs. **So write limits into the proof file as numbers.** Then an
edit of them needs approval, and other changes don't get a line.

`gate` finds these names without a full parser for each language. A name counts as the file's own only for a reason that holds where it stands: it is
an input or a parameter of that rule, a variable or function that the same file sets, or a word of the language or of holdsup. Every other name is
shown, so some of these lines are about nothing. If it can't take a file apart, for example because of a regular expression or a heredoc, it says
so and shows the line each time. What `gate` does and doesn't notice there:

| What changes, while the proof file stays as it is | What `gate` does |
|---|---|
| The limit is in a file that looks like a test, such as `fee_spec.rb`, or in a `.md` file | It counts if other code names that file or something that it defines, or if some code loads files by a pattern. Otherwise it is left out |
| The project gives a common function or word a new meaning, such as `abs`, `<=`, or `if` in Elixir and R | Shown if a changed file defines it, or a file that a changed file names from now on. Not if only a setting changes which file is loaded, or if the definition was there before and what it uses changes |
| A file of Ruby or Perl makes methods or functions while it runs, for example with `alias`, `define_method`, `attr_reader`, `Struct`, `method_missing`, `*{"main::abs"} = ...`, `use overload` or `eval` | Shown if the changed file has such a word and mentions the name. If a name isn't written out there, or everything can get another meaning, each method and sign of the rule is shown. Not if a package from outside of the project does it, if the name or the word is put together in another file or as text, as in `send("define_" + "method", ...)`, or if the file has another ending than usual for Ruby or Perl |
| The checked function gets another result, such as `UInt` instead of `Int` | Shown in Java, Rust, C#, Kotlin, Swift, Scala, OCaml, Haskell, Zig and Dart, if its declaration says so. Not if the compiler finds the type by itself, as in `fun fee(n: Int) = n.toUInt()` |
| A method that a rule calls, such as `r.size()` | Shown if its class is in the project and its name isn't a common one. A common one is shown if a changed file defines it |

A rule in TypeScript or Python that is `UNKNOWN` can also reach a limit through the running program, for example with `sys.modules["limits"].MAX`,
`__import__("limits")` or `globalThis.limits`. The lock doesn't have the code behind those, and `gate` says nothing if it changes. The same is true of
a file or a setting that the rule reads, for example a limit in Ruby in `lim_spec.json`, if no code has the whole name of that file. In TypeScript and
JavaScript, neither does it see that a file sets a limit through a function of another file, or changes an object under a second name. In Python, it doesn't see that another file sets it from outside, as in `limits.MAX = 900`. So read a rule that is `UNKNOWN` before you approve it, and look for these.

## Set up GitHub

`holdsup init --ci` writes `.github/workflows/holdsup.yml`. Then, in the repository's settings:

1. **Protect the base branch.** Require a pull request, require the check named `holdsup`, and don't let administrators skip it.
2. **Create the environment `contract-changes`** with required reviewers, and turn on "prevent self-review". Then set the
   repository variable `HOLDSUP_APPROVAL` to `on`. When a pull request changes a contract, the workflow waits there for one of
   them. Without the variable, such a pull request just stays blocked. Never set it before the environment has reviewers: GitHub
   then lets the step run with nobody asked.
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
