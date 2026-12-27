# Which engine a library would start on Windows, for several languages. The function that decides also works elsewhere, so it is asked here.
# windows COMMAND...: the command reads lines `HOLDSUP_BIN|PATH` from WINDOWS, and prints `engine: ` and the program or the error for each.
windows() {
  mkdir -p "$dir/windows/script" "$dir/windows/program"
  for f in script/holdsup.cmd script/HOLDSUP.BAT program/holdsup.exe; do : > "$dir/windows/$f"; done
  # The real path, because some languages answer with that. On a Mac, the temporary folder is behind a link and has `//` in its name.
  w=$(cd "$dir/windows" && pwd -P)
  if command -v cygpath > /dev/null; then w=$(cygpath -m "$w"); fi
  WINDOWS="$w/script/holdsup.cmd|$w/program
$w/script/HOLDSUP.BAT|$w/program
$w/script/holdsup.cmd. .|$w/program
holdsup.cmd|$w/script
|$w/script;$w/program
|$w/script
$w/script/holdsup|$w/program
$w/program/holdsup|$w/script
$w/program/holdsup.exe|$w/script"
  export WINDOWS
  "$@" > "$dir/answers" 2>&1 || { cat "$dir/answers"; return 1; }
  # Elixir can write the letter of the drive another way, so the first character may differ.
  sed -n 's/.*engine: //p' "$dir/answers" | tr -d '\r' | tr '\\' / | sed "s|^.${w#?}/||" > "$dir/got"
  script='HOLDSUP_BIN has to be holdsup.exe itself, not a script'
  missing="holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is."
  printf '%s\n' "$script" "$script" "$script" "$script" program/holdsup.exe "$missing" "$missing" program/holdsup.exe program/holdsup.exe > "$dir/want"
  [ "$(cat "$dir/want")" = "$(cat "$dir/got")" ] || { cat "$dir/answers"; return 1; }
}
