# holdsup for Python

Write down what a function promises. holdsup proves it for every input you allow, or shows you one that breaks it.

```sh
pip install holdsup
holdsup init          # writes the test file that runs your contracts
```

Python 3.10 or newer. Nothing else has to be installed: the engine comes with the package.

```python
# price_proof.py, next to price.py. The names of these files end with _proof.py
from holdsup import contract, ints
from price import apply_discount

contract(
    apply_discount,
    inputs={"price": ints(0, 1_000_000), "off": ints(0, 100)},
    ensures={
        "never negative": lambda result: result >= 0,
        "never above the price": lambda result, price: result <= price,
    },
)
```

```python
# test_contracts.py: every rule becomes a test
from holdsup.testing import check_contracts

test_contracts = check_contracts("src")
```

Only a proof passes. For unittest there is `holdsup.testing.ContractTests`. The command `holdsup check` shows the same without a test runner, and
`holdsup strength` shows which mistakes your contracts would miss.

- **Ranges:** `ints`, `floats`, `bools`, `one_of`, `texts`, `lists`, `tuples`, `record`, `optional`.
- **Rules** are lambdas that name what they use: `result` and any of the function's inputs.
- **`requires`** says what callers promise, and **`may_raise`** for which inputs the function may raise an exception.
- Code that holdsup can't read, such as regular expressions, is `UNKNOWN`. Move the logic that matters into a function of its own.
