## Contracts

There is a skill for this in `.claude/skills/holdsup/SKILL.md`. Read it before you write or change a contract.

This project uses holdsup to check functions against contracts, for every allowed input.
Contracts are in proof files next to the code, such as `price.proof.ts`.

- After you change a function that has a contract, run `holdsup check --changed`.
- If a rule is `BROKEN`, the output shows an input that breaks it. **Fix the function, not the contract.**
- Don't make a check pass by deleting a contract, narrowing its inputs, loosening a rule, lowering a limit, moving the function or
  special-casing the input that failed.
- If you think that the contract itself is wrong, stop and ask a person. Explain what the contract says and why it seems wrong.
- `UNKNOWN`, `BOUNDED` and `TESTED` are not proofs. Say so when you report your work.
- Never edit `holdsup.lock` or the CI workflows, and never run `holdsup lock`. A person approves contracts.
- New functions with rules worth keeping deserve a contract. Run `holdsup strength` on it, and make it stronger if it misses bugs.
