#!/usr/bin/env bash
S=__S__; o=$1; v=$2; shift 2; a=(); for k in "$@"; do a+=("wear bikini_top kind=${ARRIBA:-sport} | wear bikini_bottom kind=$k ${EXTRA:-} | wear barefoot"); done; $S/pl.sh $o $v woman "${a[@]}"
