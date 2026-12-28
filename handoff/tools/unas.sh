#!/bin/bash
# t.sh archivo [filtro…]: corre pruebas de sculta-anime, cada una en su proceso, 4 a la vez
cd __REPO__; f=$1; shift
exe=$(cargo test --profile ci -p sculta-anime --test $f --no-run 2>&1 | sed -n 's/.*Executable.*(\(.*\))$/\1/p'); exe=__REPO__/$exe; cd crates/sculta-anime
if [ $# -eq 0 ]; then set -- $($exe --list 2>/dev/null | sed -n 's/: test$//p'); fi
printf '%s\n' "$@" | xargs -P 4 -I{} bash -c 's=$(date +%s); o=$("$0" "$1" --test-threads 1 2>&1); c=$?; echo "$([ $c = 0 ] && echo ok || echo FALLA) $(( $(date +%s)-s ))s $1"; [ $c = 0 ] || echo "$o" | grep -E "panicked" -A4' "$exe" {}
