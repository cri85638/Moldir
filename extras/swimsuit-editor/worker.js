// Runs Sculta's engine: the character is made once, then every change is one line on top of it.
let engine, id = 0, made = 0;
const enc = new TextEncoder(), dec = new TextDecoder();
const start = async () => { const bin = Uint8Array.from(atob(WASM), (c) => c.charCodeAt(0)); WASM = null; return (await WebAssembly.instantiate(bin, {})).instance.exports; };
onmessage = async ({ data }) => {
  try {
    const w = await (engine ??= start());
    const put = (s) => { const b = enc.encode(s), p = w.sculta_alloc(b.length); new Uint8Array(w.memory.buffer, p, b.length).set(b); return [p, b.length]; };
    const take = () => { const out = new Uint8Array(w.memory.buffer, w.sculta_result_ptr(), w.sculta_result_len()).slice(); if (w.sculta_result_is_err()) throw new Error(dec.decode(out)); return out; };
    const run = (code) => { const c = put(code); w.sculta_session_eval(id, ...c, 0, 1); w.sculta_dealloc(...c); take(); };
    // A session remembers all its steps, so it is begun anew now and then.
    if (!made || made > 24) { if (made) w.sculta_session_free(id); made = 0; id = w.sculta_session_new(); run(RECIPE); made = 1; }
    if (!data) { postMessage({ awake: true }); return; }
    run(data); made += 1;
    const ext = put('vrm'); w.sculta_session_export(id, ...ext, 0, 0, 0); w.sculta_dealloc(...ext);
    const file = take().buffer;
    postMessage({ file }, [file]);
  } catch (e) { postMessage({ error: String(e.message ?? e) }); }
};
