// perfil.mjs motor.wasm hacer|foto|archivo : para node --cpu-prof
import { readFileSync } from 'node:fs';
const unit = await WebAssembly.compile(readFileSync(process.argv[2])), w = (await WebAssembly.instantiate(unit, {})).exports, enc = new TextEncoder(), dec = new TextDecoder();
const ask = (o) => { const b = enc.encode(JSON.stringify(o)), p = w.sculta_alloc(b.length); new Uint8Array(w.memory.buffer, p, b.length).set(b); w.sculta_studio(p, b.length); w.sculta_dealloc(p, b.length); const at = w.sculta_result_ptr(), n = w.sculta_result_len(), out = new Uint8Array(w.memory.buffer, at, n); if (w.sculta_result_is_err()) throw new Error(dec.decode(out)); };
const parts = [['wear', 'hoodie', {}], ['wear', 'pants', {}]], what = process.argv[3], t = performance.now();
if (what === 'hacer') ask({ do: 'make', base: 'man', parts }); else if (what === 'foto') ask({ do: 'take', base: 'man', parts, joints: [], eye: [0, 0.3, 4], at: [0, 0, 0], lens: 30, w: 700, h: 1000 }); else if (what === 'archivo') { ask({ do: 'make', base: 'man', parts }); ask({ do: 'file', base: 'man', parts, name: 'x' }); } else { ask({ do: 'make', base: 'man', parts }); ask({ do: 'hang' }); const at = []; for (let i = 0; i < 200; i++) at.push(1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0); }
console.log(what, ((performance.now() - t) / 1000).toFixed(1), 's');
