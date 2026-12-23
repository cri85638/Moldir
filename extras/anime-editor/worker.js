// Runs Sculta's engine: a recipe comes in, a .vrm goes out.
let engine;
const enc = new TextEncoder(), dec = new TextDecoder();
const start = async () => { const bin = Uint8Array.from(atob(WASM), (c) => c.charCodeAt(0)); WASM = null; return (await WebAssembly.instantiate(bin, {})).instance.exports; };
onmessage = async ({ data }) => {
  try {
    const w = await (engine ??= start());
    const put = (s) => { const b = enc.encode(s), p = w.sculta_alloc(b.length); new Uint8Array(w.memory.buffer, p, b.length).set(b); return [p, b.length]; };
    const take = () => { const out = new Uint8Array(w.memory.buffer, w.sculta_result_ptr(), w.sculta_result_len()).slice(); if (w.sculta_result_is_err()) throw new Error(dec.decode(out)); return out; };
    const id = w.sculta_session_new();
    try {
      const code = put(data); w.sculta_session_eval(id, ...code, 0, 1); w.sculta_dealloc(...code);
      const said = JSON.parse(dec.decode(take()));
      const ext = put('vrm'); w.sculta_session_export(id, ...ext, 0, 0, 0); w.sculta_dealloc(...ext);
      const file = take().buffer;
      postMessage({ file, warn: said.warnings?.[0] }, [file]);
    } finally { w.sculta_session_free(id); }
  } catch (e) { postMessage({ error: String(e.message ?? e) }); }
};
