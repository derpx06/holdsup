// An array that this function changes, reached through more than its name, by a loop or a callback that can see the change.
const hit = (x: number): number => Math.max(0, 1 - Math.abs(x * 3 + 5 - 22962968));
const same = (xs: number[]): number[] => xs;
export function eachCond(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; let n = 0; (c ? own : other).forEach((v, i) => { if (i === 0) own[1] = hit(x); else n = v; }); return n; }
export function loopCond(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; let n = 0; for (const v of (c ? own : other)) { own[1] = hit(x); n += v; } return n; }
export function keepCond(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; const rows = (c ? own : other).map((_v, _i, all) => all); own[0] = hit(x); return rows[0]![0]!; }
export function eachNullish(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; let n = 0; (own ?? other).forEach((v, i) => { if (i === 0) own[1] = hit(x); else n = v; }); return n; }
export function loopNullish(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; let n = 0; for (const v of (own ?? other)) { own[1] = hit(x); n += v; } return n; }
export function keepNullish(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; const rows = (own ?? other).map((_v, _i, all) => all); own[0] = hit(x); return rows[0]![0]!; }
export function eachOr(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; let n = 0; (own || other).forEach((v, i) => { if (i === 0) own[1] = hit(x); else n = v; }); return n; }
export function loopOr(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; let n = 0; for (const v of (own || other)) { own[1] = hit(x); n += v; } return n; }
export function keepOr(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; const rows = (own || other).map((_v, _i, all) => all); own[0] = hit(x); return rows[0]![0]!; }
export function eachAnd(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; let n = 0; (other && own).forEach((v, i) => { if (i === 0) own[1] = hit(x); else n = v; }); return n; }
export function loopAnd(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; let n = 0; for (const v of (other && own)) { own[1] = hit(x); n += v; } return n; }
export function keepAnd(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; const rows = (other && own).map((_v, _i, all) => all); own[0] = hit(x); return rows[0]![0]!; }
export function eachComma(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; let n = 0; (hit(x), own).forEach((v, i) => { if (i === 0) own[1] = hit(x); else n = v; }); return n; }
export function loopComma(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; let n = 0; for (const v of (hit(x), own)) { own[1] = hit(x); n += v; } return n; }
export function keepComma(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; const rows = (hit(x), own).map((_v, _i, all) => all); own[0] = hit(x); return rows[0]![0]!; }
export function eachAs(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; let n = 0; (own as number[]).forEach((v, i) => { if (i === 0) own[1] = hit(x); else n = v; }); return n; }
export function loopAs(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; let n = 0; for (const v of (own as number[])) { own[1] = hit(x); n += v; } return n; }
export function keepAs(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; const rows = (own as number[]).map((_v, _i, all) => all); own[0] = hit(x); return rows[0]![0]!; }
export function eachBang(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; let n = 0; own!.forEach((v, i) => { if (i === 0) own[1] = hit(x); else n = v; }); return n; }
export function loopBang(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; let n = 0; for (const v of own!) { own[1] = hit(x); n += v; } return n; }
export function keepBang(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; const rows = own!.map((_v, _i, all) => all); own[0] = hit(x); return rows[0]![0]!; }
export function eachSatisfies(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; let n = 0; (own satisfies number[]).forEach((v, i) => { if (i === 0) own[1] = hit(x); else n = v; }); return n; }
export function loopSatisfies(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; let n = 0; for (const v of (own satisfies number[])) { own[1] = hit(x); n += v; } return n; }
export function keepSatisfies(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; const rows = (own satisfies number[]).map((_v, _i, all) => all); own[0] = hit(x); return rows[0]![0]!; }
export function eachDeep(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; let n = 0; ((c ? (own) : other)).forEach((v, i) => { if (i === 0) own[1] = hit(x); else n = v; }); return n; }
export function loopDeep(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; let n = 0; for (const v of ((c ? (own) : other))) { own[1] = hit(x); n += v; } return n; }
export function keepDeep(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; const rows = ((c ? (own) : other)).map((_v, _i, all) => all); own[0] = hit(x); return rows[0]![0]!; }
export function eachTwice(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; let n = 0; (c ? other : c ? other : own).forEach((v, i) => { if (i === 0) own[1] = hit(x); else n = v; }); return n; }
export function loopTwice(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; let n = 0; for (const v of (c ? other : c ? other : own)) { own[1] = hit(x); n += v; } return n; }
export function keepTwice(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; const rows = (c ? other : c ? other : own).map((_v, _i, all) => all); own[0] = hit(x); return rows[0]![0]!; }
export function eachCall(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; let n = 0; same(own).forEach((v, i) => { if (i === 0) own[1] = hit(x); else n = v; }); return n; }
export function loopCall(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; let n = 0; for (const v of same(own)) { own[1] = hit(x); n += v; } return n; }
export function keepCall(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; const rows = same(own).map((_v, _i, all) => all); own[0] = hit(x); return rows[0]![0]!; }
export function eachClosure(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; const get = () => own; let n = 0; get().forEach((v, i) => { if (i === 0) own[1] = hit(x); else n = v; }); return n; }
export function loopClosure(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; const get = () => own; let n = 0; for (const v of get()) { own[1] = hit(x); n += v; } return n; }
export function keepClosure(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; const get = () => own; const rows = get().map((_v, _i, all) => all); own[0] = hit(x); return rows[0]![0]!; }
export function eachItem(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; let n = 0; [own, other][0]!.forEach((v, i) => { if (i === 0) own[1] = hit(x); else n = v; }); return n; }
export function loopItem(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; let n = 0; for (const v of [own, other][0]!) { own[1] = hit(x); n += v; } return n; }
export function keepItem(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; const rows = [own, other][0]!.map((_v, _i, all) => all); own[0] = hit(x); return rows[0]![0]!; }
export function eachField(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; let n = 0; ({ a: own }.a).forEach((v, i) => { if (i === 0) own[1] = hit(x); else n = v; }); return n; }
export function loopField(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; let n = 0; for (const v of { a: own }.a) { own[1] = hit(x); n += v; } return n; }
export function keepField(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; const rows = ({ a: own }.a).map((_v, _i, all) => all); own[0] = hit(x); return rows[0]![0]!; }
export function eachAssigned(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; let last: number[] = []; let n = 0; (last = own).forEach((v, i) => { if (i === 0) own[1] = hit(x); else n = v; }); return n; }
export function loopAssigned(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; let last: number[] = []; let n = 0; for (const v of (last = own)) { own[1] = hit(x); n += v; } return n; }
export function keepAssigned(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; let last: number[] = []; const rows = (last = own).map((_v, _i, all) => all); own[0] = hit(x); return rows[0]![0]!; }
export function more(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; const rows = own.map((_v, _i, all, _more?: number) => all); own[0] = hit(x); return rows[0]![0]!; }
export function reduced(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; const all = (c ? own : other).reduce<readonly number[]>((_a, _v, _i, all) => all, []); own[0] = hit(x); return all[0]!; }
export function reducedMore(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; const all = own.reduce<readonly number[]>((_a, _v, _i, all, _more?: number) => all, []); own[0] = hit(x); return all[0]!; }
export function named(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; const keep = (_v: number, _i: number, all: number[]): number[] => all; const rows = (c ? own : other).map(keep); own[0] = hit(x); return rows[0]![0]!; }
export function third(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; let n = 0; (c ? own : other).forEach((_v, _i, all) => { own[0] = hit(x); n += all[0]!; }); return n; }
export function grown(x: number, c: boolean): number { const own = [0, 0]; const other = [0, 0]; let n = 0; (c ? own : other).forEach(() => { if (own.length < 4) own.push(0); n += 1; }); return n; }
