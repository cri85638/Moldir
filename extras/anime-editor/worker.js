// Runs Sculta's engine beside the page: a question comes in as JSON, an answer goes out as JSON and bytes.
let engine, unit; const told = new Set();
const enc = new TextEncoder(), dec = new TextDecoder();
/** The engine lies packed in the page. */
async function start() {
  if (!unit) { const raw = Uint8Array.from(atob(WASM), (c) => c.charCodeAt(0)); WASM = null; unit = await WebAssembly.compile(await new Response(new Blob([raw]).stream().pipeThrough(new DecompressionStream('gzip'))).arrayBuffer()); }
  return (await WebAssembly.instantiate(unit, {})).exports;
}
function ask(w, q) {
  const b = enc.encode(q), p = w.sculta_alloc(b.length); new Uint8Array(w.memory.buffer, p, b.length).set(b);
  w.sculta_studio(p, b.length); w.sculta_dealloc(p, b.length);
  const at = w.sculta_result_ptr(), n = w.sculta_result_len(), out = new Uint8Array(w.memory.buffer, at, n);
  if (w.sculta_result_is_err()) throw new Error(dec.decode(out));
  const long = new DataView(w.memory.buffer, at, 4).getUint32(0, true);
  return [JSON.parse(dec.decode(out.subarray(4, 4 + long))), out.slice(4 + long).buffer];
}
onmessage = async ({ data: { n, q } }) => {
  try {
    const w = await (engine ??= start()), [said, data] = ask(w, q); if (q.startsWith('{"do":"asset"')) told.add(q);
    postMessage({ n, said, data }, [data]);
  } catch (e) {
    // An engine that broke down is not to be trusted any more: another takes over, and hears again what the page had brought.
    const broke = e instanceof WebAssembly.RuntimeError; if (broke) engine = start().then((w) => { for (const q of told) ask(w, q); return w; });
    postMessage({ n, error: broke ? 'el motor se detuvo' : String(e?.message ?? e) });
  }
};
