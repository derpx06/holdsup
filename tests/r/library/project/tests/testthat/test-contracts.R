accept <- strsplit(Sys.getenv("ACCEPT", "TESTED"), " ")[[1]]
for (rule in holdsup::check_contracts(Sys.getenv("PROOFS"), accept)) test_that(rule$id, { expect(rule$ok, rule$message) })
