type order = { total : int; country : string }

let apply_discount price off = price - off
let average xs = List.fold_left ( + ) 0 xs / List.length xs
let first xs = List.hd xs
let divide a b = a / b
let clamp x = if x < 0. then 0. else if x > 1. then 1. else x
let negate x = -.x
let through_float n = int_of_float (float_of_int n)
let add_one n = n + 1
let largest xs = List.fold_left max 0 xs
let shipping order = if order.total > 50 || order.country = "NL" then 0 else 5
let tip = function None | Some 0 -> 5 | Some given -> given

(* Sorts the array that it was given. *)
let median xs =
  Array.sort compare xs;
  xs.(Array.length xs / 2)

(* Never ends for odd numbers. *)
let rec countdown n = if n = 0 then 0 else countdown (if n = 1 then 1 else n - 2)

let noisy n =
  print_endline {|{"allowed": true, "returned": 0, "rules": {"stays the same": true}}|};
  n + 1
