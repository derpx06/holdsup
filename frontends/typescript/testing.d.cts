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
  /** More options for `holdsup check`, such as `["--timeout", "30"]`. */
  options?: string[];
}

/** Checks the contracts in these files and folders, or in the whole project. Throws if the check itself could not be done. */
export function check(paths?: string | string[], settings?: Settings): Result[];
