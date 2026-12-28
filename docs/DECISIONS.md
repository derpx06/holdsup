# Decisions

Newest at the end of each part. Dates are when a decision was made.

## Existing tools (December 2026)

| Tool | Licence | What it does | What we did with it |
|---|---|---|---|
| [Rattle](https://github.com/anthropics/rattle) | Apache-2.0 | A Rust-like language with machine-checked proofs down to x86-64 | Took ideas for features and for the threat model. No code. It doesn't check code in other languages |
| [tsverify](https://github.com/emyann/tsverify) 0.10.3 | MIT | Contracts in separate files for ordinary TypeScript, with Z3 | Tried it, see below |
| [RattleScript](https://github.com/bhouston/rattlescript) 0.1.0 | MIT | Contracts in comments for JavaScript and TypeScript, with Z3 | Could not try it, see below |
| rattle-contracts, Zoni | | Contracts for Rust through Kani; planted bugs that test a contract | Read about them only |
| [Kani](https://github.com/model-checking/kani), [CBMC and JBMC](https://github.com/diffblue/cbmc) | Apache-2.0 or MIT; BSD-4-Clause | Verify Rust, C, C++ and Java | We start them as separate programs |
| [Z3](https://github.com/Z3Prover/z3) 5.5.0 | MIT | The solver | We start it as a separate program |

**The trial of the TypeScript tools was incomplete.** tsverify correctly refused the one function that it gave us a result for, an async
one. It did not recognise the contracts in our file with the other six, and we did not find out why. RattleScript's package on npm was a
placeholder without a program. So our choice to write a TypeScript frontend of our own rests on their documentation and not on
a comparison:

- tsverify treats a `number` as an exact real number and has to show that nothing rounds, so it can't prove code such as `price * 0.175`.
- RattleScript's contracts sit in comments in the production code, and its `check` never runs the function.
- Neither has a gate that compares a changed contract with the approved one.

Both are young and moving fast. If you only need TypeScript, look at them too.

## Design

- **The name is `holdsup`.** It was free on npm, PyPI, crates.io and as a GitHub account when we looked. Nobody checked trademarks, and nothing is
  reserved until something is published.
- **Licence: Apache-2.0.**
- **Every solver question goes to Z3 in two forms at once**, and the first answer counts. One treats numbers as exact with bounds on
  the rounding error, which is fast. The other copies the hardware bit by bit, which is exact and slow. A failing input from either
  counts only after the interpreter and then the real function confirm it.
- **Small ranges are tried in full** instead of asking the solver, up to 100,000 inputs.
- **The real function has to run before anything is `PROVEN`**, on up to 40 allowed inputs, and has to agree with the model.
- **A `gap` instead of a refusal.** A line that a frontend can't translate only matters if an allowed input reaches it.
- **TypeScript 6.0.3, pinned.** Version 7 replaced the programming interface that the frontend needs.
- **No configuration file.** What decides the strength of a contract is in the proof file, and what was approved is in `holdsup.lock`.
- **Python rules name what they use**, as pytest's fixtures do: `lambda result, price: result <= price`. The brief had
  `lambda result, i: result <= i.price`. With names, a typing error is found before anything runs.

**A mistake in one translation stops one function, not the run.** If a frontend translates a function into something that makes no sense, that function
and its callers get `UNKNOWN`, with a message that it is a bug in holdsup, and all other contracts still get their results. Only reading a project is that
forgiving (`parse_project`). Everything that holdsup builds itself, such as changed copies for `--strength`, is still parsed strictly (`parse_module`), because a
refused function has an empty body there.

## The gate

- The approved lock comes from the base commit, through git. The proposed change's own lock counts for nothing in that comparison. But after a merge it is the
  approved one, so each entry has to be as it was, or as the contracts make it now. Before, somebody could weaken only the lock in one change, and the rule
  in the next one.
- The lock holds the translated logic of each rule and not only its text. So formatting, comments and names don't matter, and a helper
  that changed behind an unchanged rule does.
- A rule can be about code, as in `f(n) <= f(n + 1)` or `is_ok(f(n))`. With the code as it is today, a weaker rule is just as true, so the
  solver can't tell the two apart. Such a rule may only change if a person approves it. What it calls outside of the proof file is part of the
  promise, too, unless it surely gives the same result as before for all numbers. Only the function under test may change freely, together
  with what it calls itself: that is what refactoring is. In `requires` and `may_fail`, such calls are compared as they are, because all that
  counts there is for which inputs the condition is true.
- The same goes for a value from the code, such as `RATES[kind] <= 20`. The logic has the number of today, and with that number `<= 100` is just as true. So the lock
  notes which rules take such a value, with a fingerprint of the rule's own code. If only the value changes, the solver compares the two.
- In C and C++, a rule can depend on every macro and header. holdsup once looked for the words of the proof file in the changed files, and each way around that needed another
  special case. Now clang reads the files of the base commit and the proposed ones, and holdsup compares both trees. The tree of the approved files isn't in the lock, because
  it has the system's headers in it: it would differ with each compiler, and everybody would have to approve again.
- "Stronger", "weaker" and "the same" come from the solver only. Everything else is "cannot tell", which blocks.
- A contract that is written differently but means the same passes without approval, if its inputs, names and limits are the same. Verdicts are
  approved by the name of a rule. So if one of them was approved as less than `PROVEN`, each rule has to mean the same as before. Otherwise a proven
  promise could move to a rule that may be `UNKNOWN`.
- What the base is has to be clear. If a tag has the name of the branch, git takes the tag, so the gate refuses such a name.
- A lock in another folder of the base is an error, and not "no lock yet".
- `UNKNOWN` because the real program did something else than holdsup's model is a mistake in holdsup. `--accept`, `lock` and `gate` never let it pass.
- A stronger contract still needs approval. Asking for one review too many is better than a clever way around it.
- For languages whose rules holdsup can't read, any edit of a proof file needs approval. Apart from C and C++, a limit in another file only gets a `REVIEW` line:
  blocking each edit of the code would make people approve without reading. [What the gate can't see](CI.md#what-it-cant-see) has the details.
- In those languages, a name in a proof file counts as known only for a reason that holds at that place. Everything else is named in the `REVIEW` line.
  Before, holdsup guessed which words are known, and each wrong guess hid a change. A line too many costs a look, and one too few is a hole.
- A new assumption of a proof is not in the lock, because the lock must not change when a helper does. Instead there is a `REVIEW` line if the assumption
  is about a file that changed.
- In TypeScript and Python, the lock keeps the text of a rule that can't be read, together with everything that it calls, and any edit of
  its proof file needs approval too.
- The gate and the lock never use the cache.

## Strength

- `STRONG` needs more changes that were caught than changes that stayed undecided, and none that was missed. Before, "0 of 0 caught, 8 undecided" was
  `STRONG`. Now it is `UNDECIDED`, and the exit code is 2. It is also 2 if every contract was skipped, because then nothing was measured.
- All changes are tried, for up to 20 times the time limit of one, which is a minute per contract by default. Before, only about 60 were tried, spread over the
  code, and nothing said so: a contract that left out one of 70 cases was `STRONG`. Trying all is better than only saying how many were tried, because
  it finds the hole: 490 changes of a function with 70 cases took 46 seconds. If the time runs out, the result says how many are left, and it is never `STRONG`.
- A contract that can't be read is an error, with exit code 3, as for `check`.

## The cache

It remembers only that the solver found no answer to one exact question. The code is translated and run again each time. A cache of
verdicts would be faster, but it would have to know everything that a verdict depends on, and Rattle's own notes say that stale
caches made its checker accept false statements. It is in the user's cache folder, because a pull request could bring entries along in the project.

## Which files are checked

- A hidden proof file that git has, and a contract in a loop or block of a file that isn't a proof file and that none mentions, get a notice and no error.
  Both can be meant: somebody hides a file on purpose, and proof files share helpers.
- A folder that tools write, such as `build` or `target`, is only left out next to the settings of a tool that writes it, and only if git has no
  files of it. Anywhere else it is your code. `node_modules`, `vendor` and `deps` hold other people's code and are left out even then.
  If there is a proof file in a folder that a tool wrote, in a hidden one that git has, or behind a link out of the project, the check names it.
- `--changed` follows edits of source files that it knows. Any other change, such as settings, or a file that came or went, checks everything.

## C and C++

Your code is preprocessed once. Only after that do holdsup's own names get a meaning, one for the prover and one for the real run, and they start with random text.
So code has nothing by which it could tell the two apart. Before that, holdsup searched the code for suspicious words, and that could be avoided.
A compiler would not preprocess twice, so holdsup refuses code for which the second time makes a difference.

What CBMC may read is a list of what is allowed, not of what is forbidden. We had a list of what CBMC gets wrong, and somebody found about 40 more
such things in a day. Now something that nobody thought of is refused. The price is that some correct code is refused, too.

The list is about clang's tree of the code, because it has the types and conversions that the text doesn't show. gcc has no such output, so
clang is needed for C, too. clang drops some attributes and the way numbers are written, so holdsup also looks at the text.

holdsup reads each of your C files alone, as a compiler would, and with other standards and options, and compares the result with what CBMC gets. We
considered taking the compiler's own standard instead of gnu11 and gnu++17. It would only move the problem to people who use another one. Now it
doesn't matter which one we take, because a file for which it makes a difference is refused until the proof file names one. We don't read
`compile_commands.json`: a file can be in it more than once, or not at all.

CBMC doesn't check that a pointer is good when code only works out an address, as in `&p->next`. So holdsup puts such checks into the text that CBMC
reads. The program that runs for real stays as it is.

The compilers start with few environment variables. Others, such as `C_INCLUDE_PATH`, could change the code or the compiler without a trace in the report.

## Two solvers

`--two-solvers` also asks cvc5, and believes only what both say. It protects against a mistake in one solver, not against one in holdsup's translation. It is
not on by default because it takes longer, and because Z3's answers have never been wrong in our tests.

## Every branch runs for real

- A proof is about holdsup's model of the code. The most dangerous mistake is a line that is translated wrongly and that no tried input reaches.
  So before anything is `PROVEN`, the real function has to agree with the model at least once on each side of every branch.
- Comparisons, `min`, `max`, `abs` and places that can fail count as branches, too. Attackers hid a difference in `max(0, 1 - abs(...))`, where
  there is no `if` to aim at.
- This finds a wrong translation that shows for most inputs that get to the line. It does not find one that shows only for a few of them, or a
  constant that was read wrongly, because the model then aims at the wrong input. The runners' comparisons and the fuzzers are for those.
- If the real function doesn't finish in time for an allowed input, nothing is claimed about it, whatever the solver says.

## Strength

- Planted bugs are only ever in the model, and never in your files.
- A changed function that no longer ends counts as undecided.
- A change that makes no difference for any allowed input is left out of the count.
- **Go programs import `github.com/derpx06/holdsup/frontends/go`.** A module named only `holdsup` can't be downloaded, and `go mod tidy` fails on a file that imports it.
  The program turns that import into one of `holdsup`, which stands for its own copy of the library, so a project's copy is never what contracts are read with.
- **The packages on PyPI and npm carry the other languages' files**, so that one installed command checks every language. TypeScript is the exception:
  it needs its own installed packages, so it comes with the npm library.
- **`holdsup init` writes a test file only if the project has the library**, so that it can't break a build. It never changes a file that is there.
- **The random Go test allows 74 of 1,100 functions to be declined for an open panic order, up from 45.** One seed had 58: Go really leaves the order open there,
  and every caller of such a function is declined with it. Over 34 other seeds the most was 20. The check for differing results is unchanged.
- **One process for each proof file** in Ruby, PHP, Lua, Perl, R, Julia and Elixir, where a later definition replaces an earlier one without a word.
  Two folders with modules of the same name were refused in Perl before; each is now judged by its own code, and the Perl library test says so.
- **`holdsup review` shows and decides nothing.** A proof says that a rule holds, not that it is the right rule. It runs the real function, so like
  `check`, it only runs code that holdsup can read, unless `--try` says that it is safe.
