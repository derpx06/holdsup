open Holdsup
open Shop

let show_order (o : order) =
  Show.record
    [ ("n", Show.int o.n); ("big", Show.int64 o.big); ("x", Show.number o.x); ("flag", Show.bool o.flag);
      ("kind", Show.string (match o.kind with Card -> "card" | Cash -> "cash")); ("xs", Show.list Show.number o.xs);
      ("pair", Show.tuple Show.int Show.bool o.pair); ("note", Show.optional Show.int o.note) ]

let () =
  contract "apply_discount" (fun c ->
      let price = input c "price" (int 0 1_000_000) in
      let off = input c "off" (int 0 1_000_000) in
      call c Show.int (fun () -> apply_discount (price ()) (off ()))
      |> ensures "never negative" (fun r -> r >= 0)
      |> ensures "never above the price" (fun r -> r <= price ()));

  contract "half" (fun c ->
      let x = input c "x" (number (-1000.) 1000.) in
      call c Show.number (fun () -> half (x ()))
      |> ensures "twice is the whole" (fun r -> r *. 2. = x () || abs_float (x ()) < 1e-300));

  contract "kind" (fun c ->
      let x = input c "x" any_number in
      call c Show.string (fun () -> kind (x ()))
      |> ensures "NaN" (fun r -> (r = "nan") = (x () <> x ()))
      |> ensures "infinities" (fun r -> (r = "infinite") = (abs_float (x ()) = infinity))
      |> ensures "minus zero" (fun r -> (r = "minus zero") = (Int64.bits_of_float (x ()) = Int64.min_int)));

  contract "following" (fun c ->
      let n = input c "n" (int64 Int64.min_int (Int64.pred Int64.max_int)) in
      call c Show.int64 (fun () -> following (n ())) |> ensures "exact" (fun r -> Int64.pred r = n ()));

  contract "total" (fun c ->
      let xs = input c "xs" (list ~max:6 (int (-100) 100)) in
      call c Show.int (fun () -> total (xs ())) |> ensures "within bounds" (fun r -> abs r <= 100 * List.length (xs ())));

  contract "area" (fun c ->
      let box =
        input c "box"
          (record (fun r ->
               let width = input r "width" (int 0 50) in
               let height = input r "height" (int 0 50) in
               fun () -> { width = width (); height = height () }))
      in
      call c Show.int (fun () -> area (box ()))
      |> ensures "zero only without a side" (fun r -> (r = 0) = ((box ()).width = 0 || (box ()).height = 0)));

  contract "greeting" (fun c ->
      let name = input c "name" (optional (one_of [ "Ann"; "Bob" ])) in
      call c Show.string (fun () -> greeting (name ()))
      |> ensures "names the person" (fun r -> String.ends_with ~suffix:(Option.value (name ()) ~default:"Hello") r));

  contract "drain" (fun c ->
      let xs = input c "xs" (array ~max:5 (int 0 9)) in
      call c Show.int (fun () -> drain (xs ())) |> ensures "adds what it was given" (fun r -> r = total (Array.to_list (xs ()))));

  contract "noisy" (fun c ->
      let n = input c "n" (int 0 9) in
      call c Show.int (fun () -> noisy (n ())) |> ensures "still answers" (fun r -> r = n ()));

  contract "divide" (fun c ->
      let a = input c "a" (int (-100) 100) in
      let b = input c "b" (int (-5) 5) in
      may_fail c (fun () -> b () = 0);
      call c Show.int (fun () -> divide (a ()) (b ()))
      |> ensures "rounds towards zero" (fun r -> (r * b ()) + (a () mod b ()) = a ()));

  contract "swap" (fun c ->
      let pair = input c "pair" (tuple (int 0 9) bool) in
      call c (Show.tuple Show.bool Show.int) (fun () -> swap (pair ()))
      |> ensures "swapped" (fun r -> r = (snd (pair ()), fst (pair ()))));

  contract "spend" (fun c ->
      let balance = input c "balance" (int 0 1000) in
      let amount = input c "amount" (int 0 1000) in
      requires c "enough money" (fun () -> amount () <= balance ());
      call c Show.int (fun () -> spend (balance ()) (amount ())) |> ensures "never in debt" (fun r -> r >= 0));

  contract "echo" (fun c ->
      let v =
        input c "v"
          (record (fun r ->
               let n = input r "n" any_int in
               let big = input r "big" (int64 Int64.min_int Int64.max_int) in
               let x = input r "x" any_number in
               let flag = input r "flag" bool in
               let kind = input r "kind" (cases [ ("card", Card); ("cash", Cash) ]) in
               let xs = input r "xs" (list ~max:3 any_number) in
               let pair = input r "pair" (tuple any_int bool) in
               let note = input r "note" (optional any_int) in
               fun () ->
                 { n = n (); big = big (); x = x (); flag = flag (); kind = kind (); xs = xs (); pair = pair (); note = note () }))
      in
      call c show_order (fun () -> echo (v ())) |> ensures "is the same" (fun r -> compare r (v ()) = 0))
