type box = { width : int; height : int }
type payment = Card | Cash

type order = {
  n : int; big : int64; x : float; flag : bool; kind : payment; xs : float list; pair : int * bool; note : int option;
}

let apply_discount price off = max 0 (price - off)
let half x = x /. 2.

let kind x =
  match classify_float x with
  | FP_nan -> "nan"
  | FP_infinite -> "infinite"
  | FP_zero when 1. /. x < 0. -> "minus zero"
  | _ -> "finite"

let following n = Int64.add n 1L
let total xs = List.fold_left ( + ) 0 xs
let area box = box.width * box.height
let greeting = function None -> "Hello" | Some name -> "Hello, " ^ name

(* Overwrites the array that it was given. *)
let drain xs =
  let sum = Array.fold_left ( + ) 0 xs in
  Array.fill xs 0 (Array.length xs) 0;
  sum

let noisy n =
  print_endline "to standard output";
  print_endline "{}";
  ignore (Sys.command "echo from a child process");
  match input_line stdin with exception End_of_file -> n | _ -> -1

let divide a b = a / b
let swap (a, b) = (b, a)
let spend balance amount = balance - amount
let echo (v : order) = v
