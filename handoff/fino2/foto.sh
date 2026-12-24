#!/bin/bash
S=__S__; cd $S/deps && NODE_PATH=$S/deps/node_modules ./node_modules/.bin/esbuild $S/fino2/foto.js --bundle --format=iife --log-level=error --outfile=$S/fino2/foto.bundle.js && timeout ${T:-115} node $S/fino2/foto.mjs "$1"
