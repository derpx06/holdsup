#!/bin/sh
# Makes dist/holdsup-VERSION-NAME.tar.gz: one folder that runs from anywhere. bundle.sh [NAME] [RUST TARGET]
# Windows 10 and newer can unpack that, too. There, run this in Git Bash.
set -eu
cd "$(dirname "$0")/.."
root=$PWD
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
target=${2:-$(rustc -vV | sed -n 's/^host: //p')}
name=holdsup-$version-${1:-$target}
out=$root/dist/$name
[ ! -e "$out" ] || { echo "$out is already there. Move it away first" >&2; exit 1; }

cargo build --release --locked -p cli --target "$target"
mkdir -p "$out/bin" "$out/licenses"
case $target in *windows*) exe=.exe ;; *) exe= ;; esac
cp "target/$target/release/holdsup$exe" "$out/holdsup$exe"
cp ".tools/bin/z3$exe" "$out/bin/z3$exe"
[ -z "$exe" ] || cp .tools/bin/*.dll "$out/bin/"
cp LICENSE README.md "$out/"
cp packaging/Z3-LICENSE.txt "$out/licenses/Z3.txt"
python3 scripts/licenses.py "$target" > "$out/licenses/Rust.txt"
# Only what belongs to the project: no installed packages, build results or caches.
git ls-files --cached --others --exclude-standard -- frontends examples docs integrations ':!docs/SPEC.md' > "$out/files"
tar -cf - -T "$out/files" | tar -xf - -C "$out"
rm "$out/files"
(cd "$out/frontends/typescript" && npm ci --omit=dev --omit=peer --ignore-scripts --no-audit --no-fund --silent)
tar -C dist -czf "dist/$name.tar.gz" "$name"
if command -v sha256sum >/dev/null; then sum="sha256sum"; else sum="shasum -a 256"; fi
(cd dist && $sum "$name.tar.gz" > "$name.tar.gz.sha256")
echo "dist/$name.tar.gz"
