let accept = Option.map (fun s -> List.filter (( <> ) "") (String.split_on_char ' ' s)) (Sys.getenv_opt "ACCEPT")
let rules = Holdsup.check_contracts ?accept [ Sys.getenv "PROOFS" ]
let () = Alcotest.run "contracts" [ ("rules", List.map (fun (id, verify) -> Alcotest.test_case id `Quick verify) rules) ]
