// The engine as the page sees it: questions with an answer to wait for.
export class Engine {
  constructor(source) {
    this.worker = new Worker(URL.createObjectURL(new Blob([source], { type: 'text/javascript' }))); this.count = 0; this.open = new Map();
    this.worker.onmessage = ({ data }) => { const o = this.open.get(data.n); this.open.delete(data.n); if (data.error !== undefined) o.no(new Error(data.error)); else o.yes(data); };
    this.worker.onerror = (e) => { for (const o of this.open.values()) o.no(new Error(e.message)); this.open.clear(); };
  }
  ask(q) { return new Promise((yes, no) => { const n = ++this.count; this.open.set(n, { yes, no }); this.worker.postMessage({ n, q: JSON.stringify(q) }); }); }
}
/** One question of a kind at a time: what comes in while one is open is put together and asked next. */
export class Stream {
  constructor(engine, join, done) { Object.assign(this, { engine, join, done, next: null, busy: false }); this.idle = Promise.resolve(); }
  push(q) { this.next = this.next ? this.join(this.next, q) : q; if (!this.busy) this.idle = this.run(); return this.idle; }
  async run() { this.busy = true; try { while (this.next) { const q = this.next; this.next = null; this.done(await this.engine.ask(q), q); } } finally { this.busy = false; } }
}
/** Numbers of an answer, from where it says they lie. */
export const floats = (data, [at, n]) => new Float32Array(data, at, n / 4);
export const whole = (data, [at, n]) => new Uint32Array(data, at, n / 4);
export const bytes = (data, [at, n]) => new Uint8Array(data, at, n);
