#!/bin/sh
# Notes how Cargo calls the compiler, next to what the compiler makes.
# The code must not find holdsup in its environment.
own=${0%/*}/environment.sh
. "$own"
out= name= extra= before=
for a in "$@"; do
    case $before in --out-dir) out=$a ;; --crate-name) name=$a ;; esac
    case $a in extra-filename=*) extra=${a#extra-filename=} ;; -Cextra-filename=*) extra=${a#-Cextra-filename=} ;; esac
    before=$a
done
if [ -n "$out" ]; then
    { pwd -P && printf '%s\n' "$@"; } > "$out/lib$name$extra.args" && env -0 > "$out/lib$name$extra.env"
fi
# Kani's option `--verbose`, which shows what it asks of CBMC, also makes its compiler log more, and that crashes for some code.
proofs=
for a in "$@"; do
    shift
    case $a in *--reachability=harnesses*) proofs=1 ;; esac
    case $a in -Cllvm-args=*--log-level=info*) a="${a%%--log-level=info*}--log-level=warn${a#*--log-level=info}" ;; esac
    set -- "$@" "$a"
done
# Also writes down everything that the proofs get to, see mir.rs.
[ -z "$proofs" ] || set -- "$@" --emit=mir
case $name in
build_script_*)
    # Cargo starts build scripts itself, so a small program goes in between.
    "$@" || exit
    made=$out/$name$extra
    if [ -f "$made" ]; then
        quoted() { printf "'"; printf %s "$1" | sed "s/'/'\\\\''/g"; printf "'"; }
        mv -f "$made" "$made.real"
        printf '#!/bin/sh\n. %s\nexec %s "$@"\n' "$(quoted "$own")" "$(quoted "$made.real")" > "$made"
        chmod 755 "$made"
    fi
    ;;
*) exec "$@" ;;
esac
