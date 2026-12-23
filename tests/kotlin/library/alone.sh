# For languages whose runner compiles all code of a project together: the folders in "$dir/project" have the same function several times.
# alone NAME...: goes to "$dir/work", which has these files of the project and the folder $PROOFS, and what the tools made before.
alone() {
  mkdir -p "$dir/work"
  cd "$dir/work"
  find . -mindepth 1 -maxdepth 1 ! -name build ! -name _build ! -name target ! -name '.*' -exec rm -rf {} +
  for part in "$@"; do cp -r "$dir/project/$part" ./; done
  [ -e "./$PROOFS" ] || { mkdir -p "$(dirname "./$PROOFS")" && cp -r "$dir/project/$PROOFS" "./$PROOFS"; }
}
