open Holdsup

let () =
  contract "discounted" (fun c ->
      let price = input c "price" (int 0 1_000_000) in
      let off = input c "off" (int 0 1_000_000) in
      call c Show.int (fun () -> Shop.discounted (price ()) (off ()))
      |> ensures "never negative" (fun result -> result >= 0)
      |> ensures "never above the price" (fun result -> result <= price ()))
