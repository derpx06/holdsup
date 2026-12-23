# holdsup in CI

`holdsup gate --base REF` checks the whole project and compares its contracts with the ones that were approved in `REF`.
It never uses the cache, and never reads the approved contracts from the proposed change.

| It finds | Exit code |
|---|---|
| Nothing that weakens an approved contract. New contracts are listed | 0 |
| A broken, contradictory or failing contract; a contract that is gone, changed, or points to another function; a result worse than the approved one | 1 |
| It could not do its work | 3 |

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
