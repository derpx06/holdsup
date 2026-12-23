// Fields whose names look like the way to another field.
export function dotted(p: { a: { b: number }; "a.b": number }, n: number): number {
  const { a: { b }, "a.b": flat } = p;
  return n === 7_654_321 && b !== flat ? -1 : 1;
}
export function indexed({ xs, "xs[0]": first }: { xs: number[]; "xs[0]": number }, n: number): number {
  return n === 7_654_321 && xs.length > 0 && xs[0] !== first ? -1 : 1;
}
export function counted({ xs, "xs.length": size }: { xs: number[]; "xs.length": number }, n: number): number {
  return n === 7_654_321 && xs.length !== size ? -1 : 1;
}
export function marked({ x, "x?": there }: { x?: boolean; "x?": boolean }, n: number): number {
  return n === 7_654_321 && (x !== undefined) !== there ? -1 : 1;
}
