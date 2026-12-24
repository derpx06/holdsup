#!/bin/bash
# Runs the suites and the library test of languages in containers, so none of their tools has to be installed.
#
#   tests/containers.sh csharp kotlin      no names: all of them
#
# It needs Linux, Docker, and Rust with the target for musl: a static program runs in every image. The files that git knows or would add are
# copied first, so nothing is written into the tree, and changes in the meantime don't count. For each language it makes an image and removes it
# again, also the one it is made from if that wasn't there before. That is at most 5 GB of disk at a time, and 3 GB of memory.
# Making an image needs the network. The tests have none, except where a build tool downloads packages for them.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
debian=debian:trixie-slim
apt='export DEBIAN_FRONTEND=noninteractive; apt-get update -q; apt-get install -qy --no-install-recommends'
get='get() { curl -fsSL --retry 3 -o /tmp/file "$1"; }; mkdir -p /opt/tools; cd /opt/tools'

# Sets the image to start from, what to install, how to ask for the version, and the network of the tests.
language() {
  net=none
  case $1 in
    csharp) from=alpine:3.22 install='apk add --no-cache dotnet8-sdk dotnet9-sdk' version='dotnet --version' net=bridge ;;
    dart) from=dart:3.10 install=true version='dart --version' net=bridge ;;
    elixir) from=$debian install="$apt elixir erlang-dev" version='elixir --version | tail -n 1' ;;
    haskell) from=$debian install="$apt ghc cabal-install libghc-hspec-dev hspec-discover" version='ghc --version' net=bridge ;;
    julia) from=julia:1.12.3 install=true version='julia --version' ;;
    kotlin)
      from=$debian version='kotlinc -version 2>&1' net=bridge
      install="$apt ca-certificates curl unzip openjdk-21-jdk-headless maven; $get
        get https://github.com/JetBrains/kotlin/releases/download/v2.4.0/kotlin-compiler-2.4.0.zip; unzip -q /tmp/file
        get https://services.gradle.org/distributions/gradle-9.9.0-bin.zip; unzip -q /tmp/file; mv gradle-* gradle" ;;
    ocaml) from=$debian install="$apt gcc libc6-dev ocaml-nox ocaml-dune ocaml-findlib libalcotest-ocaml-dev" version='ocamlopt -version' ;;
    r) from=$debian install="$apt r-base-core r-cran-testthat r-cran-renv" version='Rscript --version' ;;
    scala)
      from=$debian version='scalac -version 2>&1' net=bridge
      install="$apt ca-certificates curl openjdk-21-jdk-headless; $get
        get https://github.com/scala/scala3/releases/download/3.7.4/scala3-3.7.4.tar.gz; tar xzf /tmp/file; mv scala3-* scala
        get https://github.com/sbt/sbt/releases/download/v1.11.7/sbt-1.11.7.tgz; tar xzf /tmp/file" ;;
    swift) from=swift:6.4-bookworm install=true version='swiftc --version 2>&1 | head -n 1' ;;
    zig)
      from=$debian version='zig version'
      install="$apt ca-certificates curl xz-utils; $get
        get https://ziglang.org/download/0.17.1/zig-$(uname -m)-linux-0.17.1.tar.xz; tar xJf /tmp/file; mv zig-* zig" ;;
    *) echo "there is no container for '$1'" >&2; exit 1 ;;
  esac
}

[ $# -gt 0 ] || set -- csharp dart elixir haskell julia kotlin ocaml r scala swift zig
for lang; do language "$lang"; done

mkdir -p "$root/.tools"
# The real path: the test program has that one in it.
work=$(cd "$(mktemp -d "$root/.tools/containers.XXXXXX")" && pwd -P)
name=holdsup-test-$$
pulled=
clean() {
  docker rm -f "$name" > /dev/null 2>&1 || true
  docker rmi "$name" > /dev/null 2>&1 || true
  if [ -n "$pulled" ]; then docker rmi "$pulled" > /dev/null || true; fi
  pulled=
}
# Some tools make folders that can't be written.
trap 'clean; chmod -R u+w "$work"; rm -rf "$work"' EXIT

mkdir "$work/tree" "$work/home" "$work/tmp"
(cd "$root" && git ls-files -z -co --exclude-standard | tar c --null --ignore-failed-read -T -) | tar x -C "$work/tree"
target=$(uname -m)-unknown-linux-musl
# Never one from outside: cargo would take the test program of another copy from there, which has the path of that copy in it.
export CARGO_TARGET_DIR="$work/target" TMPDIR="$work/tmp"
cd "$work/tree"
cargo build --release --locked --target "$target" -p cli
suites=$(cargo test --release --locked --target "$target" -p cli --test suites --no-run 2>&1 | sed -n 's/^ *Executable .*(\(.*\))$/\1/p')
suites=$(cd "$(dirname "$suites")" && pwd)/$(basename "$suites")
# Java and others want the user to have a name.
printf 'root:x:0:0::/root:/bin/sh\nuser:x:%s:%s::%s:/bin/sh\n' "$(id -u)" "$(id -g)" "$work/home" > "$work/passwd"

run() {
  docker run --rm --init --name "$name" --network "$net" --memory 3g --cpus 3 --user "$(id -u):$(id -g)" -v "$work:$work" \
    -v "$work/passwd:/etc/passwd:ro" -w "$work/tree" -e HOME="$work/home" -e TMPDIR="$work/tmp" -e LANG=C.UTF-8 -e HOLDSUP_HOME="$work/tree" \
    -e HOLDSUP_BIN="$CARGO_TARGET_DIR/$target/release/holdsup" -e HOLDSUP_LANG="$lang" -e HOLDSUP_EXPECT="$lang" --entrypoint sh "$name" \
    -c "PATH=/opt/tools/kotlinc/bin:/opt/tools/gradle/bin:/opt/tools/scala/bin:/opt/tools/sbt/bin:/opt/tools/zig:\$PATH; $1"
}

failed=0
table=
for lang; do
  language "$lang"
  echo "== $lang"
  docker image inspect "$from" > /dev/null 2>&1 || { docker pull -q "$from"; pulled=$from; }
  docker run --name "$name" --entrypoint sh "$from" -ec "$install" > "$work/log" 2>&1 || { tail -n 30 "$work/log"; exit 1; }
  docker commit "$name" "$name" > /dev/null
  docker rm "$name" > /dev/null
  line="$lang | $(run "$version" | tr -d '\r')"
  for part in "$suites --nocapture suites" "sh tests/$lang/library/run.sh"; do
    code=0
    run "$part" 2>&1 | tee "$work/log" || code=$?
    case $part in
      sh*) line="$line | library: $(grep -c '^ok: ' "$work/log" || true) checks" ;;
      *) line="$line | suites: $(sed -n 's/ rules checked$//p' "$work/log") rules" ;;
    esac
    [ $code = 0 ] || { line="$line, FAILED with $code"; failed=1; }
  done
  table="$table$line
"
  clean
done
printf '\n%s' "$table"
exit $failed
