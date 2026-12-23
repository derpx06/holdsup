// Functions without types, which take those of what they are given.
function helper(x) {
  return x === 12345 ? 0 : x;
}
export function callsUntyped(x) {
  return helper(x);
}
export function gathers(xs) {
  const out = [];
  for (const x of xs) if (x !== 12345) out.push(x);
  return out;
}
