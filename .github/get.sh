#!/bin/bash
# get.sh URL SHA256: downloads a file into this folder, and fails if it is another one than expected.
set -eu
file=${1##*/}
file=${file#sha256:}
# GitHub's registry, where Homebrew has its files, wants a login that everybody can use.
case $1 in https://ghcr.io/*) login=(--header "Authorization: Bearer QQ==") ;; *) login=() ;; esac
curl --fail --silent --show-error --location --proto '=https' --retry 5 ${login[@]+"${login[@]}"} -o "$file" "$1"
echo "$2  $file" > "$file.sum"
if command -v sha256sum > /dev/null; then sha256sum -c "$file.sum"; else shasum -a 256 -c "$file.sum"; fi
