// Parts of a `?.` chain that do something.
type O = { a: { b: number }; xs: number[]; g: { c?: { d: number } } };
export function chainEach(o: O | undefined): number { let n = 5; o?.xs.forEach(() => { n = 6; }); return n; }
export function skipped(o: number[] | undefined): number { let n = 0; const y = o?.[(n = 3)]; return n + (y ?? 0); }
