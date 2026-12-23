#!/bin/sh
# Builds the gem, installs it, and uses it in a project with Minitest and with RSpec.
set -eu
lang=ruby
here=$(cd "$(dirname "$0")" && pwd)
. "$here/../../library.sh"
need ruby gem rake rspec

(cd "$root/frontends/ruby" && gem build --quiet holdsup.gemspec -o "$dir/holdsup.gem")
gem install --local --no-document --quiet --install-dir "$dir/gems" "$dir/holdsup.gem"
GEM_PATH=$dir/gems:$(ruby -e 'puts Gem.path.join(":")')
export GEM_PATH
cp -r "$here/project/." "$dir/project"

all() {
  cases "$1" "BROKEN: discounted(price: 0, off: 1) returned -1" "bad/shop_proof.rb"
  expect "tested is not proven" fail "TESTED: " PROOFS=good ACCEPT=
  expect "the engine uses the same Ruby" fail "HOLDSUP_RUBY=$(ruby -e 'puts RbConfig.ruby')" PROOFS=good HOLDSUP_BIN="$dir/env"
  cp "$dir/project/broken/shop.rb" "$dir/project/good/shop.rb"
  expect "changed code is checked again" fail "BROKEN: " PROOFS=good
}
printf '#!/bin/sh\nenv | grep ^HOLDSUP_RUBY= >&2\n' > "$dir/env"
chmod +x "$dir/env"

tests() { rake test; }
all "3 runs, 3 assertions, 0 failures, 0 errors, 0 skips"
rm -rf "$dir/project"
mkdir "$dir/project" "$dir/project/empty"
cp -r "$here/project/." "$dir/project"
tests() { rspec; }
all "3 examples, 0 failures"
