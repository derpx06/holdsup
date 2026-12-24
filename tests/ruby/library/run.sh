#!/bin/sh
# Builds the gem, installs it, and uses it in a project with Minitest and with RSpec.
set -eu
lang=ruby
here=$(cd "$(dirname "$0")" && pwd)
. "$here/../../library.sh"
need ruby gem rake rspec

(cd "$root/frontends/ruby" && gem build --quiet holdsup.gemspec -o "$dir/holdsup.gem")
gem install --local --no-document --quiet --install-dir "$dir/gems" "$dir/holdsup.gem"
GEM_PATH=$dir/gems$sep$(ruby -e 'print Gem.path.join(File::PATH_SEPARATOR)')
export GEM_PATH
cp -r "$here/project/." "$dir/project"

all() {
  cases "$1" "BROKEN: discounted(price: 0, off: 1) returned -1" "bad/shop_proof.rb"
  # With every rule fine: proof files that were left out, and what the engine says about those that it didn't check.
  fake left '{"schema": 1, "errors": [], "left_out": 2, "results": [{"id": "a#b/x", "ok": true, "message": "fine"}]}'
  expect "proof files that were left out fail" fail "holdsup left out 2 proof files" PROOFS=good HOLDSUP_BIN="$dir/left$exe"
  if [ -z "$exe" ]; then
    rm -rf "$dir/outside"
    mkdir "$dir/outside" "$dir/project/links"
    cp "$dir/project/good/"* "$dir/project/links/"
    for f in "$dir/project/good/"*roof*; do cp "$f" "$dir/outside/"; done
    ln -s "$dir/outside" "$dir/project/links/linked"
    expect "a proof file that is not checked is named" pass "is not checked, because that is a link out of the project" PROOFS=links
  fi
  expect "tested is not proven" fail "TESTED: " PROOFS=good ACCEPT=
  expect "the engine uses the same Ruby" fail "HOLDSUP_RUBY=$(ruby -e 'print RbConfig.ruby')" PROOFS=good HOLDSUP_BIN="$dir/env$exe"
  cp "$dir/project/broken/shop.rb" "$dir/project/good/shop.rb"
  expect "changed code is checked again" fail "BROKEN: " PROOFS=good
}
fake env ""

tests() { rake test; }
all "3 runs, 3 assertions, 0 failures, 0 errors, 0 skips"
rm -rf "$dir/project"
mkdir "$dir/project" "$dir/project/empty"
cp -r "$here/project/." "$dir/project"
tests() { rspec; }
all "3 examples, 0 failures"

# Calls that define tests which nothing runs.
cp "$here/project/good/shop.rb" "$dir/project/good/shop.rb"
printf '#!/bin/sh\necho too deep >&2\nkill -ABRT $$\n' > "$dir/dies"
chmod +x "$dir/dies"
plain() {
  place=$1
  printf '%s\n' "$2" > "$dir/project/plain.rb"
  expect "$place: every rule passes" pass "0 failures" PROOFS=good
  expect "$place: a broken rule fails" fail "BROKEN: discounted(price: 0, off: 1) returned -1" PROOFS=broken
  [ -n "$exe" ] || expect "$place: an engine that crashes fails" fail "holdsup stopped without a result: too deep" PROOFS=good HOLDSUP_BIN="$dir/dies"
}
call='check_contracts(ENV.fetch("PROOFS"))'
other='require "minitest/autorun"; require "holdsup/testing"; class OtherTest < Minitest::Test; def test_other = assert(true); end'
tests() { ruby plain.rb; }
plain "in a class that is no test" "$other; class Contracts; extend Holdsup::Testing; $call; end"
plain "in a module that nobody includes" "$other; module Contracts; extend Holdsup::Testing; $call; end"
plain "inside a test" "$other; class ContractsTest < Minitest::Test; extend Holdsup::Testing; def test_contracts = assert(self.class.$call); end"
plain "in setup" "$other; class ContractsTest < Minitest::Test; extend Holdsup::Testing; def setup = self.class.$call; def test_other = assert(true); end"
printf '%s\n' "$other; class ContractsTest < Minitest::Test; extend Holdsup::Testing; def test_contracts; t = Thread.new { self.class.$call }; sleep 0.1 while t.alive?; end; end" > "$dir/project/plain.rb"
expect "a thread that nobody waits for says what is broken" pass "BROKEN: discounted(price: 0, off: 1) returned -1" PROOFS=broken
other='require "holdsup/testing"; RSpec.describe("other") { it("passes") {} }'
tests() { rspec plain.rb; }
plain "inside an example" "$other; RSpec.describe('contracts') { extend Holdsup::Testing; it('pass') { self.class.$call } }"
plain "in before(:all)" "$other; RSpec.describe('contracts') { extend Holdsup::Testing; before(:all) { self.class.$call }; it('pass') {} }"
plain "in after(:all)" "$other; RSpec.describe('contracts') { extend Holdsup::Testing; after(:all) { self.class.$call }; it('pass') {} }"

. "$here/../../kotlin/library/windows.sh"
cat > "$dir/project/engine.rb" <<'END'
require "holdsup/testing"
ENV["WINDOWS"].each_line(chomp: true) do |line|
  puts "engine: #{begin Holdsup::Testing.windows_engine(*line.split("|", 2)) rescue $!.message end}"
end
END
tests() { windows ruby engine.rb; }
expect "on Windows, only holdsup.exe would be started" pass "" PROOFS=good
