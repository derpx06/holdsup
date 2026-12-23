// An array that is changed for one input, and has a second name by then.
export function inSpread(x: number): number { const own = [1]; const rows = [...[own]]; if (x === 12345) own.push(x); return rows[0]!.length; }
export function inObject(x: number): number { const own = [1]; const o = { ...{ a: own } }; if (x === 12345) own.push(x); return o.a.length; }
export function inMap(x: number): number { const own = [1]; const rows = [own].map((r) => r); if (x === 12345) own.push(x); return rows[0]!.length; }
export function inField(x: number): number { const own = [1]; const b = { a: own }.a; if (x === 12345) own.push(x); return b.length; }
export function inIndex(x: number): number { const own = [1]; const b = [own][0]!; if (x === 12345) own.push(x); return b.length; }
export function inConcat(x: number): number { const own = [1]; const rows = [[0]].concat([own]); if (x === 12345) own.push(x); return rows[1]!.length; }
export function inFill(x: number): number { const own = [1]; const rows = new Array<number[]>(1).fill(own); if (x === 12345) own.push(x); return rows[0]!.length; }
export function inPush(x: number): number { const own = [1]; const rows: number[][] = []; rows.push(own); if (x === 12345) own.push(x); return rows[0]!.length; }
export function inPushSpread(x: number): number { const own = [1]; const rows: number[][] = []; rows.push(...[own]); if (x === 12345) own.push(x); return rows[0]!.length; }
export function inAssign(x: number): number { const own = [1]; let b: number[] = []; b = own; if (x === 12345) own.push(x); return b.length; }
export function inDefault(x: number): number { const own = [1]; const f = (a = own): number[] => a; const b = f(); if (x === 12345) own.push(x); return b.length; }
export function inOr(x: number): number { const own = [1]; const b = own || []; if (x === 12345) own.push(x); return b.length; }
export function inNullish(x: number): number { const own = [1]; const b = own ?? []; if (x === 12345) own.push(x); return b.length; }
export function inFrom(x: number): number { const own = [1]; const b = Array.from({ length: 1 }, () => own); if (x === 12345) own.push(x); return b[0]!.length; }
export function inEach(x: number): number { const own = [1]; let b: readonly number[] = []; own.forEach((_v, _i, all) => { b = all; }); if (x === 12345) own.push(x); return b.length; }
export function inBang(x: number): number { const own = [1]; const b = own!; if (x === 12345) own.push(x); return b.length; }
export function inReduce(x: number): number { const own = [1]; const b = [1].reduce((a: number[]) => a, own); if (x === 12345) own.push(x); return b.length; }
export function inShort(x: number): number { const own = [1]; const b = { own }.own; if (x === 12345) own.push(x); return b.length; }
export function inEachReturn(x: number): number { const own = [1]; let n = 0; [x].forEach((y): number[] => { if (y === 5) return own; n = 1; return []; }); if (x === 12345) own.push(x); return own.length * n; }
export function item(x: number): number { const own = { n: 1 }; const b = { a: own }.a; if (x === 12345) own.n = x; return b.n; }
export function inLoop(x: number): number { const own = [1]; let t = 0; for (const r of [own, own]) { if (x === 12345) own.push(1); t += r.length; } return t === 2 ? 1 : 0; }
export function inFn(x: number): number { const own = [1]; const f = (r: readonly number[]) => () => r.length; const g = [own].map((r) => r.length); if (x === 12345) own.push(x); return g[0]!; }
// The same, where the change is written in another way. No sample finds this input: `hit` is 0 for every other one, without a branch.
const hit = (x: number): number => Math.max(0, 1 - Math.abs(x * 3 + 5 - 22962968));
export function inParens(x: number): number { const own = [1, 2]; const b = own; (own[0]) = 1 + hit(x); return b[0]!; }
export function inParensField(x: number): number { const o = { a: 1 }; const b = o; ((o.a)) += hit(x); return b.a; }
export function inParensStep(x: number): number { const o = { a: hit(x) }; const b = o; (o.a)++; return b.a === hit(x) ? 1 : 0; }
export function inParensBefore(x: number): number { const own = [hit(x)]; const b = own; --(own[0]); return b[0] === hit(x) ? 1 : 0; }
export function inParensLoop(x: number): number { const own = [0, 1]; let n = 0; for (const v of own) { (own[1]) = 1 + hit(x); n += v; } return n; }
export function inParensEach(x: number): number { const own = [0, 1]; let n = 0; own.forEach((v) => { (own[1]) = 1 + hit(x); n += v; }); return n; }
export function inPattern(x: number): number { const own = [1]; const b = own; [own[0]] = [1 + hit(x)]; return b[0]!; }
export function inPatternField(x: number): number { const o = { a: 1 }; const b = o; ({ a: o.a } = { a: 1 + hit(x) }); return b.a; }
export function inForOf(x: number): number { const own = [1]; const b = own; for (own[0] of [1 + hit(x)]); return b[0]!; }
export function inAs(x: number): number { const own = [1]; const b = own; (own as number[])[0] = 1 + hit(x); return b[0]!; }
export function inBangEnd(x: number): number { const own = [1]; const b = own; own[0]! += hit(x); return b[0]!; }
export function inBangStart(x: number): number { const own = [1]; const b = own; own![0] = 1 + hit(x); return b[0]!; }
export function inParensPush(x: number): number { const own = [hit(x)]; const b = own; (own).push(2); return b.length; }
