# R

holdsup can only test R code on many inputs. The best answer is `TESTED`, which is **not a proof**. The names of proof files end with `_proof.R`.

```r
library(holdsup)
source("price.R") # from the folder of this file. In a package: source("../R/price.R")

contract(apply_discount,
  inputs = list(price = int(0, 1000000), off = int(0, 100)), # a range for every argument, by name
  requires = list("it fits" = function(price, off) off <= price),
  ensures = list( # rules take the result, and then any inputs by name
    "never negative" = function(result) result >= 0,
    "never above the price" = function(result, price) result <= price
  ),
  may_fail = function(price) price == 0) # leave out if it must never stop with an error
```

- **Ranges:** `int(min, max)`, which gives doubles, or integers for `int(0L, 9L)`; `number()` or `number(min, max)`, `bool()`, `one_of("a", "b")`,
  `list_of(item, max = 5)` for vectors, `tuple(a, b)`, `record(width = int(0, 50))` for lists with names, `optional(item)`
- A rule has to return one `TRUE`. For vectors, use `all(...)`

For the tests, add `holdsup` and `testthat` to `Suggests` in `DESCRIPTION`, and this:

```r
# tests/testthat/test-contracts.R
test_that("contracts", { expect_true(length(holdsup::check_contracts("contracts")) > 0) }) # stops unless every rule passes
```

Paths start at the folder of `DESCRIPTION`. Run `testthat::test_local()` or `devtools::test()`. Don't put proof files into `tests/`: `R CMD check` would run them as tests.
It also runs tests without the package's source, where this one would fail. So put `^contracts$` and `^tests/testthat/test-contracts\.R$` into `.Rbuildignore`, and
run `test_local()` in CI as well.
The contracts can use the packages that the tests can use. `holdsup check` alone runs no `.Rprofile`, so it doesn't see the library of **renv**. In such a project, run
`Rscript -e 'Sys.setenv(R_LIBS = paste(.libPaths(), collapse = .Platform$path.sep)); quit(status = system2("holdsup", "check"))'`.
`check_contracts("contracts", accept = c("TESTED", "UNKNOWN"))` lets `UNKNOWN` pass as well. `holdsup` has to be on `PATH`, or in `HOLDSUP_BIN`.
