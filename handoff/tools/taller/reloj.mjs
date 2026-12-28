// t.mjs motor.wasm receta que: segundos de cada cosa en el motor, un solo hilo
import { readFileSync } from 'node:fs';
const w = (await WebAssembly.instantiate(readFileSync(process.argv[2]), {})).instance.exports;
const call = (name, ...args) => { const flat = args.flatMap((a) => { if (typeof a === 'number') return [a]; const b = Buffer.from(a); if (!b.length) return [0, 0]; const p = w.sculta_alloc(b.length); new Uint8Array(w.memory.buffer, p, b.length).set(b); return [p, b.length]; }); w[name](...flat); return Buffer.from(new Uint8Array(w.memory.buffer, w.sculta_result_ptr(), w.sculta_result_len())); };
const id = w.sculta_session_new(), t0 = performance.now(), code = readFileSync(process.argv[3], 'utf8'); const said = JSON.parse(call('sculta_session_eval', id, code, 0, 1)).text; const t1 = performance.now(); const what = process.argv[4];
const h = /head=\(([-\d.]+),([-\d.]+),([-\d.]+)\)/.exec(said).slice(1).map(Number); const pic = (v, s) => call('sculta_session_export_view_png', id, '', s, v, 0);
if (what === 'figura') pic('iso@0,0,0.965,2', 640); else if (what === 'cara') pic(`iso@${h[0]},${h[1]},${(h[2] + 0.075).toFixed(3)},0.37`, 320); else if (what === 'cuatro') pic('quad', 900); else if (what === 'archivo') call('sculta_session_export', id, 'vrm', '', 0);
console.log(what, 'leer', ((t1 - t0) / 1000).toFixed(1), 'resto', ((performance.now() - t1) / 1000).toFixed(1));
