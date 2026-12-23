open Holdsup

(* No input is allowed, so nothing can be tried. *)
let () =
  contract "discounted" (fun c ->
      let price = input c "price" (int 0 100) in
      requires c "small" (fun () -> price () < 50);
      requires c "large" (fun () -> price () > 50);
      call c Show.int price |> ensures "never negative" (fun result -> result >= 0))
