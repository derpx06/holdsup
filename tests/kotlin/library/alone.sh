# For languages whose runner compiles all code of a project together: the folders in "$dir/project" have the same function several times.
# alone NAME...: goes to "$dir/work", which has these files of the project and the folder $PROOFS, and what the tools made before.
alone() {
  mkdir -p "$dir/work"
  cd "$dir/work"
  find . -mindepth 1 -maxdepth 1 ! -name build ! -name _build ! -name target ! -name '.*' -exec rm -rf {} +
  # Not -r: on a Mac, that makes a folder of a link to one.
  for part in "$@"; do cp -R "$dir/project/$part" ./; done
  [ -e "./$PROOFS" ] || { mkdir -p "$(dirname "./$PROOFS")" && cp -R "$dir/project/$PROOFS" "./$PROOFS"; }
}
