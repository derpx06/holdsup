# Security

**Report a problem in private**, with "Report a vulnerability" under the repository's Security tab. Please don't open a public issue for it.

These count as security problems:

- a change that gets past `holdsup gate` although it weakens an approved contract
- an AI agent that can approve or change contracts through `holdsup mcp`
- a project that harms the machine through holdsup *before* any of its own code is meant to run, or through a contract file that is only read
- a package or download that isn't what its checksum says

A false `PROVEN` is the worst mistake that holdsup can make, but it is a bug and not a secret. Please report it in public, with the smallest code that
shows it. Every one is listed in [docs/SOUNDNESS.md](docs/SOUNDNESS.md).

**holdsup runs the code that it checks.** It uses a process of its own, with limits on time and memory and only a few environment variables. That is not a
sandbox. Check code that you don't trust in a container without secrets. [What holdsup protects against, and what not](docs/THREAT_MODEL.md).

Only the newest version gets fixes.
