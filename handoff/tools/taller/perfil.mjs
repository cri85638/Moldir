// perfil.mjs engine.wasm kind : repeats one change; run with --cpu-prof
import { readFileSync } from 'node:fs';
const w = (await WebAssembly.instantiate(readFileSync(process.argv[2]), {})).instance.exports, enc = new TextEncoder(), dec = new TextDecoder();
const ask = (q) => { const b = enc.encode(JSON.stringify(q)), p = w.sculta_alloc(b.length); new Uint8Array(w.memory.buffer, p, b.length).set(b); w.sculta_studio(p, b.length); w.sculta_dealloc(p, b.length); if (w.sculta_result_is_err()) throw new Error(dec.decode(new Uint8Array(w.memory.buffer, w.sculta_result_ptr(), w.sculta_result_len()))); };
const part = { ojos: (i) => ['eyes', '', { gap: 1 + 0.001 * i }], falda: (i) => ['wear', 'skirt', { color: `#80${(80 + i).toString(16)}20` }], pelo: (i) => ['hair', '', { color: `#80${(80 + i).toString(16)}20` }], cuerpo: (i) => ['body', '', { waist: 0.95 + 0.001 * i }] }[process.argv[3]];
const make = (i) => ask({ do: 'make', base: 'girl', parts: [part(i)] }); make(0); make(1); const t = performance.now(); for (let i = 2; i < 12; i++) make(i); console.log(process.argv[3], ((performance.now() - t) / 10).toFixed(0), 'ms');
