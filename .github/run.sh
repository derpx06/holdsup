#!/bin/bash
# Runs a step's script. If it fails, notes say why, and everybody can read those. GitHub shows the log only to people who are logged in.
log=$(mktemp)
# Not just any `bash`: on Windows there are several.
"$BASH" -eo pipefail "$1" 2>&1 | tee "$log"
code=${PIPESTATUS[0]}
note() {
  local said=${1//'%'/%25}
  echo "::error title=$2::${said//$'\n'/%0A}"
}
if [ "$code" != 0 ]; then
  # Without colors and Windows' line ends.
  sed -E $'s/\x1b\\[[0-9;]*m//g; s/\r$//' "$log" | cut -c1-600 > "$log.plain"
  grep -aE -A6 "^FAIL|^not ok|^SKIPPED|panicked at|^error|^failed:|command not found|not-run" "$log.plain" | grep -avE '^--$|^ok |^test .* ok$' > "$log.why" || true
  # GitHub cuts a note at 4096 bytes, and shows ten for a step.
  for i in 0 1 2 3 4 5 6; do
    part=$(tail -c +$((i * 3800 + 1)) "$log.why" | head -c 3800)
    [ -z "$part" ] || note "$part" "exit $code, why ($((i + 1)))"
  done
  note "$(tail -n 25 "$log.plain" | tail -c 3800)" "exit $code, the last lines"
fi
rm -f "$log" "$log.plain" "$log.why"
exit "$code"
