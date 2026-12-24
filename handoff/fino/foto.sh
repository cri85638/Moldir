#!/bin/bash
S=__S__; cd $S/deps && NODE_PATH=$S/deps/node_modules ./node_modules/.bin/esbuild $S/fino/foto.js --bundle --format=iife --log-level=error --outfile=$S/fino/foto.bundle.js && timeout ${T:-115} node $S/fino/foto.mjs "$1"
