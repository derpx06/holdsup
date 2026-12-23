open Holdsup
open Discount

let () =
  contract "apply_discount" (fun c ->
      let price = input c "price" (int 0 1_000_000) in
      let off = input c "off" (int 0 1_000_000) in
      call c Show.int (fun () -> apply_discount (price ()) (off ()))
      |> ensures "never negative" (fun result -> result >= 0)
      |> ensures "never above the price" (fun result -> result <= price ()));

  contract "apply_discount_fixed" (fun c ->
      let price = input c "price" (int 0 1_000_000) in
      let off = input c "off" (int 0 1_000_000) in
      call c Show.int (fun () -> apply_discount_fixed (price ()) (off ()))
      |> ensures "never negative" (fun result -> result >= 0)
      |> ensures "never above the price" (fun result -> result <= price ()))
