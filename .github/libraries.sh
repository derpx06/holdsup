#!/bin/bash
# libraries.sh PART PARTS: uses every library as a project would. In several parts, because GitHub shows only ten notes for a step.
set -u
bad='' i=0
for t in tests/*/library/run.sh; do
  i=$((i + 1))
  [ $((i % $2)) = "$1" ] || continue
  language=${t#tests/} language=${language%%/*}
  echo "== $language"
  start=$SECONDS code=0
  # 77: a tool for this language is not on the machine. That is only fine where docs/LANGUAGE_SUPPORT.md says so.
  printf '%s\n' "code=0; sh $t || code=\$?" "case \"\$code: \$HOLDSUP_EXPECT \" in 77:*' $language '*) echo '$language has to run here (not-run)'; exit 1 ;; 77:*) echo 'left out'; exit 0 ;; esac" 'exit $code' > "$RUNNER_TEMP/library.sh"
  NOTES=1 ABOUT=$language bash .github/run.sh "$RUNNER_TEMP/library.sh" || bad="$bad $language"
  echo "== $language: $((SECONDS - start)) s"
done
[ -z "$bad" ] || { echo "::error title=libraries that failed::$bad"; exit 1; }
