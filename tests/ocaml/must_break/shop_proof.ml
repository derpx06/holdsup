open Holdsup
open Shop

let () =
  contract "apply_discount" (fun c ->
      let price = input c "price" (int 0 1_000_000) in
      let off = input c "off" (int 0 1_000_000) in
      call c Show.int (fun () -> apply_discount (price ()) (off ()))
      |> ensures "never negative" (fun r -> r >= 0)
      |> ensures "ok: never above the price" (fun r -> r <= price ()));

  contract "average" (fun c ->
      let xs = input c "xs" (list ~max:4 (int 0 9)) in
      call c Show.int (fun () -> average (xs ())));

  contract "first" (fun c ->
      let xs = input c "xs" (list ~max:4 (int 0 9)) in
      call c Show.int (fun () -> first (xs ())));

  contract "divide" (fun c ->
      let a = input c "a" (int (-100) 100) in
      let b = input c "b" (int (-5) 5) in
      may_fail c (fun () -> b () = 1);
      call c Show.int (fun () -> divide (a ()) (b ())));

  contract "clamp" (fun c ->
      let x = input c "x" any_number in
      call c Show.number (fun () -> clamp (x ()))
      |> ensures "from 0 to 1" (fun r -> r >= 0. && r <= 1.)
      |> ensures "ok: from 0 to 1 for numbers" (fun r -> Float.is_nan (x ()) || (r >= 0. && r <= 1.)));

  contract "negate" (fun c ->
      let x = input c "x" (number (-1.) 1.) in
      call c Show.number (fun () -> negate (x ())) |> ensures "no minus zero" (fun r -> string_of_float r <> "-0."));

  contract "through_float" (fun c ->
      let n = input c "n" any_int in
      call c Show.int (fun () -> through_float (n ()))
      |> ensures "exact" (fun r -> r = n ())
      |> ensures "ok: exact for small numbers" (fun r -> abs (n ()) > 1 lsl 53 || n () = min_int || r = n ()));

  contract "add_one" (fun c ->
      let n = input c "n" any_int in
      call c Show.int (fun () -> add_one (n ())) |> ensures "grows" (fun r -> r > n ()));

  contract "largest" (fun c ->
      let xs = input c "xs" (list ~min:1 ~max:4 (int (-9) 9)) in
      call c Show.int (fun () -> largest (xs ())) |> ensures "is in the list" (fun r -> List.mem r (xs ())));

  contract "shipping" (fun c ->
      let order =
        input c "order"
          (record (fun r ->
               let total = input r "total" (int 0 100) in
               let country = input r "country" (one_of [ "NL"; "DE" ]) in
               fun () -> { total = total (); country = country () }))
      in
      call c Show.int (fun () -> shipping (order ())) |> ensures "free from 50" (fun r -> (order ()).total < 50 || r = 0));

  contract "tip" (fun c ->
      let given = input c "given" (optional (int 0 20)) in
      call c Show.int (fun () -> tip (given ()))
      |> ensures "keeps what was given" (fun r -> given () = None || given () = Some r)
      |> ensures "ok: 5 if nothing was given" (fun r -> given () <> None || r = 5));

  contract "median" (fun c ->
      let xs = input c "xs" (array ~min:3 ~max:3 (int 0 9)) in
      call c Show.int (fun () -> median (xs ()))
      |> ensures "is in the middle" (fun r -> r = (xs ()).(1))
      |> ensures "ok: is in the array" (fun r -> Array.mem r (xs ())));

  contract "countdown" (fun c ->
      let n = input c "n" (int 0 9) in
      call c Show.int (fun () -> countdown (n ())));

  contract "noisy" (fun c ->
      let n = input c "n" (int 0 9) in
      call c Show.int (fun () -> noisy (n ())) |> ensures "stays the same" (fun r -> r = n ()))
