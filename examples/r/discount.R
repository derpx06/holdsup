apply_discount <- function(price, off) price - off

apply_discount_fixed <- function(price, off) max(0, price - off)
