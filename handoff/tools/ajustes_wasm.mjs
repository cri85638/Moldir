// node ajustes_wasm.mjs [procesos]   cada control del editor a sus dos topes, en las cuatro bases, en el motor wasm: errores y tiempos. Sin navegador ni imagenes.
import { readFileSync } from 'node:fs'; import { Worker, isMainThread, parentPort, workerData } from 'node:worker_threads'; import { execFileSync } from 'node:child_process';
const R = '__REPO__';
if (isMainThread) {
  const M = JSON.parse(execFileSync('cargo', ['run', '-q', '--profile', 'ci', '-p', 'sculta-anime', '--example', 'measures'], { cwd: R, encoding: 'utf8', maxBuffer: 1e8 })), jobs = [];
  for (const b of Object.keys(M)) { for (const [p, ks] of Object.entries(M[b].limits)) for (const [k, r] of Object.entries(ks)) if (r) for (const v of r) jobs.push([b, `${p}(${k}=${v})`]);
    for (const p of ['body', 'eyes', 'lashes', 'brows', 'hair']) for (const w of Object.keys(M[b][p])) if (w) jobs.push([b, `${p}("${w}")`]); for (const w of Object.keys(M[b].wear)) jobs.push([b, `wear("${w}")`]); }
  const n = +(process.argv[2] ?? 4); let i = 0, done = 0, errs = [], ms = {}; const t0 = Date.now();
  // Por base, para que cada proceso aproveche lo ya pintado como en el editor.
  await Promise.all(Array.from({ length: n }, (_, k) => new Promise((ok) => { const w = new Worker(new URL(import.meta.url), { workerData: 0 }), own = jobs.filter((_, j) => Math.floor(j * n / jobs.length) === k); let c = 0; const next = () => c < own.length ? w.postMessage(own[c++]) : (w.terminate(), ok()); w.on('message', ([j, t, e]) => { done++; if (e) errs.push(j.join(' ') + ': ' + e); const g = j[1].split('(')[0]; (ms[g] ??= []).push(t); next(); }); next(); })));
  console.log(`${done} ajustes en ${((Date.now() - t0) / 1000).toFixed(0)} s; errores ${errs.length}`, errs.slice(0, 8)); for (const [g, l] of Object.entries(ms)) { l.sort((a, b) => a - b); console.log(`  ${g.padEnd(8)} mediana ${l[l.length >> 1].toFixed(0)} ms, peor ${l.at(-1).toFixed(0)} ms (${l.length})`); }
} else {
  const w = (await WebAssembly.instantiate(readFileSync(R + '/wasm/sculta.wasm'), {})).instance.exports, enc = new TextEncoder(), dec = new TextDecoder();
  const put = (s) => { const b = enc.encode(s), p = w.sculta_alloc(b.length); new Uint8Array(w.memory.buffer, p, b.length).set(b); return [p, b.length]; }, take = () => { const o = new Uint8Array(w.memory.buffer, w.sculta_result_ptr(), w.sculta_result_len()).slice(); if (w.sculta_result_is_err()) throw new Error(dec.decode(o)); return o; };
  parentPort.on('message', (j) => { const t = performance.now(); let e = null; const id = w.sculta_session_new(); try { const c = put(`x = character("${j[0]}", [${j[1]}])`); w.sculta_session_eval(id, ...c, 0, 1); w.sculta_dealloc(...c); take(); const x = put('vrm'); w.sculta_session_export(id, ...x, 0, 0, 0); w.sculta_dealloc(...x); if (take().length < 1e6) e = 'archivo corto'; } catch (q) { e = String(q.message).slice(0, 160); } finally { w.sculta_session_free(id); } parentPort.postMessage([j, performance.now() - t, e]); });
}
