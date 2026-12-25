S=__S__; cd $S/baile; NODE_PATH=$S/banco/deps/node_modules $S/banco/deps/node_modules/.bin/esbuild page2.js --bundle --format=iife --log-level=error --outfile=page2.bundle.js
