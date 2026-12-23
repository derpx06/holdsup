// Callbacks that change something, and arrays that get a second name through one.
export function changesOuter(x: number): number {
  let n = 1;
  [x].map((y) => {
    n = y;
    return y;
  });
  return n;
}
export function givesOwn(x: number): number {
  const own = [1];
  const rows = [x].map(() => own);
  own.push(2);
  return rows.length;
}
export function returnsOwn(x: number): number {
  const own = [1];
  const get = (): number[] => {
    return own;
  };
  const other = get();
  own.push(x);
  return other.length;
}
export function keepsTheArray(x: number): number {
  const own = [1];
  const rows = own.map((_x, _i, all) => all);
  own.push(x);
  return rows.length;
}
export function growsWhileMapping(x: number): number {
  const own = [x];
  return own.map((y) => {
    own.push(1);
    return y;
  }).length;
}
export function gathers(xs: number[]): number {
  return xs.reduce((out: number[], x) => {
    out.push(x);
    return out;
  }, []).length;
}
export function callsTooEarly(x: number): number {
  const get = (): number => n;
  if (x === 12345) return get();
  const n = 1;
  return n;
}
export function sharedCase(x: number): number {
  switch (x) {
    case 1:
      const n = 1;
      return n;
    default: {
      const get = (): number => n;
      return get();
    }
  }
}
export function inBlock(x: number): number {
  {
    function one(): number {
      return 1;
    }
    return x + one();
  }
}
export function callsItself(x: number): number {
  const down = (n: number): number => (n > 0 ? down(n - 1) : 1);
  return down(x);
}
export function withThis(xs: number[]): number[] {
  return xs.map(function (this: { n: number }, x) {
    return x + this.n;
  }, { n: 1 });
}
export function fromIndex(xs: number[]): boolean {
  return xs.includes(1, 1);
}
