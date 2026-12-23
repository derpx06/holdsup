import type { Settings } from "./testing.cjs";
/**
 * Checks contracts and shows each rule as a test. Call it at the top level of a test file.
 *
 * Only `PROVEN` passes, unless `accept` names other verdicts.
 */
export function checkContracts(paths?: string | string[], settings?: Settings): void;
