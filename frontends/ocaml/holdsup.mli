(** What [*_proof.ml] files use: {!contract}, and the ranges for its inputs. *)

(** {1 Ranges} *)

(** A range of values. *)
type 'a domain

(** Integers from the first to the second, both included. *)
val int : int -> int -> int domain

(** Every [int]. *)
val any_int : int domain

val int64 : int64 -> int64 -> int64 domain

(** Every finite float from the first to the second. *)
val number : float -> float -> float domain

(** Every float, including [nan] and infinities. *)
val any_number : float domain

val bool : bool domain

(** One of these strings. *)
val one_of : string list -> string domain

(** One of these values, with names for reports: [cases [ ("card", Card); ("cash", Cash) ]]. *)
val cases : (string * 'a) list -> 'a domain

(** Lists with a length from [min], or else 0, to [max]. *)
val list : ?min:int -> max:int -> 'a domain -> 'a list domain

val array : ?min:int -> max:int -> 'a domain -> 'a array domain
val tuple : 'a domain -> 'b domain -> ('a * 'b) domain
val tuple3 : 'a domain -> 'b domain -> 'c domain -> ('a * 'b * 'c) domain
val optional : 'a domain -> 'a option domain

(** The same range with another type of value. *)
val map : ('a -> 'b) -> 'a domain -> 'b domain

(** Names with their ranges: the inputs of a contract, or the fields of a record. *)
type inputs

(** Declares an input. What it returns gives the value: [price ()]. *)
val input : inputs -> string -> 'a domain -> unit -> 'a

(** [record (fun r -> let width = input r "width" (int 0 9) in fun () -> { width = width () })] *)
val record : (inputs -> unit -> 'a) -> 'a domain

(** {1 Results} *)

(** How reports show a result. OCaml has no types when a program runs, so a contract has to say it. *)
module Show : sig
  type json
  type 'a t = 'a -> json

  val int : int t
  val int64 : int64 t
  val number : float t
  val bool : bool t
  val string : string t
  val unit : unit t
  val optional : 'a t -> 'a option t
  val list : 'a t -> 'a list t
  val array : 'a t -> 'a array t
  val tuple : 'a t -> 'b t -> ('a * 'b) t

  (** [fun box -> Show.record [ ("width", Show.int box.width) ]] *)
  val record : (string * json) list -> json
end

(** {1 Contracts} *)

(** A function under test, with rules for its result of type ['r]. *)
type 'r call

(** States what a function must do. The string is what reports call it. *)
val contract : string -> (inputs -> 'r call) -> unit

(**/**)

(** Only for holdsup, which calls it at the start of every file. *)
val start_of : string -> unit

(**/**)

(** Runs the function. *)
val call : inputs -> 'r Show.t -> (unit -> 'r) -> 'r call

(** What the function promises about its result. *)
val ensures : string -> ('r -> bool) -> 'r call -> 'r call

(** What callers promise. Inputs that break it are not tried. *)
val requires : inputs -> string -> (unit -> bool) -> unit

(** The inputs for which the function may raise an exception. *)
val may_fail : inputs -> (unit -> bool) -> unit

(** {1 Tests} *)

(** What is wrong with the contracts. *)
exception Contracts_failed of string

(** Checks the proof files in these files and folders, or in the whole project if there are none. It raises {!Contracts_failed}, and says
    what is wrong with every rule that doesn't pass. So a test program only has to call it:

    {[ let _ = Holdsup.check_contracts [ "test" ] ]}

    It returns the name of each rule that it checked, and a function for a test of its own, for example with alcotest:

    {[
      let rules = Holdsup.check_contracts [ "test" ]
      let () = Alcotest.run "contracts" [ ("rules", List.map (fun (id, verify) -> Alcotest.test_case id `Quick verify) rules) ]
    ]}

    A test that passes is no proof. holdsup can only run OCaml code on many inputs, which it calls TESTED. [accept] says which verdicts
    besides PROVEN pass: BOUNDED, TESTED or UNKNOWN. Without it, only TESTED.

    It needs holdsup's engine, on PATH or where the environment variable HOLDSUP_BIN says. Paths start at the project's folder,
    where [_build] is.

    Dune runs a test again only if something changed that it knows of, and it doesn't know what the engine reads. So the test needs
    [(deps (universe))], which makes dune run it every time. *)
val check_contracts : ?accept:string list -> string list -> (string * (unit -> unit)) list

(** {1 For the runner} *)

(** Answers the requests of holdsup until there are no more. *)
val run : root:string -> in_channel -> out_channel -> unit
