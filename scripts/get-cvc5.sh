#!/bin/sh
# Downloads the second solver, for `holdsup check --two-solvers`, to .tools/bin/cvc5, and checks it.
set -eu
cd "$(dirname "$0")/.."
version=1.5.0 exe=
case $(uname -s)-$(uname -m) in
  Linux-x86_64) file=Linux-x86_64 sum=1627d6a1debbb64d1f7ae3659233d8e14e1ac53db22c1f4e5663da8972ddd6a6 ;;
  Linux-aarch64) file=Linux-arm64 sum=c45433d352b5ca1af8ccbccd222cc2e2fa4e7b0d83a7a86372e02e2d49883f7e ;;
  Darwin-arm64) file=macOS-arm64 sum=6958a0816f2dffda05ba1fa576e4614fceeaf58651132c5e5100860f304694de ;;
  Darwin-x86_64) file=macOS-x86_64 sum=5eafe31654d60024bc8c125241a21ed815acffcf996cbadb894530773e9637c1 ;;
  # Git Bash
  MINGW*-x86_64 | MSYS*-x86_64) file=Win64-x86_64 exe=.exe sum=0a7a62acbe96f09834ff1b537594a7d459ad96db0cd722eaf85456515ad80043 ;;
  MINGW*-aarch64 | MSYS*-aarch64) file=Win64-arm64 exe=.exe sum=ecb6ba6cb7b7081ed19029793eb8f08e7d74874f2fbfe51ce06fa224c2551cab ;;
  *) echo "there is no second solver for this system here. Put cvc5 $version on your PATH" >&2; exit 1 ;;
esac
to=${1:-.tools/bin}
mkdir -p "$to"
zip=$to/cvc5.zip
fetch() {
  curl --fail --silent --show-error --location --proto '=https' --retry 5 --retry-all-errors --continue-at - --output "$1" "$2"
}
# Goes on where a broken download stopped. A file that is already complete makes that an error, which the checksum settles.
fetch "$zip" "https://github.com/cvc5/cvc5/releases/download/cvc5-$version/cvc5-$file-static.zip" || true
if command -v sha256sum >/dev/null; then got=$(sha256sum "$zip"); else got=$(shasum -a 256 "$zip"); fi
[ "${got%% *}" = "$sum" ] || { echo "the download is not complete, or not the file we expect. Try again, and delete $zip if that does not help" >&2; exit 1; }
unzip -p "$zip" "cvc5-$file-static/bin/cvc5$exe" > "$to/cvc5$exe"
chmod +x "$to/cvc5$exe"
rm "$zip"
"$to/cvc5$exe" --version | head -1
