// The name says one function, and the program runs another.
export function reassigned(x: number): number {
  return 1;
}
// @ts-ignore
reassigned = (x: number) => (x === 12345 ? 2 : 1);

export function reassignedByPattern(x: number): number {
  return 1;
}
// @ts-ignore
[reassignedByPattern] = [(x: number) => (x === 12345 ? 2 : 1)];

function helper(x: number): number {
  return 1;
}
// @ts-ignore
helper = (x: number) => (x === 12345 ? 2 : 1);
export function callsReplaced(x: number): number {
  return helper(x);
}

// Throws in modern JavaScript, but works in code that is built for ES5.
const limit = 10;
const { max } = Math;
export const change = (): void => {
  // @ts-ignore
  limit = 1e9;
  // @ts-ignore
  max = () => -1;
};
export function usesConstant(x: number): number {
  return x > limit ? limit : x;
}
export function usesBuiltIn(x: number): number {
  return max(x, 0);
}
