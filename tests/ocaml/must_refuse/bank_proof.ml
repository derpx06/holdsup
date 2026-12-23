open Holdsup

let () =
  contract "spend" (fun c ->
      let balance = input c "balance" (int 0 100) in
      let amount = input c "amount" (int 0 100) in
      requires c "enough money" (fun () -> amount () < balance ());
      requires c "not enough money" (fun () -> amount () > balance ());
      call c Show.int (fun () -> Bank.spend (balance ()) (amount ())) |> ensures "never in debt" (fun r -> r >= 0))
