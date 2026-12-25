S=__S__; cd $S/baile; NODE_PATH=$S/banco/deps/node_modules $S/banco/deps/node_modules/.bin/esbuild page2.js --bundle --format=iife --log-level=error --outfile=page2.bundle.js || exit 1
for a in shy dance; do for o in 0 1; do echo "$a $(ACT=$a SOLID=$o node jump.mjs)"; done; ACT=$a SOLO=1 node mide.mjs iris.vrm 0.25; done
