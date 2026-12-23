using Holdsup

# No input is allowed, so nothing can be tried.
contract(abs;
    inputs = (price = int(0, 100),),
    requires = ["small" => i -> i.price < 50, "large" => i -> i.price > 50],
    ensures = ["never negative" => result -> result >= 0])
