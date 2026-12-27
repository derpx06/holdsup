#!/bin/bash
# run.sh SCRIPT: runs a step's script. If it fails, notes say why, and everybody can read those. GitHub shows the log only to people who
# are logged in. It shows ten notes for a step, and cuts each at 4096 bytes. NOTES says how many parts of the reasons to show at most.
if [ "${RUNNER_OS:-}" = Windows ]; then
  # Git's shell puts its own programs first, and its Perl comes without the usual modules. In every other shell it's this one.
  PATH=/c/Strawberry/perl/bin:$PATH
fi
log=$(mktemp)
# Not just any `bash`: on Windows there are several.
"$BASH" -eo pipefail "$1" 2>&1 | tee "$log"
code=${PIPESTATUS[0]}
note() {
  local said=${1:-It said nothing.} title=${2//,/%2C}
  said=${said//'%'/%25}
  # On a line of its own, or GitHub doesn't take it for a note. What ran may have stopped in the middle of one.
  printf '\n%s\n' "::error title=${title//:/%3A}::${said//$'\n'/%0A}"
}
if [ "$code" != 0 ]; then
  export LC_ALL=C
  # Without colors and Windows' line ends.
  sed -E $'s/\x1b\\[[0-9;]*m//g; s/\r$//' "$log" | cut -c1-600 > "$log.plain"
  # These lines and some after them, more where a list follows.
  awk '
    /panicked at|^WRONG/ { left = 60 }
    /^FAIL|^not ok|^SKIPPED|^error|^failed:|command not found|not-run/ { if (left < 7) left = 7 }
    left > 0 && !/^ok |^ok: |^test .* ok$/ { print }
    { left-- }
  ' "$log.plain" > "$log.why"
  for ((i = 0; i < ${NOTES:-7}; i++)); do
    part=$(tail -c +$((i * 3800 + 1)) "$log.why" | head -c 3800)
    [ -z "$part" ] || note "$part" "exit $code, why ($((i + 1)))${ABOUT:+, $ABOUT}"
  done
  note "$(tail -n 25 "$log.plain" | tail -c 3800)" "exit $code, the last lines${ABOUT:+, $ABOUT}"
fi
rm -f "$log" "$log.plain" "$log.why"
exit "$code"
