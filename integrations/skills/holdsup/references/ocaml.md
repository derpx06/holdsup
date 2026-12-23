# OCaml

holdsup can only test OCaml code on many inputs. The best answer is `TESTED`, which is **not a proof**. The names of proof files end with `_proof.ml`.

```ocaml
open Holdsup
open Price (* price.ml, also if dune puts it into a library *)

let () =
  contract "apply_discount" (fun c ->
      let price = input c "price" (int 0 1_000_000) in
      let off = input c "off" (int 0 100) in
      requires c "it fits" (fun () -> off () <= price ());
      may_fail c (fun () -> price () = 0); (* leave out if it must never raise *)
      call c Show.int (fun () -> apply_discount (price ()) (off ()))
      |> ensures "never negative" (fun result -> result >= 0)
      |> ensures "never above the price" (fun result -> result <= price ()))
```

- **Ranges:** `int min max`, `any_int`, `int64`, `number min max` or `any_number` for floats, `bool`, `one_of ["a"; "b"]`, `cases ["card", Card]`, `list ~max:5 item`, `array`,
  `tuple a b`, `optional item`, `record (fun r -> let w = input r "w" (int 0 9) in fun () -> { w = w () })`
- `Show` says how to print the result: `Show.int`, `Show.(list string)`, `(fun b -> Show.record ["w", Show.int b.w])`
- **holdsup compiles all `.ml` files of the project itself, as one flat set of modules.** Write `Price`, not `Shop.Price`. Two files can't
  have the same name. Folders called `test` are left out, except for the proof files
- If the code needs packages, name them, as in dune's `libraries`: `HOLDSUP_PACKAGES="zarith str" dune test`, and the same for `holdsup check`. It needs `ocamlfind`
- Keep proof files out of dune's modules: in a folder of their own without a `dune` file, such as `contracts/`

For the tests, add `holdsup` and `alcotest` to the dependencies, and this:

```ocaml
(* test/contracts.ml, with this in test/dune:
   (test (name contracts) (modules contracts) (deps (universe)) (libraries holdsup alcotest)) *)
let rules = Holdsup.check_contracts [ "contracts" ]
let () = Alcotest.run "contracts" [ ("rules", List.map (fun (id, verify) -> Alcotest.test_case id `Quick verify) rules) ]
```

Paths start at the project's folder. Run `dune test`. **Without `(deps (universe))`, dune shows an old result after the code has changed.**
`check_contracts ~accept:[ "TESTED"; "UNKNOWN" ]` lets `UNKNOWN` pass as well. `holdsup` has to be on `PATH`, or in `HOLDSUP_BIN`.
