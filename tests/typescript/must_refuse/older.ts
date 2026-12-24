// A `var` that isn't a `let`.
export function twice(n: number): number {
  let sum = 0;
  for (var i = 0; i < n; i++) sum += i;
  for (var i = 0; i < n; i++) sum += i;
  return sum;
}
/** `k` is 5 in every round, and not only in the first one. */
export function kept(n: number): number {
  let sum = 0;
  for (let i = 0; i < n; i++) {
    var k: number;
    if (i === 0) k = 5;
    sum += k!;
  }
  return sum;
}
export function after(n: number): number {
  for (var i = 0; i < n; i++) {}
  return i;
}
export function afterBlock(x: number): number {
  if (x > 2) {
    var y = 1;
  }
  return y! ?? 9;
}
export function param(x: number): number {
  var x = x;
  return x;
}
/** `y` is there, without a value, when `f` runs. */
export function lifted(x: number): number {
  const first = f();
  var y = x;
  function f(): number {
    return y ?? 5;
  }
  return first + y;
}
export function item(xs: number[]): number {
  for (var x of xs) if (x > 3) break;
  return x! ?? 0;
}
export function inCase(n: number): number {
  switch (n) {
    case 1:
      var q = 5;
      return q;
    default:
      return 0;
  }
}
export function rounds(xs: number[]): number {
  let sum = 0;
  for (var i = 0; i < xs.length; i++) sum += xs.filter((x) => x > i).length;
  return sum;
}
// An array that is changed in a `return`, and that something else there can still see.
export function both(xs: number[]): string {
  const own = [...xs];
  return own.reverse().join("") + own.join("");
}
export function hidden(xs: number[]): string {
  const own = [...xs];
  const all = (): string => own.join("");
  return own.reverse().join("") + all();
}
export function given(xs: number[]): string {
  return xs.reverse().join("");
}
/** The second round turns it back. */
export function again(xs: number[]): number {
  const own = [...xs];
  const all = [1, 2].map(() => {
    return own.reverse()[0] ?? 0;
  });
  return all[0]! + all[1]!;
}
/** This text has "false" in it. */
export function plain(on: boolean): string {
  return ["a", on && "b"].join(" ");
}
