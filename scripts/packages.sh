#!/bin/sh
# Makes the packages for PyPI and npm that bring the engine along, in dist/. Nothing else has to be installed to use them.
# packages.sh NAME RUST_TARGET WHEEL_PLATFORM, such as: packages.sh linux-x64 x86_64-unknown-linux-musl manylinux_2_27_x86_64
set -eu
cd "$(dirname "$0")/.."
root=$PWD
name=$1 target=$2 platform=$3
case $target in *windows*) exe=.exe ;; *) exe= ;; esac
cargo build --release --locked -p cli --target "$target"
mkdir -p dist
work=$(mktemp -d "$root/dist/work.XXXXXX")
trap 'rm -rf "$work"' EXIT

engine() {
  mkdir -p "$1/bin"
  cp "target/$target/release/holdsup$exe" "$1/holdsup$exe"
  cp ".tools/bin/z3$exe" "$1/bin/z3$exe"
  [ -z "$exe" ] || cp .tools/bin/*.dll "$1/bin/"
  cp packaging/Z3-LICENSE.txt "$1/bin/Z3-LICENSE.txt"
  python3 scripts/licenses.py "$target" > "$1/bin/RUST-LICENSES.txt"
  # The other languages' own files, so that this one command checks them all. TypeScript's comes with its npm package.
  git ls-files --cached --others --exclude-standard -- frontends ':!frontends/typescript' > "$work/engine-files"
  tar -cf - -T "$work/engine-files" | tar -xf - -C "$1"
}

mkdir "$work/python"
git ls-files --cached --others --exclude-standard -- frontends/python > "$work/files"
tar -cf - -T "$work/files" | tar -xf - -C "$work/python" --strip-components=2
engine "$work/python/holdsup/_engine"
cp LICENSE "$work/python/"
uv build --quiet --wheel --out-dir "$work/wheel" "$work/python"
uvx --quiet wheel tags --remove --platform-tag "$platform" "$work"/wheel/*.whl
cp "$work"/wheel/*.whl dist/

# On npm the engine is a package of its own for each system. The library asks for all of them, and npm installs the one that fits.
engine "$work/npm"
version=$(node -p 'require("./frontends/typescript/package.json").version')
cpu=${name##*-}
case $name in macos-*) os=darwin ;; windows-*) os=win32 ;; *) os=${name%-*} ;; esac  # as Node names them
printf '{"name": "@holdsup/%s", "version": "%s", "description": "The engine of holdsup for %s", "license": "Apache-2.0 AND MIT", "repository": {"type": "git", "url": "git+https://github.com/derpx06/holdsup.git"}, "os": ["%s"], "cpu": ["%s"], "files": ["holdsup%s", "bin", "frontends"]}\n' \
  "$os-$cpu" "$version" "$os-$cpu" "$os" "$cpu" "$exe" > "$work/npm/package.json"
cp LICENSE "$work/npm/"
npm pack --silent --pack-destination dist "$work/npm"
mkdir "$work/typescript"
git ls-files --cached --others --exclude-standard -- frontends/typescript > "$work/files"
tar -cf - -T "$work/files" | tar -xf - -C "$work/typescript" --strip-components=2
cp LICENSE "$work/typescript/"
# Only here, because the repository's own lock file can't name packages that are made from it.
(cd "$work/typescript" && node -e '
  const fs = require("fs"), p = JSON.parse(fs.readFileSync("package.json"));
  const all = ["linux-x64", "linux-arm64", "darwin-x64", "darwin-arm64", "win32-x64", "win32-arm64"];
  p.optionalDependencies = Object.fromEntries(all.map((s) => ["@holdsup/" + s, p.version]));
  fs.writeFileSync("package.json", JSON.stringify(p, null, 2));')
npm pack --silent --pack-destination dist "$work/typescript"
ls -l dist/*.whl dist/*.tgz
