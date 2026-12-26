#!/bin/sh
# Downloads the exact solver that holdsup is tested with to .tools/bin/z3, and checks it.
set -eu
cd "$(dirname "$0")/.."
version=5.5.0 exe=
if ls /lib/ld-musl-* >/dev/null 2>&1 && ! ls /lib*/ld-linux-* >/dev/null 2>&1; then
  echo "Z3's own builds need glibc. Here, install the system's package (Alpine: apk add z3) and set HOLDSUP_Z3=$(command -v z3 || echo /usr/bin/z3)" >&2
  exit 1
fi
# From the Python packages in Z3's own release: that Linux build runs on older systems than the plain archive.
case $(uname -s)-$(uname -m) in
  Linux-x86_64) file=manylinux_2_27_x86_64 sum=fd14a8733748c4e5a6f8aa458ab592753436c97ee0900a17bcfd6f618bc7d060 ;;
  Linux-aarch64) file=manylinux_2_38_aarch64 sum=c5b8e9128dc835a341ab603541e8439af2c8643ee90900f77dc37e8edd6442f4 ;;
  Darwin-arm64) file=macosx_13_0_arm64 sum=e891d3a0e31f5899d3beed8345b4565787cb59d9e2bb205ec86a776674096e89 ;;
  Darwin-x86_64) file=macosx_13_0_x86_64 sum=a48f023c77cbd15a9b1a91289e72a4cf186670478a06434e1bc77c98c76b2374 ;;
  # Git Bash
  MINGW*-x86_64 | MSYS*-x86_64) file=win_amd64 exe=.exe sum=da263914d924fae7893d4c85a6fcecfe5fd114a6db44919d38ed7b7ff7efef5c ;;
  MINGW*-aarch64 | MSYS*-aarch64) file=win_arm64 exe=.exe sum=bbd26dcdadf3e40f234fa51680298602831746741edb5346a55b6ee898d2834a ;;
  *) echo "there is no solver for this system here. Put Z3 $version on your PATH" >&2; exit 1 ;;
esac
to=${1:-.tools/bin}
mkdir -p "$to"
wheel=$to/z3.zip
fetch() {
  curl --fail --silent --show-error --location --proto '=https' --retry 5 --retry-all-errors --continue-at - --output "$1" "$2"
}
# Goes on where a broken download stopped. A file that is already complete makes that an error, which the checksum settles.
fetch "$wheel" "https://github.com/Z3Prover/z3/releases/download/z3-$version/z3_solver-$version.0-py3-none-$file.whl" || true
if command -v sha256sum >/dev/null; then got=$(sha256sum "$wheel"); else got=$(shasum -a 256 "$wheel"); fi
[ "${got%% *}" = "$sum" ] || { echo "the download is not complete, or not the file we expect. Try again, and delete $wheel if that does not help" >&2; exit 1; }
# Git Bash doesn't always have unzip, but Windows has a tar that reads such files.
unpack() {
  if command -v unzip >/dev/null; then unzip -p "$wheel" "$1"; else "${SYSTEMROOT:?unzip is not installed}/System32/tar.exe" -xOf "$wheel" "$1"; fi
}
unpack "z3_solver-$version.0.data/data/bin/z3$exe" > "$to/z3$exe"
chmod +x "$to/z3$exe"
# Windows doesn't have these of its own. Z3 brings them along for its Python package.
if [ -n "$exe" ]; then
  for dll in msvcp140 vcruntime140; do unpack "z3/lib/$dll.dll" > "$to/$dll.dll"; done
  # Not every processor has these.
  for dll in vcruntime140_1 vcruntime140_threads; do unpack "z3/lib/$dll.dll" > "$to/$dll.dll" 2>/dev/null || rm -f "$to/$dll.dll"; done
fi
rm "$wheel"
"$to/z3$exe" --version
