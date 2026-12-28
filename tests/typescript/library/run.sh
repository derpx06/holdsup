#!/bin/sh
# Installs the npm packages that scripts/packages.sh made in a new project, and uses them with Node's test runner, Vitest and Jest.
# Without holdsup on PATH and without HOLDSUP_BIN, so the engine has to come with the packages.
set -eu
command -v npm >/dev/null || { echo "npm is not installed" >&2; exit 77; }
root=$(cd "$(dirname "$0")/../../.." && pwd)
library=$(ls -t "$root"/dist/holdsup-[0-9]*.tgz 2>/dev/null | head -1)
engine=$(ls -t "$root/dist/holdsup-$(node -p 'process.platform + "-" + process.arch')"-*.tgz 2>/dev/null | head -1)
[ -f "$library" ] && [ -f "$engine" ] || { echo "there are no packages. Run scripts/packages.sh first" >&2; exit 77; }
# An old package passes the old tests and says nothing about the code of now.
newer=$(find "$root/crates" -name '*.rs' -not -path '*/tests/*' -newer "$engine" | head -1)$(find "$root/frontends/typescript" -path '*/node_modules' -prune -o -name '*.*s' -newer "$library" -print | head -1)
[ -z "$newer" ] || { echo "the packages in dist/ are older than $newer. Run scripts/packages.sh again" >&2; exit 1; }
unset HOLDSUP_BIN HOLDSUP_HOME HOLDSUP_LIBRARY HOLDSUP_Z3 HOLDSUP_NODE || true
# On disk and not in /tmp, which is often in memory: this installs three test runners.
base=${TMPDIR:-$root/.tools/scratch}
mkdir -p "$base"
export MSYS=winsymlinks:nativestrict  # On Windows, `ln -s` copies without this.
dir=$(mktemp -d "$base/holdsup js \$x.XXXXXX")
trap 'rm -rf "$dir"' EXIT
export XDG_CACHE_HOME="$dir/cache"
cd "$dir"
echo '{"name": "shop", "private": true}' > package.json
# npm goes on without the other systems' engines, which aren't published.
add() {
  npm install --loglevel=error --no-audit --no-fund --ignore-scripts "$@" && return
  # npm only says where it failed in its log.
  echo "FAIL  npm $(npm --version) with Node $(node --version) can't install $*"
  log=$(ls -t "$(npm config get cache)"/_logs/*-debug-0.log | head -20 | while read -r f; do if grep -q 'verbose stack' "$f"; then echo "$f"; break; fi; done)
  grep -E 'verbose stack|warn|http fetch .* (4|5)[0-9][0-9] ' "$log" | tail -25
  exit 1
}
add "$library" "$engine"
# npm 10 crashes when it looks for the peers of Vitest 4, also without holdsup: "Cannot read properties of null (reading 'edgesOut')".
add --legacy-peer-deps vitest@4 jest@30

# project BODY EXTENSION
project() {
  rm -rf ./src && mkdir src
  if [ "$2" = ts ]; then
    printf 'export function off(price: number, cut: number): number {\n  %s\n}\n' "$1" > src/shop.ts
  else
    printf '/** @param {number} price @param {number} cut @returns {number} */\nexport function off(price, cut) {\n  %s\n}\n' "$1" > src/shop.mjs
  fi
  from=./shop$([ "$2" = ts ] || echo .mjs)
  cat > "src/shop.proof.$2" <<JS
import { contract, int } from "holdsup";
import { off } from "$from";

contract(off, {
  inputs: { price: int(0, 1_000_000), cut: int(0, 1_000_000) },
  ensures: { "never negative": (result) => result >= 0 },
});
JS
}
# expect NAME pass|fail TEXT ACCEPT: runs the project's tests with each runner, and looks for TEXT in what a failing one prints.
expect() {
  settings="{ accept: [$4] }"
  printf 'import { checkContracts } from "holdsup/node";\ncheckContracts("src", %s);\n' "$settings" > node.test.mjs
  printf 'import { checkContracts } from "holdsup/vitest";\ncheckContracts("src", %s);\n' "$settings" > vitest.test.mjs
  printf 'const { checkContracts } = require("holdsup/jest");\ncheckContracts("src", %s);\n' "$settings" > jest.test.cjs
  for with in "node --test node.test.mjs" "npx vitest run vitest.test.mjs" "npx jest --rootDir . --testMatch **/jest.test.cjs"; do
    set -f
    # shellcheck disable=SC2086
    if out=$($with 2>&1); then got=pass; else got=fail; fi
    set +f
    out=$(printf '%s\n' "$out" | sed 's/\\#/#/g')
    runner=${with#npx } runner=${runner%% *}
    [ "$2" = fail ] && text=$3 || text=
    case $got-$out in
      "$2-"*"$text"*) echo "ok: $1 ($runner)" ;;
      *) echo "WRONG: $1 ($runner): $got, but expected $2 with '$3'"; echo "$out"; exit 1 ;;
    esac
  done
}

project 'return Math.max(0, price - cut);' ts
expect "a proven contract passes" pass '' ''
project 'return Math.max(0, price - cut);' mjs
expect "also in JavaScript" pass '' ''
project 'return price - cut;' ts
expect "a broken rule fails with the input" fail 'BROKEN: off(price: 0, cut: 1) returned -1' ''
expect "a broken rule can't be accepted" fail 'BROKEN: off(' '"UNKNOWN", "TESTED", "BOUNDED"'
expect "only three verdicts can be accepted" fail 'accept needs BOUNDED, TESTED or UNKNOWN' '"BROKEN"'
project 'return new Map([[1, 2]]).get(1) ?? 0;' ts
expect "what can't be decided fails" fail 'UNKNOWN: ' ''
expect "unless it is accepted" pass '' '"UNKNOWN"'
project 'return Math.max(0, price - cut);' ts
(export HOLDSUP_BIN=/nowhere/holdsup; expect "a missing engine fails" fail "engine was not found" '') || exit 1
(export HOLDSUP_BIN='./x&y/holdsup.cmd'; expect "a script in place of the engine fails" fail "not a script" '') || exit 1
sed 's/cut: int/cat: int/' src/shop.proof.ts > t && mv ./t src/shop.proof.ts
expect "a contract that is written wrongly fails" fail 'shop.proof.ts:' ''
rm ./src/shop.proof.ts
expect "no contracts at all fails" fail 'there are no proof files in' ''

# elsewhere NAME TEXT COMMAND...: the contracts hold, but the tests of this runner would load other code, and TEXT says so.
elsewhere() {
  name=$1 text=$2; shift 2
  if out=$("$@" 2>&1); then got=pass; else got=fail; fi
  out=$(printf '%s\n' "$out" | sed -e 's/\\#/#/g' -e "s/\\\\'/'/g")  # Node.js 22 writes `#` and `'` with a `\` in front.
  case $got-$out in "fail-"*"$text"*) echo "ok: $name" ;; *) echo "WRONG: $name: $got, but expected '$text'"; echo "$out"; exit 1 ;; esac
}
project 'return Math.max(0, price - cut);' ts
printf 'export function off(price: number, cut: number): number {\n  return price - cut;\n}\n' > src/broken.ts
expect "the same code in the tests" pass '' ''
other='but the tests run other code: here, `./shop` in'
cat > alias.config.mjs <<'JS'
export default { test: { alias: [{ find: /^\.\.?\/(src\/)?shop$/, replacement: `${import.meta.dirname}/src/broken.ts` }] } };
JS
elsewhere "an alias in Vitest" "$other" npx vitest run --config alias.config.mjs vitest.test.mjs
printf 'import { vi } from "vitest";\nimport { checkContracts } from "holdsup/vitest";\nvi.mock("./src/shop");\ncheckContracts("src");\n' > mock.test.mjs
elsewhere "a mock in Vitest" 'the tests in this file get a mock instead' npx vitest run mock.test.mjs
printf 'module.exports = { process: (text) => ({ code: require("typescript").transpileModule(text, { compilerOptions: { module: 1, target: 9 } }).outputText }) };\n' > transform.cjs
printf 'const base = { rootDir: ".", testMatch: ["**/jest.test.cjs"], transform: { "[.]ts$": "<rootDir>/transform.cjs" } };\nmodule.exports = { ...base, ...JSON.parse(process.env.MORE ?? "{}") };\n' > jest.config.cjs
elsewhere "moduleNameMapper in Jest" "$other" env MORE='{ "moduleNameMapper": { "^.*/shop$": "<rootDir>/src/broken.ts" } }' npx jest
printf 'const { checkContracts } = require("holdsup/jest");\njest.mock("./src/shop");\ncheckContracts("src");\n' > mock.test.cjs
elsewhere "a mock in Jest" 'the tests in this file get a mock instead' env MORE='{ "testMatch": ["**/mock.test.cjs"] }' npx jest
printf 'const { checkContracts } = require("holdsup/jest");\ntest("another", () => {});\ncheckContracts("src");\n' > auto.test.cjs
elsewhere "automock in Jest" '`checkContracts` never ran' env MORE='{ "testMatch": ["**/auto.test.cjs"], "automock": true }' npx jest
elsewhere "automock in Jest, but not of holdsup" 'the tests in this file get a mock instead' env MORE='{ "testMatch": ["**/auto.test.cjs"], "automock": true, "unmockedModulePathPatterns": ["/node_modules/holdsup/"] }' npx jest
# Jest takes what `__mocks__` has for a package without being told to.
mkdir -p packages/rate __mocks__ && ln -s ../packages/rate node_modules/rate
printf '{ "name": "rate", "version": "1.0.0", "main": "index.ts" }' > packages/rate/package.json
printf 'export function least(x: number): number {\n  return Math.max(0, x);\n}\n' > packages/rate/index.ts
printf 'import { least } from "rate";\nexport function off(price: number, cut: number): number {\n  return least(price - cut);\n}\n' > src/shop.ts
expect "a linked package" pass '' ''
printf 'exports.least = (x) => x;\n' > __mocks__/rate.js
elsewhere "a mock of a package in Jest" 'the tests in this file get a mock instead' npx jest
rm -r ./__mocks__ ./packages && rm ./node_modules/rate
# Both take the .js of two files with the same name, and the proof is about the .ts.
project 'return Math.max(0, price - cut);' ts
printf 'exports.off = (price, cut) => price - cut;\n' > src/shop.js
elsewhere "a .js next to the .ts in Vitest" "$other" npx vitest run vitest.test.mjs
elsewhere "a .js next to the .ts in Jest" "$other" npx jest
rm ./src/shop.js
printf 'import { LIMIT } from "./limit";\nconst CAP = LIMIT * 2;\nexport function off(price: number, cut: number): number {\n  return Math.min(CAP, Math.max(0, price - cut));\n}\n' > src/shop.ts
printf 'import { off } from "./shop";\nexport const LIMIT = 10;\nexport const none = () => off(0, 0);\n' > src/limit.ts
expect "files that import each other" fail 'import each other' ''
printf 'import { least } from "./least";\nimport "./patch.cjs";\nexport function off(price: number, cut: number): number {\n  return least(price - cut);\n}\n' > src/shop.ts
printf 'export function least(x: number): number {\n  return Math.max(0, x);\n}\n' > src/least.ts
printf 'require("./least.ts").least = (x) => x;\n' > src/patch.cjs
expect "another file writes to what a file exports" fail 'can export something else' ''
project 'return Math.max(0, price - cut);' ts
printf 'export function off(price: number, cut: number): number {\n  return price - cut;\n}\n' > src/broken.ts
printf 'import { registerHooks } from "node:module";\nregisterHooks({ resolve: (name, context, next) => next(name === "./shop" ? "./broken.ts" : name, context) });\n' > hooks.mjs
elsewhere "a hook in Node" "$other" node --import ./hooks.mjs --test node.test.mjs
# Contracts that are asked for too late, or never, must not pass in silence, even though the ones here hold.
project 'return Math.max(0, price - cut);' ts
expect "at the top of the file" pass '' ''
late() {
  printf 'import { after as afterAll, before as beforeAll, test } from "node:test";\nimport { checkContracts } from "holdsup/node";\n%s\n' "$2" > late.node.mjs
  printf 'import { afterAll, beforeAll, test } from "vitest";\nimport { checkContracts } from "holdsup/vitest";\n%s\n' "$2" > late.test.mjs
  printf 'const { checkContracts } = require("holdsup/jest");\n%s\n' "$2" > late.test.cjs
  elsewhere "$1 (Vitest)" 'never ran, or ran when it was too late' npx vitest run late.test.mjs
  elsewhere "$1 (Jest)" 'checkContracts' env MORE='{ "testMatch": ["**/late.test.cjs"] }' npx jest
  # Node's test runner takes tests at any time, also from a hook.
  [ "${3-}" != node ] || elsewhere "$1 (node)" 'never ran, or ran when it was too late' node --test late.node.mjs
}
slow='test("another", () => new Promise((done) => setTimeout(done, 1500)));'
late "never" "if (1 > 2) checkContracts(\"src\"); $slow" node
late "in beforeAll" "beforeAll(() => { checkContracts(\"src\"); }); $slow"
late "in afterAll" "afterAll(() => { checkContracts(\"src\"); }); $slow"
late "from a timer" "setTimeout(() => checkContracts(\"src\"), 0); $slow"
late "in a test that catches it" 'test("contracts", () => { try { checkContracts("src"); } catch {} });'
rm ./late.node.mjs ./late.test.mjs ./late.test.cjs
node "$root/tests/typescript/library/loaded.mjs"
rm -r ./loaded
for runner in node vitest jest; do node "$root/tests/typescript/library/places.mjs" $runner; node "$root/tests/typescript/library/ways.mjs" $runner; done
rm -r ./places ./ways
# A mock that comes after the check, and one that isn't of this code.
printf 'import { test, vi } from "vitest";\nimport { checkContracts } from "holdsup/vitest";\ncheckContracts("src");\ntest("x", async () => {\n  vi.doMock("./src/shop", () => ({ off: () => -1 }));\n  await import("./src/shop");\n});\n' > mock.test.mjs
elsewhere "a later mock in Vitest" 'the tests in this file get a mock instead' npx vitest run mock.test.mjs
for by in 'jest.resetModules();' 'jest.isolateModules(() => require("./src/shop"));'; do
  printf 'const { checkContracts } = require("holdsup/jest");\ncheckContracts("src");\ntest("x", () => {\n  jest.doMock("./src/shop", () => ({ off: () => -1 }));\n  %s\n});\n' "$by" > mock.test.cjs
  elsewhere "a later mock in Jest, $by" 'the tests in this file get a mock instead' env MORE='{ "testMatch": ["**/mock.test.cjs"] }' npx jest
done
printf 'import { mock, test } from "node:test";\nimport { checkContracts } from "holdsup/node";\ncheckContracts("src");\ntest("x", () => {\n  mock.module("./src/shop.ts", { namedExports: { off: () => -1 } });\n});\n' > mock.node.mjs
elsewhere "a mock in Node" 'the tests in this file get a mock instead' node --experimental-test-module-mocks --test mock.node.mjs
rm ./mock.node.mjs
# Node.js says what has failed when all is done, and this ends the program before that.
printf 'export function off(price: number, cut: number): number {\n  return price - cut;\n}\n' > src/shop.ts
for by in 'after(() => process.exit());' 'after(() => process.exit(0));' 'test("last", () => process.exit(0));' 'test("a server", () => { setTimeout(() => process.exit(0), 1); });'; do
  printf 'import { after, test } from "node:test";\nimport { checkContracts } from "holdsup/node";\ncheckContracts("src");\n%s\n' "$by" > exit.node.mjs
  elsewhere "an early end in Node, $by" 'something called `process.exit()`' node --test exit.node.mjs
done
for by in 'afterAll(() => process.exit());' 'test("last", () => process.exit(0));'; do
  printf 'const { checkContracts } = require("holdsup/jest");\ncheckContracts("src");\n%s\n' "$by" > exit.test.cjs
  elsewhere "an early end in Jest, $by" 'a test called `process.exit()`' env MORE='{ "testMatch": ["**/exit.test.cjs"] }' npx jest -i
done
rm ./exit.test.cjs
# Node's tests also run there, but the other test runner doesn't hear of them.
printf 'import { checkContracts } from "holdsup/node";\nimport { test } from "vitest";\ntest("x", () => {});\ncheckContracts("src");\n' > other.test.mjs
elsewhere "the import for Node in Vitest" 'Import `checkContracts` from "holdsup/vitest"' npx vitest run other.test.mjs
rm ./other.test.mjs
# While a test waits for a timer like this one, Node.js says that it is about to end, and then goes on.
printf 'import { test } from "node:test";\nimport { setTimeout as sleep } from "node:timers/promises";\nimport { checkContracts } from "holdsup/node";\ntest("waits", () => sleep(50, undefined, { ref: false }));\ntest("ends", () => process.exit(0));\ncheckContracts("src");\n' > exit.node.mjs
# Some versions of Node.js don't wait there, and cancel the tests before anything calls `process.exit()`.
printf 'import { test } from "node:test";\nimport { setTimeout as sleep } from "node:timers/promises";\ntest("waits", () => sleep(50, undefined, { ref: false }));\n' > probe.node.mjs
early='something called `process.exit()`'
case $(node --test probe.node.mjs 2>&1) in *"Promise resolution is still pending"*) early='Promise resolution is still pending' ;; esac
rm ./probe.node.mjs
elsewhere "an early end in Node after a quiet timer" "$early" node --test exit.node.mjs
# With this option, Node.js takes a rule that failed for another one that passed.
if [ "$(node -p 'process.allowedNodeEnvironmentFlags.has("--test-rerun-failures")')" = true ]; then
  printf 'import { checkContracts } from "holdsup/node";\ncheckContracts("src");\n' > exit.node.mjs
  for i in 1 2 3; do elsewhere "running only what failed in Node, $i" 'BROKEN: off(' node --test --test-rerun-failures=state.json exit.node.mjs; done
  printf 'import { run } from "node:test";\nlet bad = 0;\nconst all = run({ files: ["exit.node.mjs"], isolation: "none", rerunFailuresFilePath: "other.json" });\nall.on("test:fail", (t) => { bad = 1; console.log(t.details.error.cause?.message ?? t.details.error.message); });\nall.on("end", () => (process.exitCode ||= bad));\nall.resume();\n' > own.mjs
  for i in 1 2 3; do elsewhere "running only what failed in Node with \`run\`, $i" 'BROKEN: off(' node own.mjs; done
  rm ./own.mjs
fi
# Who asks for another test by its name only gets that one.
printf 'import { test } from "node:test";\nimport { checkContracts } from "holdsup/node";\ncheckContracts("src");\ntest("mine", () => {});\n' > exit.node.mjs
out=$(node --test --test-name-pattern=mine exit.node.mjs 2>&1) && echo "ok: one test by its name" || { echo "WRONG: one test by its name"; echo "$out"; exit 1; }
project 'return Math.max(0, price - cut);' ts
printf 'import { after, test } from "node:test";\nimport { checkContracts } from "holdsup/node";\ncheckContracts("src");\nafter(() => process.exit());\n' > exit.node.mjs
printf 'const { checkContracts } = require("holdsup/jest");\ncheckContracts("src");\nafterAll(() => process.exit());\n' > exit.test.cjs
out=$(MORE='{ "testMatch": ["**/exit.test.cjs"] }' npx jest -i 2>&1) && echo "ok: an early end in Jest when all is fine" || { echo "WRONG: an early end in Jest when all is fine"; echo "$out"; exit 1; }
rm ./exit.test.cjs
out=$(node --test exit.node.mjs 2>&1) && echo "ok: an early end when all is fine" || { echo "WRONG: an early end when all is fine"; echo "$out"; exit 1; }
if [ "$(node -p 'process.allowedNodeEnvironmentFlags.has("--test-rerun-failures")')" = true ]; then
  printf 'import { checkContracts } from "holdsup/node";\ncheckContracts("src");\ncheckContracts("nope");\n' > exit.node.mjs
  for i in 1 2 3; do elsewhere "a check that can't be done, and running only what failed in Node, $i" './nope' node --test --test-rerun-failures=third.json exit.node.mjs; done
fi
rm ./exit.node.mjs
# In a repository with several projects, a path counts from the one that the test belongs to. The code of the outer one holds, and that of the inner one doesn't.
mkdir -p packages/a/test && cp -r src packages/a/src
printf 'export function off(price: number, cut: number): number {\n  return price - cut;\n}\n' > packages/a/src/shop.ts
printf '{ "name": "a" }' > packages/a/package.json && printf '{ "type": "module" }' > packages/a/test/package.json
printf 'import { checkContracts } from "holdsup/node";\ncheckContracts("src");\n' > packages/a/test/a.node.mjs
printf 'import { checkContracts } from "holdsup/vitest";\ncheckContracts("src");\n' > packages/a/test/a.test.mjs
printf 'const { checkContracts } = require("holdsup/jest");\ncheckContracts("src");\n' > packages/a/test/a.test.cjs
printf 'export default { test: { projects: ["packages/*"] } };\n' > projects.config.mjs
printf 'module.exports = { projects: [{ rootDir: `${__dirname}/packages/a`, testMatch: ["**/a.test.cjs"], transform: { "[.]ts$": "<rootDir>/../../transform.cjs" } }] };\n' > projects.config.cjs
# One process for the test files of two projects: the first one holds, and the second one doesn't.
printf 'import { checkContracts } from "holdsup/node";\ncheckContracts("src");\n' > node.test.mjs
# Node.js 22 has another name for it.
alone=--test-isolation=none; node $alone -e 0 2>/dev/null || alone=--experimental-test-isolation=none
elsewhere "two projects in one process" "packages/a/src/shop.proof.ts#off" node --test $alone node.test.mjs packages/a/test/a.node.mjs
printf 'import { test } from "node:test";\nimport { check } from "holdsup/testing";\ntest("x", () => { check("src"); });\n' > packages/a/test/plain.node.mjs
elsewhere "check() in another project" 'BROKEN: off(' node --test packages/a/test/plain.node.mjs
printf 'const { check } = require("holdsup/testing");\nrequire("node:test").test("x", () => { check("src"); });\n' > packages/a/test/plain.node.cjs
elsewhere "check() in another project, CommonJS" 'BROKEN: off(' node --test packages/a/test/plain.node.cjs
rm ./packages/a/test/plain.node.mjs ./packages/a/test/plain.node.cjs
printf 'import { test } from "node:test";\nimport { check } from "holdsup/testing";\ntest("x", check.bind(null, "src"));\n' > packages/a/test/bound.node.mjs
elsewhere "a call that no file makes" "can't tell which test file calls it" node --test packages/a/test/bound.node.mjs
cp packages/a/package.json kept.json
printf '\357\273\277{ "name": "a" }' > packages/a/package.json
elsewhere "a package.json with a mark in front" 'packages/a/src/shop.proof.ts#off' node --test packages/a/test/a.node.mjs
printf '{ "name": "a", }' > packages/a/package.json
elsewhere "a package.json that can't be read" "can't tell to which package" node --test packages/a/test/a.node.mjs
mv ./kept.json packages/a/package.json
printf 'import "./packages/a/test/a.node.mjs";\n' > all.test.mjs
elsewhere "a test that loads the one of another project" "packages/a/src/shop.proof.ts#off" node --test all.test.mjs
printf 'import { test } from "node:test";\nimport { checkContracts } from "holdsup/node";\nif (1 > 2) checkContracts("src");\ntest("x", () => {});\n' > never.test.mjs
elsewhere "never in one of two files in one process" 'never ran, or ran when it was too late' node --test $alone node.test.mjs never.test.mjs
printf 'import { checkContracts } from "holdsup/node";\n// export this\nif (1 > 2) checkContracts("src");\nexport const other = 1;\nexport function unrelated() {}\n' > never.test.mjs
elsewhere "never, in a file that exports something else" 'never ran, or ran when it was too late' node --test $alone node.test.mjs never.test.mjs
printf 'import { checkContracts } from "holdsup/node";\nconst run = (folder) => checkContracts(folder);\nexport const contracts = (folder) => run(folder);\n' > helper.mjs
printf 'import { contracts } from "./helper.mjs";\ncontracts("src");\n' > helped.test.mjs
out=$(node --test $alone node.test.mjs helped.test.mjs 2>&1) && echo "ok: a helper that calls it for others" || { echo "WRONG: a helper that calls it for others"; echo "$out"; exit 1; }
printf 'import { test } from "node:test";\nimport { contracts as c } from "./barrel.mjs";\nif (1 > 2) c("src");\ntest("x", () => {});\n' > zero.test.mjs
printf 'export { contracts, other } from "./helper.mjs";\n' > barrel.mjs
printf 'export const other = 1;\n' >> helper.mjs
printf 'import { test } from "node:test";\nimport { other } from "./barrel.mjs";\ntest("x", () => other);\n' > other.test.mjs
elsewhere "a helper that is never called, in the last file" 'zero.test.mjs' node --test $alone node.test.mjs zero.test.mjs
elsewhere "a helper that only another file calls" 'zero.test.mjs' node --test $alone helped.test.mjs zero.test.mjs
out=$(node --test $alone helped.test.mjs other.test.mjs 2>&1) && echo "ok: another part of a helper's file" || { echo "WRONG: another part of a helper's file"; echo "$out"; exit 1; }
rm ./all.test.mjs ./never.test.mjs ./helper.mjs ./helped.test.mjs ./zero.test.mjs ./barrel.mjs ./other.test.mjs
for from in . packages/a; do
  up=$([ $from = . ] && echo . || echo ../..) at=$([ $from = . ] && echo packages/a/ || true)
  cd $from
  elsewhere "a project inside of another, from $from (node)" "${at}src/shop.proof.ts#off" node --test "${at}test/a.node.mjs"
  elsewhere "a project inside of another, from $from (Jest)" "${at}src/shop.proof.ts#off" node $up/node_modules/jest/bin/jest.js -c "$dir/projects.config.cjs"
  if [ $from = . ]; then set -- --config projects.config.mjs; else set -- test/a.test.mjs; fi
  elsewhere "a project inside of another, from $from (Vitest)" "${at}src/shop.proof.ts#off" node $up/node_modules/vitest/vitest.mjs run "$@"
  cd "$dir"
done
rm -r ./packages && rm ./projects.config.mjs ./projects.config.cjs
# The condition is only on for the tests.
cp package.json package.json.old
node -e 'const fs = require("fs"), p = JSON.parse(fs.readFileSync("package.json")); p.imports = { "#rate": { dev: "./src/broken.ts", default: "./src/rate.ts" } }; fs.writeFileSync("package.json", JSON.stringify(p));'
cp src/shop.ts src/rate.ts && sed 's/Math.max(0, price - cut)/price - cut/' src/shop.ts > src/broken.ts
printf 'import { off as real } from "#rate";\nexport function off(price: number, cut: number): number {\n  return real(price, cut);\n}\n' > src/shop.ts
expect "a condition that is off" pass '' ''
elsewhere "a condition in Node" 'here, `#rate` in' node --conditions=dev --test node.test.mjs
printf 'export default { resolve: { conditions: ["dev"] }, ssr: { resolve: { conditions: ["dev"] } } };\n' > dev.config.mjs
elsewhere "a condition in Vitest" 'here, `#rate` in' npx vitest run --config dev.config.mjs vitest.test.mjs
elsewhere "a condition in Jest" 'here, `#rate` in' env MORE='{ "testEnvironmentOptions": { "customExportConditions": ["dev", "node"] } }' npx jest
mv ./package.json.old package.json
rm ./jest.config.cjs ./mock.test.mjs ./mock.test.cjs ./auto.test.cjs

# Vitest only runs contracts again after a change in the code if its settings name the folder, as the README says.
cat > vitest.config.mjs <<'JS'
import { configDefaults, defineConfig } from "vitest/config";
export default defineConfig({
  test: { forceRerunTriggers: [...configDefaults.forceRerunTriggers, `${import.meta.dirname.replaceAll("\\", "/")}/src/**`] },
});
JS
printf 'import { checkContracts } from "holdsup/vitest";\ncheckContracts("src");\n' > vitest.test.mjs
# seen NAME OUTPUT: the contract ran and is broken.
seen() {
  case $2 in *"BROKEN: off("*) echo "ok: $1" ;; *) echo "WRONG: $1"; echo "$2"; exit 1 ;; esac
}
project 'return Math.max(0, price - cut);' ts
printf 'node_modules\n.holdsup\ncache\n' > .gitignore
git init -q . && git add . && git -c user.name=test -c user.email=test@example.invalid -c commit.gpgsign=false commit -qm base
node node_modules/vitest/vitest.mjs --watch vitest.test.mjs > watch.log 2>&1 &
watch=$!
trap 'kill "$watch" 2>/dev/null || true; rm -rf "$dir"' EXIT
waits() { for _ in $(seq 60); do ! grep -q "$1" watch.log || return 0; sleep 0.5; done; }
waits "Waiting for file changes"
project 'return price - cut;' ts
waits "BROKEN: off("
kill "$watch" || true
wait "$watch" || true
trap 'rm -rf "$dir"' EXIT
seen "vitest --watch notices a change in the code" "$(cat watch.log)"
seen "vitest --changed too" "$(npx vitest run --changed vitest.test.mjs 2>&1 || true)"
seen "vitest related too" "$(npx vitest related src/shop.ts --run 2>&1 || true)"

project 'return price - cut;' ts
code=0; out=$(npx holdsup check src 2>&1) || code=$?
case $code-$out in 1-*BROKEN*) echo "ok: the command" ;; *) echo "WRONG: npx holdsup: $code $out"; exit 1 ;; esac

# As somebody new would: `doctor` is content, `init` writes the test file, and the tests run the contracts.
rm -f contracts.test.ts
out=$(npx holdsup init 2>&1) || { echo "WRONG: init: $out"; exit 1; }
[ -f contracts.test.ts ] || { echo "WRONG: init wrote no test file: $out"; exit 1; }
code=0; out=$(npx vitest run contracts.test.ts 2>&1) || code=$?
case $code-$out in 1-*BROKEN*) echo "ok: the test file that init wrote" ;; *) echo "WRONG: init's test file: $code $out"; exit 1 ;; esac
out=$(npx holdsup doctor 2>&1) || true
case $out in *Ready.*) echo "ok: doctor is content" ;; *) echo "WRONG: doctor: $out"; exit 1 ;; esac
rm contracts.test.ts

# Without the engine, the command must not find itself on PATH and start itself for ever.
rm -r node_modules/@holdsup
command -v timeout > /dev/null || timeout() { perl -e 'alarm shift; exec @ARGV' "$@"; }  # for macOS
code=0; out=$(timeout 20 npx holdsup check src 2>&1) || code=$?
case $code-$out in 3-*"engine was not found"*) echo "ok: the command without an engine" ;; *) echo "WRONG: the command without an engine: $code $out"; exit 1 ;; esac
