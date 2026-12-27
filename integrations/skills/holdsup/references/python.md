# Python

The names of proof files end with `_proof.py`. Imports work as in the project's tests.

```python
# price_proof.py
from holdsup import contract, ints, floats, bools, one_of, texts, lists, tuples, record, optional
from price import apply_discount, total

contract(
    apply_discount,
    inputs={"price": ints(0, 1_000_000), "off": ints(0, 100)},   # a range for every parameter
    requires={"it fits": lambda price, off: off <= price},        # what callers promise
    ensures={                                                     # `result`, and any of the inputs by name
        "never negative": lambda result: result >= 0,
        "never above the price": lambda result, price: result <= price,
    },
    may_raise=lambda price: price == 0,   # leave out if it must never raise
)

contract(total, inputs={"prices": lists(ints(0, 1000), max=8)}, ensures={"the sum": lambda result, prices: result == sum(prices)})
```

- `ints(min, max)`; without bounds: every integer; `ints(0, None)`: from 0 up. `floats(min, max)`; without bounds: also NaN and infinities
- `texts(max=20)`: every text up to 20 characters, also with characters that nobody types. `texts(max=20, min=1, first=" ", last="~")`: only
  the characters from the first to the last one, here printable ASCII. `last="\x7f"` is all of ASCII, and `last="\u017f"` has the Latin letters with accents too. Take what
  callers can really send. `one_of("a", "b")` is for a few known texts
- `record(Line, price=ints(0, 100), qty=ints(1, 9))`: a dataclass, named tuple or `TypedDict` with a range for each field, and `record(dict, ...)` a dict
  with just these keys. `tuples(a, b)`: a tuple. `lists(item, max=8, min=1)`. `optional(item)`: the value or `None`
- Rules are single expressions. `all(... for ...)`, `any`, `sum`, `len`, `min`, `max`, indexing and `if`/`else` work in them
- `may_raise` allows any exception for those inputs
- One function can have several contracts

```python
# test_contracts.py, for pytest
from holdsup.testing import check_contracts

test_contracts = check_contracts("src")
```

```python
# for unittest
from holdsup.testing import ContractTests

class TestContracts(ContractTests):
    paths = ["src"]
```

To let functions that holdsup can't read run on many inputs instead, in a call of its own:
`check_contracts("src/text_proof.py", accept=["TESTED"], options=["--try"])`. Name the other proof files or folders in the first call, so that it leaves this one out. This runs the function for real, so only for code without side effects.

If the tests import a module from another file than holdsup reads (an old installed copy, or a path that `conftest.py` changes), the result is an `ERROR` that
names both files. The same goes for an import hook that changes the code. It can't see what happens after `check_contracts` is called: a path that changes later, or a test that replaces something with `monkeypatch`.

"can change after it is loaded, in line 5 of `app.py`": some code of the project can replace a value or a function that the contract uses, such as `settings.RATE = rate`,
also while the files are loaded, as in a `config.py` that reads the environment. Give the function that value as a parameter, with a range for all that it can be. Every
proof also says "assuming nobody replaces or changes these while the program runs: RATE, f, round (shop.py) and RATE (settings.py)". That is not proven, because no search finds
everything. Tell the user if you know of code that does it, such as a mock or a plugin. "holdsup looked for code that replaces something, but not in data" names folders
and files that nobody searched: look there yourself.

Passing a module, a class or a list of the project to code that nobody can read, or storing it somewhere, counts as a change too. Take a tuple or a `frozenset` for constants.
"comes from `import *`" or "need each other": it depends on what is loaded first which value a name has. Import the name itself, from the file that defines it.

"every shop.Line is exactly that class": a proof about `record(Line, ...)` says nothing about a subclass. "the rules mean these classes: shop.Line": the lock has both, so another class with the same name is a changed contract. "rate has its default value": give it a range if callers pass it.

"is only supported for ASCII": what `upper`, `lower`, `title`, `isdigit`, `isalnum`, `int` and their like do with other letters differs between Python versions, and `"ß".upper()`
is longer than before. Say `last="\x7f"` in the range if that is true for the callers. If it isn't, leave it `UNKNOWN`: don't make the range smaller to get a proof.
Regular expressions, `%`, `f"{x:.2f}"` of a float, `splitlines` and `encode` can't be read. Neither can texts that get longer than 128 characters be proven: they are `BOUNDED`.

"can take the loop variable `x` for the other `x`": Python 3.12 and later have a bug there. Give the loop variable of the comprehension another name.

"in an error message": an own `__str__`, `__repr__`, `__format__` or function in the message of a `raise` or an `assert` can't be read. Put the plain values into the message.

pytest only takes tests with its usual names: `contracts = check_contracts(...)` stops the run with an error, because it would never be checked. Call it `test_contracts`,
at the top level of the file. Inside a test or a fixture, `check_contracts(...)` checks right there and raises. `check(...)` returns the results, for tests that
look at them one by one. One that is not fine raises when it is used as true or false, and the run fails in the end unless `accept` names its verdict or the test compares it:
`assert r.verdict == "UNKNOWN"`. Nothing else counts as that: not `!=`, `if r.verdict == ...` or `ICONS[r.verdict]`. With pytest-xdist, use `accept`. In a
`ProcessPoolExecutor`, look at the result of each call, because an error there is lost otherwise. `options` can't have `--changed`, `--base` or `--language`.

"this looks like a contract, but ...", "`contract` must be called at the top level": call `contract(...)` itself, once for each function, with no loop, helper, `if` or
second name around it. A contract that holdsup can't see would never be checked, so this is an error.
