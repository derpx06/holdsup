/** What holdsup found out about one rule of one contract. */
export interface Result {
  id: string;
  rule: string;
  verdict: "PROVEN" | "BROKEN" | "VACUOUS" | "BOUNDED" | "TESTED" | "UNKNOWN" | "ERROR";
  /** Whether it is proven, or was accepted. */
  ok: boolean;
  /** The verdict and why, with the input that breaks the rule if there is one. */
  message: string;
}

export interface Settings {
  /** Verdicts that also pass, although they are not proofs. `BROKEN`, `VACUOUS` and `ERROR` can't be accepted. */
  accept?: ("BOUNDED" | "TESTED" | "UNKNOWN")[];
  /** Links to folders outside of the project whose proof files other tests check. Without this, a link to proof files that aren't checked here is an error. */
  skip?: string | string[];
  /** More options for `holdsup check`: `--timeout SECONDS`, `--inputs N`, `--two-solvers`, `--no-cache`, `--debug` and `--try`. */
  options?: string[];
}

/** Checks the contracts in these files and folders, or in the whole project. Throws if a rule is neither proven nor accepted, or if the check itself could not be done. */
export function check(paths?: string | string[], settings?: Settings): Result[];

/** The same, but a rule that is broken or not decided is only a result: whoever calls this has to look at `ok` or `verdict` of each. */
export function results(paths?: string | string[], settings?: Settings): Result[];
