#!/bin/bash
# vrms.sh  -> escribe S/ha/*.vrm de los peinados de hairs.txt y empaqueta el medidor
S=__S__; cd $S/lab && cargo build --release 2>&1 | grep -E "^(warning|error)" -A6 | head -30
ONLY=${1:-bob,short,long,hime,wavy,spiky,messy,ponytail,twin,lowtwin,buns} VRM=1 SIZE=64 ./target/release/lab ${CAST:-hairs.txt} ../ha bust:0
cd $S/deps && NODE_PATH=$S/deps/node_modules ./node_modules/.bin/esbuild $S/tools/choque.js --bundle --format=iife --log-level=error --outfile=$S/tools/choque.bundle.js
