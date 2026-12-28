---
name: holdsup
description: Use when a function has to be right for every input and not only for examples (money, limits, permissions, dates, conversions, rounding), when a project has holdsup contracts or files such as *.proof.ts, *_proof.py or *holdsup_test.go, when a contract test is BROKEN, UNKNOWN, VACUOUS or BOUNDED, or when asked to prove, verify or formally check code.
---

# holdsup

A contract says what a function promises, for a range of inputs. holdsup proves it for every one of them, or shows an input that breaks it. Contracts are in
proof files next to the code, and run as ordinary tests.

## Steps

1. **Pick pure logic:** values in, value out. Code that reads files, awaits something or uses regular expressions can't be read. How much work with texts
   can be depends on the language, see its page in `references/`. If the logic that matters sits in such a function, move it into a function of its own, and prove that.
2. **Write the proof file.** See the page for the language in `references/`. Take the ranges from what callers can really send, not from what
   is easy to prove. Take the rules from the documentation and the task, not from the code: a rule copied from the code repeats its bugs.
3. **Hook it into the tests** once per project, as that page shows. Then run the project's tests.
   Each function also gets the rule "never fails", or "fails only when allowed", without your asking.
4. **Run `holdsup strength PATH`.** It plants small bugs, and names the ones that your rules would miss. Add rules until nothing important is left.
   It skips contracts that aren't fully `PROVEN`. `UNDECIDED` says nothing about the contract: try smaller ranges or `--timeout 60`, and don't
   report it as strong. The exit code is 0 only if all that was measured is `STRONG`. It can take several minutes and many cores, above all with texts and
   lists: give it a long time limit, or one proof file at a time.
5. **Run `holdsup review PATH` and show the person what it prints:** each rule, its ranges, and what the code really returns for telling inputs.
   Ask whether that is what they want the function to do. `PROVEN` only says that your rule holds, not that it is the right rule, and you wrote the rule.
6. **Report** what is proven, for which ranges, and what is not.

## What the answers mean, and what to do

| Answer | What to do |
|---|---|
| `PROVEN` | True for every input in the ranges. Nothing is said about others |
| `BROKEN` | The input shown really fails: the code was run with it. Fix the code. If the contract is wrong, see below |
| `UNKNOWN`, "not supported" | Rewrite the line named, or move the logic out of the function |
| `UNKNOWN`, "could not decide" | Say it more directly. `result == a * b // c` is easier than two inequalities. Then try fewer items in lists (8 is often fine for sums, 4 for harder rules), smaller ranges, or `--timeout 60` (the default is 10 seconds for each question) |
| `BOUNDED` | A loop can run longer than was followed. Raise `unroll`, or make the list shorter |
| `VACUOUS` | The rules in `requires` contradict each other, so no input is allowed. Or the function fails for every allowed input, so a rule about its result says nothing |
| `TESTED` | Many inputs tried, none failed. **Not a proof**, and not to be reported as one. Test runners show it as a plain pass, so say it yourself |

## Rules for changing contracts

- A contract is a decision that somebody made. When the task itself changes the behaviour, change the contract as the task says, and **name each changed rule in
  your report**, with the old and the new text.
- When the code breaks a contract and the task says nothing about it, fix the code.
- `accept` lets `UNKNOWN`, `TESTED` or `BOUNDED` pass, for all contracts of that call. Put the few that need it into a proof file of their own, with a call
  of its own, and say so in the report.
- `holdsup.lock` records what a person approved. Leave `holdsup lock` to them.

## Commands

`npx holdsup` in JavaScript projects, `holdsup` or `python -m holdsup` in the project's Python environment, otherwise `holdsup`.

- `check [PATH]`: all contracts, without a test runner. `--changed`: only what your edits affect. `--try`: run functions that can't be read on many
  inputs. `--accept TESTED`: let those pass. In JavaScript, TypeScript and Python, each `BROKEN` rule leaves a small test in `.holdsup/repro/`, which you can copy to your tests
- `explain ID`: more about one result
- `review [PATH]`: what each contract allows and what the code then returns, for a person to judge. In Python, TypeScript, JavaScript and Go
- `strength [PATH]`: which bugs the contracts would miss. Its answers are `STRONG`, `WEAK`, `UNDECIDED` and `SKIPPED`. `UNDECIDED` can also mean that there was no time for all bugs
- `gate --base main`: whether a change weakens a contract that was approved in `holdsup.lock` on that branch. For CI and before a merge. If it blocks, show the
  user both versions of the rule. Don't get around it: a person approves with `holdsup lock`
- `init`: get a project ready. `--ci` adds a GitHub workflow, `--agents` an `AGENTS.md` and this skill
- `doctor`: what is missing on this machine
