#!/bin/sh
# Uses the Rust crate as a project would, with `cargo test`, and checks what passes and what doesn't.
set -eu
root=$(cd "$(dirname "$0")/../../.." && pwd)
for t in cargo cargo-kani; do command -v $t >/dev/null || { echo "$t is not installed" >&2; exit 77; }; done
HOLDSUP_BIN=${HOLDSUP_BIN:-$root/target/release/holdsup}; export HOLDSUP_BIN
dir=$(mktemp -d "${TMPDIR:-/tmp}/holdsup rust.XXXXXX")
trap 'rm -rf "$dir" "$dir link"' EXIT
cd "$dir"
# One test below takes away Cargo's notes in there.
CARGO_TARGET_DIR=$dir/target; export CARGO_TARGET_DIR
mkdir src tests
cat > Cargo.toml <<TOML
[package]
name = "shop"
version = "0.1.0"
edition = "2021"

[dependencies]
holdsup = { path = "$root/frontends/rust", optional = true }

[dev-dependencies]
holdsup = { path = "$root/frontends/rust" }

[features]
fast = []
slow = []

[workspace]
TOML

# project CODE ACCEPT: `off` returns CODE, and its only rule is that this is not negative.
project() {
  printf 'pub fn off(price: i32, cut: i32) -> i32 { %s }\n\n#[cfg(feature = "holdsup")]\nmod shop_proof;\n' "$1" > src/lib.rs
  cat > src/shop_proof.rs <<'RUST'
use super::*;
use holdsup::contract;

contract!(off, {
    inputs: { price: 0..=1_000_000, cut: 0..=1_000_000 },
    ensures: |result| { "never negative": result >= 0 },
});
RUST
  printf '#[test]\nfn contracts() { holdsup::check("src", &[%s]); }\n' "$2" > tests/contracts.rs
}
# expect NAME pass|fail TEXT: runs `cargo $before test $options` and looks for TEXT in what it prints.
before= options=
expect() {
  # shellcheck disable=SC2086
  if out=$(cargo $before test --offline $options -- --nocapture 2>&1); then got=pass; else got=fail; fi
  case $got-$out in
    "$2-"*"$3"*) echo "ok: $1" ;;
    *) echo "WRONG: $1: $got, but expected $2 with '$3'"; echo "$out"; exit 1 ;;
  esac
}

project '(price - cut).max(0)' ''
expect "a proven contract passes" pass 'ok src/shop_proof.rs#off/never-negative'
project 'price - cut' ''
expect "a broken rule fails with the input" fail 'BROKEN: off(price: 0, cut: 1) returned -1'
project 'price - cut' 'holdsup::Accept::Unknown, holdsup::Accept::Bounded'
expect "a broken rule can't be accepted" fail 'BROKEN: off('
project '((price - cut).max(0) as f64 % 1e9) as i32' ''
expect "what can't be decided fails" fail 'UNKNOWN: '
project '((price - cut).max(0) as f64 % 1e9) as i32' 'holdsup::Accept::Unknown'
expect "unless it is accepted" pass 'UNKNOWN: '

# The proof has to be about the code that the tests are built with. One input in a million shows the difference.
rare() { project "if cfg!($1) && price * 3 + 5 == 2_962_967 { -1 } else { (price - cut).max(0) }" ''; }
rare 'feature = "fast"'
expect "without the feature it is proven" pass 'ok src/shop_proof.rs#off/never-negative'
options='--features fast'
expect "with the feature it is broken" fail 'BROKEN: off(price: 987654'
options='--features slow'
expect "another feature changes nothing" pass 'with the features slow'
options=
rare fast
triple=$(rustc -vV | sed -n 's/^host: //p')
(export RUSTFLAGS='--cfg fast'; expect "other flags for the compiler are noticed" fail 'may not be the code that was checked') || exit 1
export "CARGO_TARGET_$(echo "$triple" | tr 'a-z-' 'A-Z_')_RUSTFLAGS=--cfg fast"
expect "also the ones for one platform" fail 'may not be the code that was checked'
unset "CARGO_TARGET_$(echo "$triple" | tr 'a-z-' 'A-Z_')_RUSTFLAGS"
before='--config build.rustflags=["--cfg","fast"]'
expect "also on Cargo's command line" fail 'may not be the code that was checked'
# Where only `ps` shows that command, one that says something else is not believed.
mkdir fake
lie() { printf '#!/bin/sh\ncase "$*" in *args=*) echo %s ;; *) exec "%s" "$@" ;; esac\n' "'$1'" "$(command -v ps)" > fake/ps; chmod 755 fake/ps; }
case $(uname) in
  Linux) unseen='may not be the code that was checked'; given='in the build of these tests' ;;
  # There, only the variables of the tests can be read. They have those from Cargo's settings too, so the code is run and proven with them.
  *) unseen="can't see how these tests were built"; given='BROKEN: off(price: 987654' ;;
esac
for l in 'cargo test' 'cargo --config build.rustflags=["--cfg","slow"] test' 'cargo test --release' 'cargo test --features fast' 'cargo test --target-dir no such' 'sh'; do
  lie "$l"
  (export PATH="$dir/fake:$PATH"; expect "whatever \`ps\` says ($l)" fail "$unseen") || exit 1
done
before=
lie 'cargo --config build.rustflags=["--cfg","fast"] test'
(export PATH="$dir/fake:$PATH"; expect "and flags that weren't used don't count" pass 'ok src/shop_proof.rs#off/never-negative') || exit 1
rm -r ./fake
test ! -e no || { echo "WRONG: Cargo made a folder of half a name"; exit 1; }
sed 's/^fn contracts.*/fn contracts() { for n in [".fingerprint", "fingerprint"] { let d = std::env::current_exe().unwrap().parent().unwrap().with_file_name(n); let _ = std::fs::rename(\&d, d.with_file_name("hidden")); } holdsup::check("src", \&[]); }/' tests/contracts.rs > t && mv ./t tests/contracts.rs
expect "a build that can't be seen is refused" fail "can't see how these tests were built"
# As if a new Cargo wrote them in another way. It doesn't need these itself.
project '(price - cut).max(0)' ''
cargo test --offline --no-run 2>/dev/null
find target -path '*fingerprint*' -name '*.json' -exec rm {} +
expect "notes of Cargo that holdsup doesn't know are refused" fail "can't read the notes of this Cargo (\`$(cargo --version)\`)"
rm -r ./target

# Cargo has more ways to build a test. Each case has code that is only wrong there.
other='in the build of these tests'
rare 'not(debug_assertions)'
options=--release
expect "a release build of the tests is noticed" fail "$other"
options= before='--config profile.dev.debug-assertions=false'
expect "also a profile on the command line" fail "$other"
before=
printf '[profile.quick]\ninherits = "dev"\ndebug-assertions = false\n' >> Cargo.toml
options='--profile quick'
expect "also a profile of your own" fail "$other"
options=--release
project '(price - cut).max(0)' ''
expect "ordinary code is proven for a release build too" pass 'ok src/shop_proof.rs#off/never-negative'
options=
ours='price * 3 + 5 == 2_962_967'
project "if option_env!(\"SHOP_FAST\").is_some() && $ours { -1 } else { (price - cut).max(0) }" ''
expect "without the variable it is proven" pass 'ok src/shop_proof.rs#off/never-negative'
(export SHOP_FAST=1; expect "the code gets your variables" fail 'BROKEN: off(price: 987654') || exit 1
mkdir .cargo
printf '[env]\nSHOP_FAST = "1"\n' > .cargo/config.toml
expect "also the ones from Cargo's settings" fail 'BROKEN: off(price: 987654'
rm ./.cargo/config.toml

project '(price - cut).max(0)' ''
options=--all-features
expect "all features at once work too" pass 'ok src/shop_proof.rs#off/never-negative'
options=
printf '#!/bin/sh\nexec "$@"\n' > wrap && chmod 755 wrap
(export RUSTC_WRAPPER="$dir/wrap"; expect "a program around the compiler is named" pass 'these do nothing but call the compiler') || exit 1
rm ./wrap
program=$(cargo test --offline --no-run --message-format json 2>/dev/null | sed -n 's/.*"name":"contracts".*"executable":"\([^"]*\)".*/\1/p')
test -x "$program"
if out=$(env -u CARGO_MANIFEST_DIR "$program" 2>&1); then echo "WRONG: without Cargo, nobody knows how the program was built"; exit 1; fi
case $out in *"Run them with \`cargo test\`"*) echo "ok: a program without Cargo is refused" ;; *) echo "WRONG: $out"; exit 1 ;; esac
if out=$(CARGO_MANIFEST_DIR=$dir "$program" --nocapture 2>&1); then echo "ok: another program can start the tests"; else echo "WRONG: $out"; exit 1; fi
# As `cargo nextest run --release` does it.
rare 'not(debug_assertions)'
program=$(cargo test --release --offline --no-run --message-format json 2>/dev/null | sed -n 's/.*"name":"contracts".*"executable":"\([^"]*\)".*/\1/p')
if out=$(CARGO_MANIFEST_DIR=$dir "$program" --nocapture 2>&1); then echo "WRONG: $out"; exit 1; fi
case $out in *"$other"*) echo "ok: and the build that it started counts" ;; *) echo "WRONG: $out"; exit 1 ;; esac

mkdir -p side/src
printf '[package]\nname = "side"\nversion = "0.1.0"\nedition = "2021"\n[features]\nfast = []\n' > side/Cargo.toml
printf 'pub fn off(price: i32, cut: i32) -> i32 { if cfg!(feature = "fast") && %s { -1 } else { (price - cut).max(0) } }\npub fn plain(price: i32, cut: i32) -> i32 { (price - cut).max(0) }\n' "$ours" > side/src/lib.rs
sed 's/^\[dependencies\]/&\
side = { path = "side" }/; s/^\[dev-dependencies\]/&\
side = { path = "side", features = ["fast"] }/' Cargo.toml > t && mv ./t Cargo.toml
project 'side::off(price, cut)' ''
expect "a feature that only tests switch on in another crate is noticed" fail "$other"
project 'side::plain(price, cut)' ''
expect "but only where it matters" pass 'ok src/shop_proof.rs#off/never-negative'

# Nothing in the code that calls it shows these.
cp side/src/lib.rs lib.side
printf 'mod exact { pub fn off(price: i32, cut: i32) -> i32 { (price - cut).max(0) } }\nmod quick { pub fn off(price: i32, cut: i32) -> i32 { if %s { -1 } else { (price - cut).max(0) } } }\n#[cfg(not(feature = "fast"))] pub use exact::off;\n#[cfg(feature = "fast")] pub use quick::off;\n' "$ours" > side/src/lib.rs
project 'side::off(price, cut)' ''
expect "a name that stands for another function in the tests is noticed" fail "$other"
printf 'pub const fn least() -> i32 { if cfg!(feature = "fast") { -1 } else { 0 } }\npub const LEAST: i32 = least();\n' > side/src/lib.rs
project '(price - cut).max(side::LEAST)' ''
expect "also a function that only runs while the code is compiled" fail "$other"
# The feature brings another crate along, as in `tokio`.
mkdir -p extra/src
printf '[package]\nname = "extra"\nversion = "0.1.0"\nedition = "2021"\n' > extra/Cargo.toml
printf 'pub fn off(price: i32, cut: i32) -> i32 { if %s { -1 } else { (price - cut).max(0) } }\n' "$ours" > extra/src/lib.rs
cp side/Cargo.toml toml.side
sed 's/^fast = .*/fast = ["dep:extra"]/' toml.side > side/Cargo.toml
printf '[dependencies]\nextra = { path = "../extra", optional = true }\n' >> side/Cargo.toml
printf '#[cfg(not(feature = "fast"))]\npub fn off(price: i32, cut: i32) -> i32 { (price - cut).max(0) }\n#[cfg(feature = "fast")]\npub use extra::off;\npub fn plain(price: i32, cut: i32) -> i32 { (price - cut).max(0) }\n' > side/src/lib.rs
project 'side::off(price, cut)' ''
expect "a function from a crate that only the tests need is noticed" fail "is other code $other"
project 'side::plain(price, cut)' ''
expect "and the others are still fine" pass 'ok src/shop_proof.rs#off/never-negative'
mv ./toml.side side/Cargo.toml
mv ./lib.side side/src/lib.rs && touch side/src/lib.rs

# Only the order is another one.
swapped() { printf '#[cfg(not(%s))]\nfn order(a: i32, b: i32) -> i32 { a - b }\n#[cfg(%s)]\nfn order(a: i32, b: i32) -> i32 { b - a }\n' "$1" "$1" >> src/lib.rs; }
project 'if cut > price { 0 } else { order(price, cut) }' ''
swapped 'not(debug_assertions)'
options=--release
expect "swapped operands are noticed" fail "$other"
options=

# Cargo goes by the date of a file, and these are old ones.
project '(price - cut).max(0)' ''
printf 'pub const TEXT: &str = include_str!("text.txt");\n' >> src/lib.rs
echo one > src/text.txt
expect "the usual build" pass 'ok src/shop_proof.rs#off/never-negative'
cp src/lib.rs lib.good
chmod 600 src/lib.rs src/text.txt
expect "other rights for a file change nothing" pass 'ok src/shop_proof.rs#off/never-negative'
echo > src/notes.txt
expect "nor does a new file next to it" pass 'ok src/shop_proof.rs#off/never-negative'
cp src/lib.rs t && mv ./t src/lib.rs
expect "nor does the same text again" pass 'ok src/shop_proof.rs#off/never-negative'
sed 's/(price - cut).max(0)/(price - cut).max(-1)/' lib.good > lib.bad
touch -t 202001010000 lib.good lib.bad
expect "the bad code isn't in use yet" pass 'ok src/shop_proof.rs#off/never-negative'
mv ./lib.bad src/lib.rs
expect "a file with an old date is noticed" fail 'built from another version of'
touch src/lib.rs
expect "and is fine after a touch" fail 'BROKEN: off('
mv ./lib.good src/lib.rs
expect "also if the tests have the bad code" fail 'built from another version of'
touch src/lib.rs
expect "which goes away too" pass 'ok src/shop_proof.rs#off/never-negative'
echo two > t && touch -t 202001010000 t && mv ./t src/text.txt
expect "also a file that isn't code" fail 'built from another version of'
touch src/text.txt
expect "until it is built again" pass 'ok src/shop_proof.rs#off/never-negative'

# The same two files in another order, and a link that leads somewhere else.
printf 'mod summer;\nmod winter;\npub fn off(price: i32, cut: i32) -> i32 { summer::off(price, cut) }\npub fn later(price: i32, cut: i32) -> i32 { winter::off(price, cut) }\n#[cfg(feature = "holdsup")]\nmod shop_proof;\n' > src/lib.rs
printf 'pub fn off(price: i32, cut: i32) -> i32 { (price - cut).max(0) }\n' > src/summer.rs
printf 'pub fn off(price: i32, cut: i32) -> i32 { price - cut }\n' > src/winter.rs
cargo test --offline --no-run 2>/dev/null
expect "both files are there" pass 'ok src/shop_proof.rs#off/never-negative'
mv ./src/summer.rs t && mv ./src/winter.rs src/summer.rs && mv ./t src/winter.rs
touch src/lib.rs && cargo test --offline --no-run 2>/dev/null
mv ./src/summer.rs t && mv ./src/winter.rs src/summer.rs && mv ./t src/winter.rs
expect "two files that changed their names are noticed" fail 'built from another version of'
rm ./src/summer.rs ./src/winter.rs
for v in 1 2; do mkdir -p "versions/$v/src"; printf '[package]\nname = "linked"\nversion = "0.1.0"\nedition = "2021"\n' > "versions/$v/Cargo.toml"; done
printf 'pub fn off(price: i32, cut: i32) -> i32 { price - cut }\n' > versions/1/src/lib.rs
printf 'pub fn off(price: i32, cut: i32) -> i32 { (price - cut).max(0) }\n' > versions/2/src/lib.rs
ln -s versions/1 linked
sed 's/^side = { path = "side" }/&\
linked = { path = "linked" }/' Cargo.toml > t && mv ./t Cargo.toml
project 'linked::off(price, cut)' ''
expect "a crate behind a link is read" fail 'BROKEN: off('
rm ./linked && ln -s versions/2 linked
expect "a link to another version is noticed" fail 'built from another version of'
touch linked/src/lib.rs

# A macro reads a file and doesn't tell Cargo.
mkdir -p given/src
printf '[package]\nname = "given"\nversion = "0.1.0"\nedition = "2021"\n[lib]\nproc-macro = true\n' > given/Cargo.toml
cat > given/src/lib.rs <<'RUST'
#[proc_macro]
pub fn least(_: proc_macro::TokenStream) -> proc_macro::TokenStream {
    std::fs::read_to_string(std::env::var("CARGO_MANIFEST_DIR").unwrap() + "/least.txt").unwrap().trim().parse().unwrap()
}
RUST
sed 's/^side = { path = "side" }/&\
given = { path = "given" }/' Cargo.toml > t && mv ./t Cargo.toml
project '(price - cut).max(given::least!())' ''
echo 0 > least.txt
expect "a macro that reads a file works" pass 'ok src/shop_proof.rs#off/never-negative'
echo -1 > least.txt
expect "until the file changes" fail 'a macro in `shop` reads a file'
touch src/lib.rs
expect "and again after a touch" fail 'BROKEN: off('
touch src/lib.rs && cargo test --offline --no-run 2>/dev/null
echo 0 > least.txt
expect "also if nobody saw the tests before" fail 'a macro in `shop` reads a file'
sed '/^linked = /d; /^given = /d' Cargo.toml > t && mv ./t Cargo.toml

# Unit tests have code of their own.
project '(price - cut).max(MIN)' ''
printf '#[cfg(not(test))]\nconst MIN: i32 = 0;\n#[cfg(test)]\nconst MIN: i32 = -5;\n#[cfg(test)]\n#[test]\nfn inside() { holdsup::check("src", &[]); }\n' >> src/lib.rs
expect "a unit test says that it is about the other build" pass 'without `cfg(test)`'

# The same project behind a link.
project "if option_env!(\"SHOP_FAST\").is_some() && $ours { -1 } else { (price - cut).max(0) }" ''
ln -s "$dir" "$dir link"
cd "$dir link"
before='--config env.SHOP_FAST="1"'
expect "a project behind a link is compared as well" fail "$given"
before=
cd "$dir"
rm "$dir link"

# Every contract that is compiled into the tests needs a result.
project '(price - cut).max(0)' ''
mkdir src/part shared
sed 's/contract!(off/contract!(again = off/' src/shop_proof.rs > src/part/part_proof.rs
printf '#[cfg(feature = "holdsup")]\n#[path = "part/part_proof.rs"]\nmod part_proof;\n' >> src/lib.rs
sed 's|check("src"|check("src/part"|' tests/contracts.rs > t && mv ./t tests/contracts.rs
expect "a contract outside of the folder is noticed" fail 'outside of the folder'
sed 's|check("src/part"|check("src"|' tests/contracts.rs > t && mv ./t tests/contracts.rs
mv ./src/part/part_proof.rs shared/part_proof.rs
rmdir ./src/part && ln -s ../shared src/part
expect "a folder behind a link is read" pass 'part_proof.rs#again/never-negative'
sed 's/result >= 0/result > 0/' shared/part_proof.rs > t && mv ./t shared/part_proof.rs
expect "and its rules count" fail 'BROKEN: again('
rm ./src/part ./shared/part_proof.rs
project '(price - cut).max(0)' ''
printf '\nuse shop::off;\n' | cat - src/shop_proof.rs | sed 's/^use super.*//' > tests/tax_proof.rs
expect "a contract in the tests themselves is noticed" fail 'tests/tax_proof.rs:'
rm ./tests/tax_proof.rs
cp src/shop_proof.rs src/taxes.rs
expect "a contract in a file with another name is noticed" fail 'src/taxes.rs'
rm ./src/taxes.rs

project '(price - cut).max(0)' ''
printf '#[cfg(any())]\ncontract!(other = off, { inputs: { price: 0..=9, cut: 0..=9 }, ensures: |r| { "zero": r == 0 } });\n' >> src/shop_proof.rs
expect "a contract that isn't compiled is noticed" fail 'is not compiled'

project '(price - cut).max(0)' ''
(export HOLDSUP_BIN=/nowhere/holdsup; expect "a missing engine fails" fail "engine was not found") || exit 1
# Macs have it in another folder than Linux.
(HOLDSUP_BIN=$(ls /usr/bin/false /bin/false 2>/dev/null | head -1); export HOLDSUP_BIN; expect "an engine that says nothing fails" fail "stopped without a result") || exit 1
sed 's/ensures: |result|/ensures: result/' src/shop_proof.rs > t && mv ./t src/shop_proof.rs
expect "a contract that is written wrongly fails" fail 'src/shop_proof.rs:'
rm ./src/shop_proof.rs
printf 'pub fn off() {}\n' > src/lib.rs
expect "no contracts at all fails" fail 'there are no proof files in'
