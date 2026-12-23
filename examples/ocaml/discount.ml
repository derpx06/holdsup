let apply_discount price off = price - off
let apply_discount_fixed price off = max 0 (price - off)
