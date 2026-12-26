// Random programs, run both by Node and by holdsup.
//
//   node run.mjs [--seed N] [--programs N] [--inputs N] [--check N] [--keep]
//
// 1. `holdsup compare` runs every program on both the real code and holdsup's model. Any difference is a bug. So for small functions with
//    one trap each, which are mostly refused: a change through a second name, a pair where `concat` spreads it, a chain in a changed place.
// 2. `holdsup check` gets contracts that are false for an input found here by running the code. A PROVEN is a false proof.
// 3. texts.mjs does the first of these with functions about texts.
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { stripTypeScriptTypes } from "node:module";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { parseArgs } from "node:util";
import { runInThisContext } from "node:vm";
import { asJavaScript, falseContract, falseNeverFails, makeFile, proofHeader, randomContract, used } from "./generate.mjs";

const { values: o } = parseArgs({ options: { seed: { type: "string", default: "1" }, programs: { type: "string", default: "1500" }, inputs: { type: "string", default: "120" }, check: { type: "string", default: "80" }, keep: { type: "boolean", default: false } } });
const [programs, inputs, checks] = [o.programs, o.inputs, o.check].map(Number);
// Below, it is multiplied by up to three million. A larger one would no longer be exact, and many files would be the same.
const seed = Number(o.seed) % 2 ** 31;
const holdsup = process.env.HOLDSUP ?? fileURLToPath(new URL("../../../target/release/holdsup", import.meta.url));
const frontend = fileURLToPath(process.env.HOLDSUP_HOME ? pathToFileURL(join(process.env.HOLDSUP_HOME, "frontends/typescript/src/frontend.js")) : new URL("../../../frontends/typescript/src/frontend.js", import.meta.url));
const dir = mkdtempSync(join(tmpdir(), "holdsup-fuzz-"));
const PER_FILE = 25;
// With this setting, a field that is missing is not there, and without it, it can also be there with `undefined` in it.
const exact = seed % 2 === 1;
const project = (cwd) => exact && writeFileSync(join(cwd, "tsconfig.json"), JSON.stringify({ compilerOptions: { exactOptionalPropertyTypes: true, module: "esnext", moduleResolution: "bundler", target: "es2023" } }));
/** An input as the contract gives it. */
const input = (v) => (!exact || v === null || typeof v !== "object" ? v : Array.isArray(v) ? v.map(input) : Object.fromEntries(Object.entries(v).filter(([, x]) => x !== undefined).map(([k, x]) => [k, input(x)])));
const failures = [];

// One slip in the generator could lose a kind of code, and then "0 differences" says less than it seems to. So these are written down here.
/** How many different choices the generator has. A run of the usual length takes nearly all of them. */
const CHOICES = 731;
/** What the functions have to contain. */
const KINDS = {
  compare: [
    // Numbers.
    / \+ /, / - /, / \* /, / \/ /, / % /, / & /, / \| /, / \^ /, / << /, / >> /, / >>> /, /\(-[\w(]/, /\(\+[\w(]/, /\(~/, / \*\* /, /Math\.pow\(/, /Math\.pow\(-(0|Infinity), -?[1-3]/, / satisfies number/, / as number\)/, /\bNaN\b/, /\bInfinity\b/, /Number\.\w+_/, /Math\.PI/, /\bHALF\b/,
    /Math\.(floor|ceil|trunc|round|abs|sqrt|sign)\(/, /Math\.round/, /Math\.sqrt/, /Math\.(min|max)\(/, /Math\.(min|max)\(\)/, /[hH]\w*(Min|Max)\(\.\.\.|Math\.(min|max)\(\.\.\./, /\bmathMax\(/, /\bmathMin\(/, /\bmathAbs\(/, /\bmathFloor\(/, /\bmathSign\(/, /[(,] ?(Math\.|math)(abs|floor|sign|Abs|Floor|Sign)[,)]/,
    // Conditions.
    / \? /, / \|\| /, / && /, / \?\? /, /\(!\(|\(![a-z]/, /\(!!/, / === /, / !== /, / < /, / <= /, / > /, / >= /, /Number\.isNaN\(/, /Number\.isFinite\(/, /Number\.isInteger\(/, /Number\.isSafeInteger\(/, /[^.]isNaN\(/, /[^.]isFinite\(/, /Object\.is\(/, /Object\.is\(.*(\*\*|pow)/, /[(,] ?Boolean[,)]/,
    /typeof /, /typeof .*"number"/, /typeof .*"object"/, /typeof .*"string"/, /typeof .*"boolean"/, /typeof .*"bigint"/, /typeof .*"undefined"/, / (==|!=) (undefined|null)/, / === null/, / === undefined/,
    // Helpers with something of their own in each.
    /\bpicky\(/, /\bpickyList\(/, /\bpickyList\(.*\)\.length/, /\bpickyPair\(/, /\bpickyPair\(.*\)\.length/, /\bpickyPair\(.*\)\[[01]\]/, /\bnothing\(/, /\(nothing\(.*\?\?/, /\bcheck\(/, /\bonlyA\(/, /\bname\(/, /\bsame\(/, /\bkeep\(/, /\bkeep<boolean>\(/, /\bkeep<Name>\(/, /\blastOr<number>\(/, /\blastOr<number \| undefined>\(/, /\borElse<number>\(/, /\bisEven\b/, /\bmaybe\(/, /\borNull\(/, /\bmake\(/, /\bmake\(.*\)\.n\b/,
    /\bshifted\([^,()]*\)|\bshifted\(/, /\beither\(/, /\(either\(.*\) \?\? 1\)/, /\btotal\(/, /\bdeep\(/, /\bfilled\(\)/, /\bfilled\([^)]/, /\bwhich\(\)/, /\bwhich\([^)]/, /\bapplyTo\(/, /\baround\(/, /\bmapAll\(/, /\bsumBy\(/, /\bsumBy\(.*\(x\) => x\.n\)/, /\bisSmall\(/, /\bquiet\(/, /\bpasses\(/,
    // Lists.
    /\.length\b/, /\.length - 1\]/, /\[-1\]/, /\[0\.5\]/, /\]!/, /\.map\(/, /\.filter\(/, /\.filter\(Boolean\)\.length/, /\.slice\(\)/, /\.slice\([^)]/, /\.reduce\(/, /\.reduce\(\(sum, x\)/, /\.reduce\(\(sum, \{ n, opt \}\)/, /\.reduce\(\(sum, \[a, b\]\)/, /\.every\(/, /\.some\(/, /\.includes\(/, /, NaN, -0\]\.includes\(/, /undefined\]\.includes\(/, /\["", "b"\]\.includes\(/,
    /\.indexOf\(/, /, NaN, -0\]\.indexOf\(/, /undefined\]\.indexOf\(/, /\.concat\(/, /\.concat\(\)/, /\[\.\.\./, /, \.\.\./, /Array\.from\(\[/, /Array\.from\(\{ length: /, /new Array\(.*\)\.fill\(/, /\.map\(\(x\) => x \?\? /, /undefined, undefined\]|undefined\]/, /, null, .*\]\[\d\]/, /: \[number, number\]\[\]/, /\.filter\(\(\[a, b\]\) => /, /\?\.\[[01]\]/, /: number\[\]\[\]/, /\[\d\]!\[\d\] \?\?/,
    /\.splice\(/, /\.splice\([^;]*, \w+\.length\);/, /const v\d+ = [vx]\d+\.splice\(/,
    // Texts.
    /\$\{whole\(/, /%`/, /é/, /String\(whole\(/, /String\(maybe\(/, /\)\.toString\(\)/, /% 1000n\)\.toString\(\)/, /\.toFixed\(\)/, /\.toFixed\(2\)/, /\.padStart\(/, /\.padEnd\(/, /\.pad(Start|End)\([-\d.]+\)/, /\.pad(Start|End)\(.*, ""\)/, /\.pad(Start|End)\(.*, "ab"\)/, /\.pad(Start|End)\(.*, String\(LIMIT\)\)/, /\.charAt\(/, /\)\.repeat\(Math/, /""\.repeat\(Math/, /"ab"\.repeat\(Math/, /say\(.*\)\[(-1|0\.5|\d)\] \?\? /, /\.concat\(.*, String\(whole\(/,
    /\]\.join\(\)/, /\]\.join\("-"\)/, /\.map\(String\)\.join\(/, /\.padStart\(2, "0"\)\)\.join\(/, /all \+ x, "/, /\bfirstTwo\(\[/, /\bfirstTwo\(\[\]\)/, /"\.trim\(\)/, /"\.trimStart\(\)/, /"\.toUpperCase\(\)/, /"\.toLowerCase\(\)/, /"\.replace\("a", "\$&b"\)/, /"\.replaceAll\(/, /"\.repeat\(2\)/, /"\.substring\(2, 0\)/,
    /\.startsWith\(/, /\.endsWith\(/, /\.includes\("/, /\.indexOf\("/, /\["7", "ab"\]\.includes\(/, /typeof (say\(|[vx]\d+ ).*"string"/, /say\(.*\) (===|==|!==|!=) "/, /let v\d+: string = /, /const v\d+: string = /, /let v\d+: string;/, /let v\d+;/, /^\s*v\d+ \+= (say|String|`|"|\()/m, /\): string \{$/m, /\bx\d: string/,
    // A power that every engine works out in the same way.
    / \*\*= 2;/, /\(whole\(.*\) \*\* 2\)/, /Math\.pow\(whole\(.*\), 2\)/,
    // Objects and bigints.
    /\{ \.\.\.(?!\{ a: )/, /\.n\b/, /\.on\b/, /\.opt\b/, /\?\.(n|opt)\b/, /\.back\?\./, /\.xs\[/, /\.xs\.length/, /\.pair\[/, /\.pair\.length/, /\.item\.n/, /\?\.xs\.(map|reduce)\(/, /\?\.xs\[/, /\?\.(item|pair)\b/, /{ n: .*, on: .*, tag: /, /, back: make\(/, /: Box\b/, /\d+n\b/, /\bBIG\b/, / \*\* \dn\)/, /\(-\(.*n\b/, /\d_000n/, /0xffn/,
    // Unions of objects.
    /\barea\(/, /\bareaToo\(/, /\bgrow\(/, /\btoShape\(/, /\battempt\(/, /\.kind (===|!==) "/, /"(n|xs|on)" in /, /\.kind === "rect" && /, / \? \{ kind: "disc", n: .* \} : /, /switch \(\w+\.kind\)/, /\} else if \(\w+\.kind === /,
    /\(\{ n: .*, \.\.\.\w+ \}\)\.n/, /\(\{ \.\.\.\w+, n: .* \}\)\.n/, /\.ok \? \w+\.value : /, /\.ok === false && /, /const v\d+ = .* \? \{ a: .* \} : \{ b: /, /\.a \?\? \w+\.b \?\? /, / === null \? .* : (area\(|\w+\.kind)/,
    /^export function \w+\(.*: Shape\b/m, /^export function \w+\(.*: Shape\[\]/m, /^export function \w+\(.*: Shape \| null/m, /^export function \w+\(.*: Res\b/m, /\): Shape \{$/m, /\): Shape\[\] \{$/m, /\): Res \{$/m, /let v\d+w: Shape = /,
    // Two objects of different size, which the engine once mixed up.
    /^export function \w+\((?=.*: Item\b)(?=.*: (Box|Shape)\b)/m,
    // Fields that can be missing.
    /\btaken\(few\(/, /\btaken\(\{ c: .*, \.\.\.\(.* && \{ a: /, /\btaken\(\{ c: .*, \.\.\.\(.* \? \{ a: .* \} : \{ b: /, /\btaken\(over\(/, /\(\{ n: .*, \.\.\.\(.* \? \{ n: .* \} : \{\}\) \}\)\.n/, /\(\{ n: .*, \.\.\.\(.* && \{ n: .* \}\) \}\)\.n/, /\(\{ n: .*, \.\.\.\(.* \?\? \{\}\) \}\)\.n/, /\{ k: 1, \.\.\.\(/,
    /"[ab]" in \{ c: 1, /, /"[ab]" in few\(/, /"opt" in \w+/, /\(\{ opt: .*, \.\.\.\w+ \}\)\.opt \?\? /, /const \{ opt: v\d+ = /, /const \{ a: v\d+ = .*, b: v\d+ = v\d+ /, /const \[v\d+ = .*, v\d+ = v\d+\] = /, /const \{ back: \{ n: v\d+, opt: v\d+ = .* \} = make\(/, /\.map\(\(x\) => \(x .* \? \{ kind: "disc"/,
    // Tables, and sorting.
    /^\s*v\d+\.sort\(\(/m, /return v\d+\.sort\(\(/,
    /\[Math\.abs\(Math\.trunc\(.*\)\) % 3\] \?\? /, /\bTABLE\[/, /\bRULES\[.*\]\.by/, /\bRULES\[.*\]\.more/, /\bSOME\[/, /\b(STEPS|FROZEN)\[/, /\b(STEPS|FROZEN)\./, /\[\.\.\.(STEPS|FROZEN),/, /\]\.sort\(\(a, b\) => a - b\)/, /\.sort\(\(a, b\) => \(a < b \? -1 : 1\)\)/, /\)\.sort\(/, /\.toSorted\(/, /\.sort\(\(a, b\) => .*a\.on/,
    // Functions.
    /const g\d+ = \(.*=> \{$/m, /const g\d+ = \(.*=> [^{\n]/, /number = .*\): number =>/, /\(\w+, \w+\) => /, /\(\w+(, \w+)*\) => \{ /, /^export function \w+\(other\d/m, /^export function .*x\d\?: number/m, /^export function .*x\d(: number)? = /m, /^export function \w+\(.*\{ n: x\dn, on: x\don \}: Item/m, /^export function \w+\(.*\[x\da, x\db\]: /m, /^export function \w+\(.*\{ n: x\dn, \.\.\.x\dr \}: Item/m, /^export function \w+\(.*\[\.\.\.x\d\]: number\[\]/m,
    // Statements.
    /^\s*let v\d+: number = /m, /^\s*const v\d+ = /m, /^\s*let v\d+: number;/m, /^\s*else v\d+ = /m, /: boolean = /, /: bigint = /, /: number \| undefined = /, /: number \| null = /, /: number \| null \| undefined = /, /: \(number \| undefined\)\[\] = /, /: Item = /, /: Item \| undefined = /, /: Name = /, /const \[v\d+, v\d+\] = /, /const \{ n: v\d+, opt: /,
    /^\s*if \(.*\{$/m, /\} else \{/, /if \(.*\) throw new Error\(\)/, /throw new RangeError/, /throw new Error\("no", \{ cause/, /throw new TypeError\(`/, /throw new Refused/, /if \(.*\) return /, /if \(v\d+ !== undefined\) \{/, /if \(v\d+ !== null\) \{/, /if \(v\d+ != null\) \{/, /^\s*\{$/m, /if \(.*\) break;/, /if \(.*\) continue;/,
    /for \(let i\d+ = 0; i\d+ < \d; i\d+\+\+\)/, /; \+\+i\d+\)/, /; i\d+ \+= 1\)/, /for \(let i\d+ = 0, i\d+b = /, /while \(i\d+ < \d\)/, /while \(true\)/, /^\s*do \{/m, /\} while \(/, /for \(const [vxip]\w* of /, /for \(let i\d+ of \w+\.xs\)/, /for \(const \{ n: /, /while \(\+\+i\d+ < 4\)/, /while \(i\d+\+\+ < 3\)/, /while \(\(i\d+ \+= 2\) < 6\)/, /; i\d+\+\+ < 3; v?x?\w+ = \w+ = /, /while \(\(v\d+ = .*\+\+\]\) !== undefined\)/,
    /\.find\(\(\w+(, \w+)*\) => .*\) \?\? /, /\.findIndex\(/, /\.at\(-\d\) \?\? /, /\.at\([^-]/, /\.find\(\(x\) => x\) \?\? /, /\?\.(n|opt) \?\? /, /for \(const \[i\d+n, i\d+\] of .*\.entries\(\)\)/, /^\s*const \{ n: v\d+ \} = v\d+;$/m, /^\s*const \[v\d+ = .*\] = v\d+;$/m, /\.forEach\(\(\) => \{ return \(?v\d+\.sort\(/, /\.forEach\(\(\) => \{ if .* return /, /\.forEach\(\(\) => \{ return v\d+\.push\(/, /\.forEach\(\(\) => \{ .*return \(?\w+( \*?= |\+\+)/, /const g\d+ = \(\) => \{ return .*; \};\n\s*g\d+\(\);/, /^\s*return .*;\n\s*\}\);/m, /\.forEach\(\(/, /\.forEach\((picky|g\d+)\)/, /switch \(same\(/, /switch \((?!same\()/, /case "/, /case -?\d/, /case HALF:/, /case Rank\.High:/, /\bRank\.(Low|Both)\b/, /default: \{$(?:(?!\bcase )[^])*?^\s*break;\n\s*\}\n\s*case /m, /\(\+\(+(!|\w+ [<=>&|])/, /\bNumber\(/, /\]\.reverse\(\)/, /\.toReversed\(\)/, /^\s*\w+\.reverse\(\);/m, /case picky\(3\):/, /case picky\((?!3\))/, /case .*:\n\s*case /, /default: \{/, /^\s*break;$/m,
    // Changes.
    /^\s*;?\(*[vx]\d+\)* = /m, /^\s*\w+ [-+*\/%&|^]= /m, /^\s*\w+ <<= /m, /^\s*\w+ >>>?= /m, /^\s*;\(\w+\) /m, /^\s*;\(\(\w+\)\) /m, /^\s*;?\(*\w+\)*(\+\+|--);/m, /^\s*(\+\+|--)\(?\w+/m, /%= 10{40}n/, /\.push\([^.]/, /\.push\(\.\.\./, /\.push\(.*, v\d+\.length, /, /\{ a: v\d+ \}\.a/, /\[v\d+\]\[0\]!/, /\[\.\.\.\[v\d+\]\]\[0\]!/, /\[v\d+\]\.map\(\(r\) => r\)/, /\{ \.\.\.\{ a: v\d+ \} \}\.a/, /= \[\.\.\.v\d+\];/,
    /\.length > 0\) .*\[.*\]\)* (=|[-+%]=|<<=) /, /\.length > 1\) .*\[1\]/, /\.length > 2\) .* < 2 \? 1 : 0\] /, /^\s*v\d+ = \[/m, /^\s*v\d+\[.*\] = /m, /\.n\)* (=|[+*|]=) /, /\.on\)* = /, /\.opt\)* = /, /\.tag\)* = /, /\.n\)*(\+\+|--)/,
    // An assignment inside an expression.
    /^\s*\w+ = \w+ = /m, /const v\d+ = (\w+\+\+|\+\+\w+)/, /const v\d+ = \(\w+\)--/, /const v\d+ = \(\(?\w+\)? = /, /const v\d+ = \(\w+ [+*|]= /, /const v\d+ = \w+ [-+*\/%] (\w+\+\+|\+\+\w+|\(\w+ = ).* [-+*\/%] \w+;/, /const v\d+ = (\w+|\(\w+ \+ 1\)|(Math\.|math|picky)\w*\(\w+\)) [-+*\/%] (\w+\+\+|\+\+\w+|\()/, /const v\d+ = (Math\.m|mathM)ax\((\w+\+\+|\+\+\w+|\(\(?\w+\)?( [+*|]?= |\)--|--))/, /let v\d+ = shifted\(/, /^\s*if \((\w+\+\+|\+\+\w+|\().*\) \w+ = \w+;/m,
    / \|\|= /, / &&= /, / \?\?= /, /let v\d+: number \| undefined = \[0, /, /\.push\((\w+\+\+|\+\+\w+|\(\w+\)--|\(\(?\w+\)? [+*|]?= )/, / \* 2 \+ \w+;/,
  ],
  traps: [
    /;\[0\]\.forEach\(\(\) => \{ return w\d+\.sort\(/, /;\[0\]\.forEach\(\(\) => \{ if .* return w\d+\.sort\(/, /;\[0\]\.forEach\(\(\) => \{ .*return w\d+\.push\(/,
    /for \(const a of \(/, /\.forEach\(\(a\) => /, /\.forEach\(\(a, i, all\) => /, /\.map\(\(a, i, all\) => all\)/, /\.reduce<number\[\]>\(\(so, a, i, all\) => all/, /\(\(.*\) \? w\d+ : w\d+\)/, /\(maybeList\(w\d+\) \?\? /, /\(void 0, w\d+\)/, /keep\(w\d+\)/,
    /const w\d+: number\[\] = /, /const w\d+: \{ n: number \} = /, /const w\d+ = w\d+;/, /for \(const w\d+ of w\d+\)/, /w\d+\.forEach\(/, /^\s*;?\(*w\d+(\[\d\]|\.n)\)* (=|[+*]=) /m, /^\s*;?\(*w\d+(\[\d\]|\.n)\)*(\+\+|--);/m, /^\s*(\+\+|--)\(?w\d+/m, /;\[w\d+.*\] = \[/, /;\(\{ a: w/, /for \(w\d+.* of \[/, /w\d+(\[\d\]|\.n)! \+= /, /w\d+!(\[\d\]|\.n) = /,
    /;\(w\d+\)\.push\(/, /\.pop\(\)/, /\.length = 1/, /\.sort\(\)/, /Object\.assign\(w\d+/, /w\d+\.concat\(.*\.length/, /w\d+\.concat\(.*\.map\(\(p\) =>/, /\?\.\[0\] \?\? 0\) < 2 \? 1 : 0\]/,
    /, w\d+: any = \(\) => /, /, w\d+: any = \{ f: /, / = \(\(\) => .*\) as any;/, /; i\d+\+\+\) \{ const w\d+: any = \(\) => /, /of \[.*\]\) \{ const w\d+ = \(\) => /,
  ],
};

/** Takes the kinds that these functions have off the list. */
function found(name, functions) {
  const text = functions.map((f) => f.text).join("\n");
  KINDS[name] = KINDS[name].filter((kind) => !kind.test(text));
}

/** Stops if the generator doesn't write one of them any more. Some are rare, so what a run misses by chance is looked for with further seeds. A run that is shorter than usual isn't asked. */
function complete() {
  if (programs < 1500) return;
  const lost = () => Object.entries(KINDS).flatMap(([name, kinds]) => kinds.map((kind) => `${kind} in "${name}"`));
  let more = 0;
  for (; (lost().length || used.size < CHOICES) && more < 1000; more++) {
    for (const [name, size] of [["compare", 5], ["traps", 0]]) {
      const { functions } = makeFile(seed * 3_000_017 + more, PER_FILE, size);
      functions.forEach((f, i) => randomContract(f, i));
      found(name, functions);
    }
  }
  if (more) console.log(`kinds of code: ${more} more files to find them all`);
  if (lost().length) throw new Error(`the generator never wrote ${lost().join(" or ")}, so this would test less than it says`);
  if (used.size !== CHOICES) throw new Error(`the generator took ${used.size} different choices, and not ${CHOICES}, so this would test something else than it says. If that is on purpose, change CHOICES`);
}

function run(cwd, args) {
  const p = spawnSync(holdsup, [...args, "--json"], { cwd, encoding: "utf8", maxBuffer: 1 << 28 });
  try {
    return JSON.parse(p.stdout);
  } catch {
    throw new Error(`holdsup ${args.join(" ")} in ${cwd} stopped: ${p.error ?? p.signal ?? ""} ${p.stderr}`);
  }
}

/** `size` is how long the functions are, and 0 stands for the small ones that holdsup mostly has to refuse. */
function compare(name, programs, size) {
  const cwd = join(dir, name);
  mkdirSync(cwd);
  project(cwd);
  const all = [];
  for (let i = 0; i * PER_FILE < programs; i++) {
    const file = makeFile(seed * 1_000_003 + i, Math.min(PER_FILE, programs - i * PER_FILE), size, false, i % 6 === 5);
    all.push(...file.functions);
    const js = i % 6 === 5 && asJavaScript(file, `h${i}`);
    if (js) writeFileSync(join(cwd, `h${i}.ts`), js.helpers);
    // A `.d.ts` file next to it that is wrong must change nothing.
    if (js && i % 12 === 5) writeFileSync(join(cwd, `p${i}.d.ts`), file.functions.map((f) => `export declare function ${f.name}(): 1;\n`).join(""));
    writeFileSync(join(cwd, js ? `p${i}.js` : `p${i}.ts`), js ? js.text : file.text);
    writeFileSync(join(cwd, `p${i}.proof.ts`), proofHeader(js ? `p${i}.js` : `p${i}`, file.functions) + file.functions.map((f, k) => randomContract(f, seed * 7919 + i * PER_FILE + k, !!js)).join(""));
  }
  found(name, all);
  const j = run(cwd, ["compare", "--inputs", String(inputs)]);
  failures.push(...j.differences.map((d) => ({ compare: d })));
  // A refusal is no difference. One that says that holdsup passed over some code is a bug all the same.
  const read = spawnSync(process.execPath, [frontend, cwd], { encoding: "utf8", maxBuffer: 1 << 28 });
  const { functions, refusals } = JSON.parse(read.stdout).module;
  // The engine refuses a function that gives two things one name, and counts it like any other that it can't read.
  const declared = (f) => JSON.stringify(f.body).match(/"let(_in)?":"[^"]*"/g) ?? [];
  failures.push(...functions.filter((f) => new Set(declared(f)).size < declared(f).length).map((f) => ({ "declared twice": f.name })));
  failures.push(...refusals.filter((r) => r.reason.includes("a bug in holdsup")).map((r) => ({ refused: r })));
  console.log(`${name}: ${j.contracts} programs, ${j.refused} refused, ${j.compared} inputs compared, ${j.differences.length} differences`);
  // A generator that mostly writes what holdsup refuses tests nothing. Usually it is a fifth. TypeScript itself can't read a file now and then:
  // in `(a) < ({ n: f(k<S>(1)) })` it takes the first `<` for the start of a type.
  if (size && j.refused > j.contracts / 3) failures.push({ compare: `${j.refused} of ${j.contracts} programs were refused` });
}

async function check() {
  const cwd = join(dir, "check");
  mkdirSync(cwd);
  project(cwd);
  const expected = new Map();
  for (let i = 0; i * PER_FILE < checks; i++) {
    const file = makeFile(seed * 2_000_003 + i, Math.min(PER_FILE, checks - i * PER_FILE), 3, true);
    writeFileSync(join(cwd, `c${i}.ts`), file.text);
    // Node only loads TypeScript by itself if there is nothing but types to remove, and there is an `enum`.
    const real = await import(`data:text/javascript,${encodeURIComponent(stripTypeScriptTypes(file.text, { mode: "transform" }))}`);
    let proof = proofHeader(`c${i}`, file.functions);
    for (const f of file.functions) {
      const id = `c${i}.proof.ts#${f.name}`;
      const given = Object.fromEntries(f.inputs.map((x) => [x.name, input(x.make())]));
      try {
        // A loop that adds to its own array, under another name, never ends.
        globalThis.once = () => real[f.name](...Object.values(given));
        proof += falseContract(f, given, runInThisContext("once()", { timeout: 300 }));
        expected.set(id, ["false once", "false for one result"]);
      } catch (e) {
        if (e?.code === "ERR_SCRIPT_EXECUTION_TIMEOUT") continue;
        proof += falseNeverFails(f);
        expected.set(id, ["never fails"]);
      }
    }
    writeFileSync(join(cwd, `c${i}.proof.ts`), proof);
  }
  const j = run(cwd, ["check", "--timeout", "2"]);
  failures.push(...j.errors.map((e) => ({ check: e })));
  const seen = {};
  for (const r of j.results) {
    seen[r.verdict] = (seen[r.verdict] ?? 0) + 1;
    const wanted = expected.get(r.id.slice(0, r.id.lastIndexOf("/")));
    if (r.verdict === "PROVEN" && wanted.includes(r.rule)) failures.push({ "false proof": r.id });
    if (r.verdict === "BROKEN" && (!r.replayed || r.rule === "true")) failures.push({ "wrong failure": r });
    if (r.verdict === "ERROR" || r.tool_bug || /behaved differently|did not finish|stopped|a bug in holdsup/.test(r.reason)) failures.push({ "the model is wrong": r });
  }
  console.log(`check: ${expected.size} programs, verdicts ${JSON.stringify(seen)}`);
}

const start = Date.now();
if (programs) {
  compare("compare", programs, 5);
  compare("traps", Math.ceil(programs / 4), 0);
  complete();
}
if (checks) await check();
// Texts have a generator of their own.
if (programs) {
  const texts = spawnSync(process.execPath, [fileURLToPath(new URL("texts.mjs", import.meta.url)), "--seed", String(seed)], { stdio: "inherit" });
  if (texts.status !== 0) failures.push({ texts: "see above" });
}
for (const f of failures.slice(0, 20)) console.log(JSON.stringify(f, null, 1));
console.log(`seed ${seed}: ${failures.length ? `${failures.length} FAILURES` : "no failures"} in ${((Date.now() - start) / 1000).toFixed(1)} s`);
if (failures.length || o.keep) console.log(`the programs are in ${dir}`);
else rmSync(dir, { recursive: true });
process.exit(failures.length ? 1 : 0);
