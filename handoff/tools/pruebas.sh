#!/bin/bash
# pruebas.sh  -> las de personajes, en paralelo; resumen de lo que falla
S=__S__; cd __REPO__
cargo test -p sculta-anime --test character --config 'profile.test.opt-level=2' --config 'profile.dev.opt-level=2' "$@" > $S/test1.log 2>&1; grep -a -A3 "panicked at" $S/test1.log | sort -u | cut -c1-400 | grep -v "RUST_BACKTRACE\|^--"; grep -a "test result\|^error" $S/test1.log
