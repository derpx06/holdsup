(* Linked after the proof files, which have declared their contracts by now. The protocol goes through the
   files that HOLDSUP_REQUESTS and HOLDSUP_REPLIES name. Standard output is for what the code prints. *)
let () = Holdsup.run ~root:Sys.argv.(1) (open_in_bin (Sys.getenv "HOLDSUP_REQUESTS")) (open_out_bin (Sys.getenv "HOLDSUP_REPLIES"))
