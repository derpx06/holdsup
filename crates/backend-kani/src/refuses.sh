#!/bin/sh
# Stands in for the compiler, answers Cargo's questions, and compiles nothing.
for a in "$@"; do
    case $a in --out-dir | --out-dir=*) exit 1 ;; esac
done
exec "$@"
