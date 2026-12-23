#!/bin/bash
# Runs a step's script. If it fails, its last lines go into a note, which everybody can read. GitHub shows the log only to those who are logged in.
log=$(mktemp)
# Not just any `bash`: on Windows there are several.
"$BASH" -eo pipefail "$1" 2>&1 | tee "$log"
code=${PIPESTATUS[0]}
if [ "$code" != 0 ]; then
  # GitHub cuts a note at 4096 characters.
  said=$({ grep -aE "FAILED|panicked at|^error|^failed:|command not found" "$log" | tail -n 25 | cut -c1-200; echo "--- the last lines"; tail -n 15 "$log" | cut -c1-200; } | tail -c 3900)
  said=${said//'%'/%25} said=${said//$'\r'/}
  echo "::error title=exit $code::${said//$'\n'/%0A}"
fi
rm -f "$log"
exit "$code"
