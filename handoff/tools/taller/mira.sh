#!/usr/bin/env bash
# mira.sh : compila el laboratorio y para si falla; borra las imagenes viejas
S=__S__; rm -f $S/v[1-9].png; cd $S/lab; e=$(cargo build --release --example foto 2>&1 | grep -E "^error" -A9 | head -50); [ -z "$e" ] || { echo "$e"; exit 1; }
