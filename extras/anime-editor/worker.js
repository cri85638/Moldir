// Runs Sculta's engine beside the page: a question comes in as JSON, an answer goes out as JSON and bytes.
let engine;
const enc = new TextEncoder(), dec = new TextDecoder();
/** The engine lies packed in the page. */
async function start() {
  const raw = Uint8Array.from(atob(WASM), (c) => c.charCodeAt(0)); WASM = null;
  const bin = await new Response(new Blob([raw]).stream().pipeThrough(new DecompressionStream('gzip'))).arrayBuffer();
  return (await WebAssembly.instantiate(bin, {})).instance.exports;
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
    const w = await (engine ??= start()), [said, data] = ask(w, q);
    postMessage({ n, said, data }, [data]);
  } catch (e) { postMessage({ n, error: String(e?.message ?? e) }); }
};
