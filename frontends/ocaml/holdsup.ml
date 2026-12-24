(* Just enough JSON for the protocol. Numbers stay text, so that every range can read them exactly. *)
module Json = struct
  type t = Null | Bool of bool | Text of string | List of t list | Object of (string * t) list

  let read s =
    let at = ref 0 in
    let take c =
      while String.contains " \n\t\r" s.[!at] do incr at done;
      let found = s.[!at] = c in
      if found then incr at;
      found
    in
    let need c = if not (take c) then failwith (Printf.sprintf "bad JSON at %d: `%c` is missing" !at c) in
    let string () =
      let out = Buffer.create 16 in
      while s.[!at] <> '"' do
        (if s.[!at] <> '\\' then Buffer.add_char out s.[!at]
         else (
           incr at;
           match s.[!at] with
           | 'u' ->
               Buffer.add_utf_8_uchar out (Uchar.of_int (int_of_string ("0x" ^ String.sub s (!at + 1) 4)));
               at := !at + 4
           | 'n' -> Buffer.add_char out '\n'
           | 't' -> Buffer.add_char out '\t'
           | 'r' -> Buffer.add_char out '\r'
           | 'b' -> Buffer.add_char out '\b'
           | 'f' -> Buffer.add_char out '\012'
           | c -> Buffer.add_char out c));
        incr at
      done;
      incr at;
      Buffer.contents out
    in
    let items close item =
      if take close then []
      else
        let rec more out = if take ',' then more (item () :: out) else (need close; List.rev out) in
        more [ item () ]
    in
    let rec value () =
      if take '"' then Text (string ())
      else if take '[' then List (items ']' value)
      else if take '{' then
        Object (items '}' (fun () ->
          need '"';
          let name = string () in
          need ':';
          (name, value ())))
      else
        let start = !at in
        while !at < String.length s && not (String.contains ",]} \n\t\r" s.[!at]) do incr at done;
        match String.sub s start (!at - start) with
        | "null" -> Null
        | "true" -> Bool true
        | "false" -> Bool false
        | number -> Text number
    in
    value ()

  let text = function Text s -> s | _ -> failwith "bad input: text is missing"
  let list = function List l -> l | _ -> failwith "bad input: a list is missing"
  let field name = function Object o -> List.assoc name o | _ -> failwith "bad input: an object is missing"

  let quote s =
    let out = Buffer.create (String.length s + 2) in
    Buffer.add_char out '"';
    String.iter
      (fun c -> if c < ' ' || c = '"' || c = '\\' then Printf.bprintf out "\\u%04x" (Char.code c) else Buffer.add_char out c)
      s;
    Buffer.add_char out '"';
    Buffer.contents out

  let array items = "[" ^ String.concat "," items ^ "]"
end

let quote = Json.quote

module Show = struct
  type json = string
  type 'a t = 'a -> json

  let int64 n =
    let digits = Int64.to_string n in
    if Int64.compare n (-9007199254740992L) >= 0 && Int64.compare n 9007199254740992L <= 0 then digits else quote digits

  let int n = int64 (Int64.of_int n)

  let number x =
    match classify_float x with
    | FP_nan -> {|"NaN"|}
    | FP_infinite -> if x > 0. then {|"Infinity"|} else {|"-Infinity"|}
    | FP_zero -> if 1. /. x < 0. then {|"-0"|} else "0"
    | _ ->
        let short = Printf.sprintf "%.15g" x in
        if float_of_string short = x then short else Printf.sprintf "%.17g" x

  let bool = string_of_bool
  let string = quote
  let unit () = "null"
  let optional show = function None -> "null" | Some x -> show x
  let list show xs = Json.array (List.map show xs)
  let array show xs = list show (Array.to_list xs)
  let tuple a b (x, y) = Json.array [ a x; b y ]
  let record fields = "{" ^ String.concat "," (List.map (fun (name, json) -> quote name ^ ":" ^ json) fields) ^ "}"
end

(* [vir] is the range as in docs/VIR.md, written as JSON. *)
type 'a domain = { vir : string; decode : Json.t -> 'a }

let map f d = { vir = d.vir; decode = (fun j -> f (d.decode j)) }
let int_range lo hi decode = { vir = Printf.sprintf {|{"int_range":["%s","%s"]}|} lo hi; decode = (fun j -> decode (Json.text j)) }
let int lo hi = int_range (string_of_int lo) (string_of_int hi) int_of_string
let any_int = int min_int max_int
let int64 lo hi = int_range (Int64.to_string lo) (Int64.to_string hi) Int64.of_string

let decode_float j = match Json.text j with "NaN" -> nan | "Infinity" -> infinity | "-Infinity" -> neg_infinity | s -> float_of_string s
let any_number = { vir = {|{"f64_any":true}|}; decode = decode_float }

let number lo hi =
  { vir = Printf.sprintf {|{"f64_range":["0x%016Lx","0x%016Lx"]}|} (Int64.bits_of_float lo) (Int64.bits_of_float hi); decode = decode_float }

let bool = { vir = {|{"bool_any":true}|}; decode = (function Json.Bool b -> b | _ -> failwith "bad input: a bool is missing") }

let cases values =
  let names = List.map (fun (name, _) -> Printf.sprintf {|[%s,{"unit_any":true}]|} (quote name)) values in
  { vir = Printf.sprintf {|{"union_of":%s}|} (Json.array names); decode = (fun j -> List.assoc (Json.text j) values) }

let one_of names = cases (List.map (fun name -> (name, name)) names)

let list ?(min = 0) ~max item =
  { vir = Printf.sprintf {|{"array_of":%s,"min":%d,"max":%d}|} item.vir min max; decode = (fun j -> List.map item.decode (Json.list j)) }

let array ?min ~max item = map Array.of_list (list ?min ~max item)

let record_of names virs =
  Printf.sprintf {|{"record_of":%s}|} (Json.array (List.map2 (fun name vir -> Printf.sprintf "[%s,%s]" (quote name) vir) names virs))

let tuple a b =
  { vir = record_of [ "0"; "1" ] [ a.vir; b.vir ];
    decode = (fun j -> match Json.list j with [ x; y ] -> (a.decode x, b.decode y) | _ -> failwith "bad input: a pair is missing") }

let tuple3 a b c =
  { vir = record_of [ "0"; "1"; "2" ] [ a.vir; b.vir; c.vir ];
    decode = (fun j -> match Json.list j with [ x; y; z ] -> (a.decode x, b.decode y, c.decode z) | _ -> failwith "bad input: a triple is missing") }

let optional item = { vir = Printf.sprintf {|{"option_of":%s}|} item.vir; decode = (function Json.Null -> None | j -> Some (item.decode j)) }

type inputs = {
  mutable ranges : (string * string * (Json.t -> unit)) list; (* the name, its range, and what sets its value *)
  mutable requirements : (string * (unit -> bool)) list;
  mutable failure : (unit -> bool) option;
}

let new_inputs () = { ranges = []; requirements = []; failure = None }

let input inputs name domain =
  let value = ref None in
  inputs.ranges <- inputs.ranges @ [ (name, domain.vir, fun j -> value := Some (domain.decode (Json.field name j))) ];
  fun () ->
    match !value with
    | Some v -> v
    | None -> failwith (Printf.sprintf "`%s` can only be read inside `call`, a rule or the function that makes a record" name)

(* Always makes new values. *)
let fill inputs json = List.iter (fun (_, _, set) -> set json) inputs.ranges

let record declare =
  let inputs = new_inputs () in
  let make = declare inputs in
  { vir = record_of (List.map (fun (n, _, _) -> n) inputs.ranges) (List.map (fun (_, v, _) -> v) inputs.ranges);
    decode = (fun j -> fill inputs j; make ()) }

type 'r call = { show : 'r Show.t; f : unit -> 'r; promises : (string * ('r -> bool)) list }

let call _ show f = { show; f; promises = [] }
let ensures name rule call = { call with promises = call.promises @ [ (name, rule) ] }
let requires inputs name rule = inputs.requirements <- inputs.requirements @ [ (name, rule) ]
let may_fail inputs rule = inputs.failure <- Some rule

type contract = Contract : { label : string; file : string; line : int; inputs : inputs; call : 'r call } -> contract

let declared = ref []

let module_file = ref ""
let start_of file = module_file := file

let contract label declare =
  let file = !module_file in
  if not (Filename.check_suffix file "_proof.ml") then failwith "contracts belong in files called *_proof.ml";
  (* Only to show it. On ARM, OCaml cuts the names here after 80 characters. The first call is the one of [contract] itself. *)
  let slots = Option.value (Printexc.backtrace_slots (Printexc.get_callstack 20)) ~default:[||] in
  let place slot =
    match Printexc.Slot.location slot with
    | Some l ->
        let name = String.map (function '\001' -> '"' | ch -> ch) l.filename in
        if name = file || (String.length name >= 80 && String.starts_with ~prefix:name file) then Some l.line_number else None
    | None -> None
  in
  let line = match List.filter_map place (List.filteri (fun i _ -> i > 0) (Array.to_list slots)) with l :: _ -> l | [] -> 1 in
  let inputs = new_inputs () in
  let call = declare inputs in
  declared := !declared @ [ Contract { label; file; line; inputs; call } ]

(* Where [part] starts in [s], from [from] on. *)
let rec find s part from =
  if from + String.length part > String.length s then None
  else if String.sub s from (String.length part) = part then Some from
  else find s part (from + 1)

(* The source of a rule, to show to people: what is after the arrow in the brackets after its name. *)
let text file line name =
  let ic = open_in_bin file in
  let code = Fun.protect ~finally:(fun () -> close_in ic) (fun () -> really_input_string ic (in_channel_length ic)) in
  let code = String.concat " " (List.filteri (fun i _ -> i >= line - 1) (String.split_on_char '\n' code)) in
  match Option.bind (find code name 0) (fun at -> find code "->" at) with
  | None -> name
  | Some arrow ->
      let start = arrow + 2 in
      let rec close at depth =
        if at >= String.length code then at
        else
          match code.[at] with
          | '(' | '[' | '{' -> close (at + 1) (depth + 1)
          | ')' | ']' | '}' -> if depth = 0 then at else close (at + 1) (depth - 1)
          | _ -> close (at + 1) depth
      in
      String.sub code start (close start 0 - start) |> String.split_on_char ' ' |> List.filter (( <> ) "") |> String.concat " "

let describe relative contracts =
  let one (id, Contract c) =
    let rules names =
      Json.array (List.map (fun n -> Show.record [ ("name", quote n); ("text", quote (text c.file c.line (Printf.sprintf "%S" n))) ]) names)
    in
    Show.record
      [ ("id", quote id); ("label", quote c.label); ("file", quote (relative c.file)); ("line", string_of_int c.line);
        ("inputs", Json.array (List.map (fun (n, vir, _) -> Json.array [ quote n; vir ]) c.inputs.ranges));
        ("requires", rules (List.map fst c.inputs.requirements)); ("ensures", rules (List.map fst c.call.promises));
        ("may_fail", if Option.is_none c.inputs.failure then "null" else quote (text c.file c.line "may_fail")) ]
  in
  Show.record [ ("protocol", "1"); ("language", quote "ocaml"); ("contracts", Json.array (List.map one contracts)) ]

let run_contract (Contract c) json =
  (* Fresh values each time, so that code which changes its inputs can't affect the rules. *)
  let holds rule = try fill c.inputs json; rule () with _ -> false in
  (* First of all, and not where a failure counts as one of the code: an input that can't be made is an error. *)
  fill c.inputs json;
  if not (List.for_all (fun (_, rule) -> holds rule) c.inputs.requirements) then Show.record [ ("allowed", "false") ]
  else (
    fill c.inputs json;
    match c.call.f () with
    | exception e ->
        let allowed = match c.inputs.failure with Some rule -> holds rule | None -> false in
        Show.record [ ("allowed", "true"); ("threw", quote (Printexc.to_string e)); ("may_fail", string_of_bool allowed) ]
    | result ->
        let returned = c.call.show result in
        let rules = List.map (fun (n, rule) -> (n, string_of_bool (holds (fun () -> rule result)))) c.call.promises in
        Show.record [ ("allowed", "true"); ("returned", returned); ("rules", Show.record rules) ])

let run ~root ic oc =
  let skip = String.length root + 1 in
  let relative file = if String.starts_with ~prefix:(root ^ "/") file then String.sub file skip (String.length file - skip) else file in
  let add all (Contract c as contract) =
    let base = relative c.file ^ "#" ^ c.label in
    let rec free n =
      let id = if n = 1 then base else Printf.sprintf "%s.%d" base n in
      if List.mem_assoc id all then free (n + 1) else id
    in
    all @ [ (free 1, contract) ]
  in
  let contracts = List.fold_left add [] !declared in
  try
    while true do
      let request = Json.read (input_line ic) in
      let reply =
        try
          match Json.text (Json.field "op" request) with
          | "describe" -> describe relative contracts
          | "call" -> run_contract (List.assoc (Json.text (Json.field "contract" request)) contracts) (Json.field "inputs" request)
          | op -> failwith ("unknown request " ^ op)
        with e -> Show.record [ ("error", quote (Printexc.to_string e)) ]
      in
      output_string oc (reply ^ "\n");
      flush oc
    done
  with End_of_file -> ()

(* Dune runs tests inside _build, which is in the project's folder. *)
let project () =
  let here = Sys.getcwd () in
  match find (if Sys.win32 then String.map (function '\\' -> '/' | c -> c) here else here) "/_build/" 0 with Some at -> String.sub here 0 at | None -> here

(* The full path of the engine on Windows. A script would be run by cmd.exe, which also runs what comes after an `&` in a path. *)
let windows_engine set path =
  let rec bare s = match String.length s with n when n > 0 && (s.[n - 1] = '.' || s.[n - 1] = ' ') -> bare (String.sub s 0 (n - 1)) | _ -> s in
  let ends suffix s = String.ends_with ~suffix (String.lowercase_ascii s) in
  if ends ".cmd" (bare set) || ends ".bat" (bare set) then failwith "HOLDSUP_BIN has to be holdsup.exe itself, not a script";
  let name = if set = "" then "holdsup" else set in
  let folders =
    if String.exists (fun c -> String.contains "/\\:" c) name then [ "" ]
    else List.filter_map (fun f -> if f = "" || Filename.is_relative f then None else Some (f ^ "/")) (String.split_on_char ';' path)
  in
  let files = List.concat_map (fun f -> [ f ^ name; f ^ name ^ ".exe" ]) folders in
  match List.find_opt (fun f -> ends ".exe" f && Sys.file_exists f && not (Sys.is_directory f)) files with
  | Some f -> if Filename.is_relative f then Filename.concat (Sys.getcwd ()) f else f
  | None -> failwith "holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is."

exception Contracts_failed of string

(* An exception that nobody catches is shown like this. [Failure] would be shown with its line breaks escaped. *)
let () = Printexc.register_printer (function Contracts_failed message -> Some message | _ -> None)

let check_contracts ?(accept = [ "TESTED" ]) paths =
  (* Also printed, because nobody may read the exception of a task. *)
  let failwith message = prerr_endline message; raise (Contracts_failed message) in
  let env name = Option.value (Sys.getenv_opt name) ~default:"" in
  let bin =
    if Sys.win32 then try windows_engine (env "HOLDSUP_BIN") (env "PATH") with Failure message -> failwith message
    else if env "HOLDSUP_BIN" = "" then "holdsup"
    else env "HOLDSUP_BIN"
  in
  let accept = List.concat_map (fun a -> [ "--accept"; a ]) accept in
  let paths = List.map (fun p -> if String.starts_with ~prefix:"-" p then "./" ^ p else p) paths in
  let arguments = Array.of_list ([ bin; "check"; "--json"; "--language"; "ocaml" ] @ accept @ paths) in
  (* Files, so that reading one can't wait for the other. *)
  let out = Filename.temp_file "holdsup" ".json" and err = Filename.temp_file "holdsup" ".txt" in
  let read file =
    let ic = open_in_bin file in
    Fun.protect ~finally:(fun () -> close_in ic) (fun () -> really_input_string ic (in_channel_length ic))
  in
  let out, err =
    Fun.protect ~finally:(fun () -> Sys.remove out; Sys.remove err) (fun () ->
        let here = Sys.getcwd () in
        let write file = Unix.openfile file [ Unix.O_WRONLY; Unix.O_TRUNC; Unix.O_CLOEXEC ] 0o600 in
        let nothing = Unix.openfile Filename.null [ Unix.O_RDONLY; Unix.O_CLOEXEC ] 0 and o = write out and e = write err in
        Sys.chdir (project ());
        let status =
          Fun.protect ~finally:(fun () -> Sys.chdir here; List.iter Unix.close [ nothing; o; e ]) (fun () ->
              match Unix.create_process bin arguments nothing o e with
              | pid -> snd (Unix.waitpid [] pid)
              | exception Unix.Unix_error _ -> Unix.WEXITED 127)
        in
        (* What a new process says when there is no such program. *)
        if status = Unix.WEXITED 127 then failwith "holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.";
        (read out, String.trim (read err)))
  in
  let report = try Json.read out with _ -> failwith ("holdsup stopped without a result: " ^ err) in
  let text name j = Json.(text (field name j)) in
  if Json.field "schema" report <> Json.Text "1" then failwith "this version of holdsup prints results that this package can't read";
  (match Json.(list (field "errors" report)) with
  | [] -> ()
  | errors -> failwith (String.concat "\n" (List.map (fun e -> Printf.sprintf "%s:%s: %s" (text "file" e) (text "line" e) (text "message" e)) errors)));
  (match report with
  | Json.Object o when List.mem_assoc "left_out" o && List.assoc "left_out" o <> Json.Text "0" ->
      failwith ("holdsup left out " ^ text "left_out" report ^ " proof files, so this would pass without them")
  | _ -> ());
  match Json.(list (field "results" report)) with
  | [] -> failwith "holdsup found no contracts"
  | results -> (
      (* What holdsup says about files that it didn't check. *)
      if err <> "" then prerr_endline err;
      let rule r = (text "id" r, fun () -> if Json.field "ok" r <> Json.Bool true then failwith (text "message" r)) in
      (* Here and not when somebody looks at the result, because nobody has to. *)
      match List.filter (fun r -> Json.field "ok" r <> Json.Bool true) results with
      | [] -> List.map rule results
      | wrong -> failwith (String.concat "\n" (List.map (fun r -> text "id" r ^ ": " ^ text "message" r) wrong)))
