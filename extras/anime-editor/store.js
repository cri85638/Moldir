// What stays between visits: the character at hand, the closet and how the page is set up.
const DB = 'sculta-anime', read = (k) => { try { return JSON.parse(localStorage.getItem(k)); } catch { return null; } }, write = (k, v) => { try { localStorage.setItem(k, JSON.stringify(v)); return true; } catch { return false; } };

export class Store {
  constructor() { this.db = new Promise((yes) => { try { const q = indexedDB.open(DB, 1); q.onupgradeneeded = () => { q.result.createObjectStore('own'); q.result.createObjectStore('closet', { keyPath: 'id' }); }; q.onsuccess = () => yes(q.result); q.onerror = q.onblocked = () => yes(null); } catch { yes(null); } }); }
  async run(name, mode, act) { const db = await this.db; if (!db) return undefined; return new Promise((yes) => { try { const t = db.transaction(name, mode), q = act(t.objectStore(name)); t.oncomplete = () => yes(q.result); t.onerror = t.onabort = () => yes(undefined); } catch { yes(undefined); } }); }
  /** The character of the last visit, also as earlier editors kept it. */
  async load() {
    const own = await this.run('own', 'readonly', (s) => s.get('doc')); if (own) return own; const old = read(DB); if (!old) return null; if (old.v) return old;
    return { ...old, pose: { turns: read('sculta-anime-pose') ?? {} } };
  }
  keep(doc) { this.wait = doc; clearTimeout(this.timer); this.timer = setTimeout(() => this.flush(), 350); this.guard ??= addEventListener('pagehide', () => this.flush()) ?? true; }
  async flush() { clearTimeout(this.timer); const doc = this.wait; if (!doc) return; this.wait = null; const plain = JSON.parse(JSON.stringify(doc)); if (await this.run('own', 'readwrite', (s) => s.put(plain, 'doc')) === undefined) write(DB, plain); }
  look(v) { if (v) return write('sculta-anime-hair', v); return { on: false, toon: 0, airy: 1, shine: 1, ...read('sculta-anime-hair') }; }
  size(v) { if (v) return write('sculta-anime-size', v); return read('sculta-anime-size') ?? {}; }
  async closet() { return (await this.run('closet', 'readonly', (s) => s.getAll())) ?? read('sculta-anime-closet') ?? []; }
  async hangUp(item) { const plain = JSON.parse(JSON.stringify(item)); if (await this.run('closet', 'readwrite', (s) => s.put(plain)) === undefined) write('sculta-anime-closet', [...(read('sculta-anime-closet') ?? []).filter((x) => x.id !== item.id), plain]); }
  async takeOut(id) { await this.run('closet', 'readwrite', (s) => s.delete(id)); write('sculta-anime-closet', (read('sculta-anime-closet') ?? []).filter((x) => x.id !== id)); }
}
