# Ruby

**holdsup can only test Ruby, not prove it.** It runs each function on many inputs, and the answer is `TESTED`. Say that in reports.
The names of proof files end with `_proof.rb`.

```ruby
# price_proof.rb
require "holdsup"
require_relative "price"

contract method(:apply_discount),
  inputs: { price: int(0, 1_000_000), off: int(0, 100) },             # the names and the order of the parameters
  requires: { "it fits" => ->(price:, off:) { off <= price } },       # what callers promise
  ensures: {
    "never negative" => ->(result) { result >= 0 },
    "never above the price" => ->(result, price:) { result <= price }, # the result, then inputs as keywords
  }
```

Ranges: `int`, `number` (floats), `bool`, `one_of("a", :b)`, `array(int(0, 9), max: 8)`, `tuple`, `record`, `optional`.

```ruby
# test/contracts_test.rb, for Minitest. For RSpec, `extend Holdsup::Testing` in a `describe` block
require "minitest/autorun"
require "holdsup/testing"

class ContractsTest < Minitest::Test
  extend Holdsup::Testing
  check_contracts "lib"
end
```
