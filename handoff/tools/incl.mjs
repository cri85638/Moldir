// incl.mjs archivo.cpuprofile filtro [n]: tiempo de cada función con lo que llama
import { readFileSync } from 'node:fs'; const p = JSON.parse(readFileSync(process.argv[2])), by = new Map(p.nodes.map((n) => [n.id, n])), up = new Map(); p.nodes.forEach((n) => (n.children ?? []).forEach((c) => up.set(c, n.id)));
const own = new Map(); p.samples.forEach((s, i) => own.set(s, (own.get(s) ?? 0) + p.timeDeltas[i])); const incl = new Map();
for (const [id, t] of own) { const seen = new Set(); for (let n = id; n !== undefined; n = up.get(n)) { const k = by.get(n).callFrame.functionName; if (!seen.has(k)) { seen.add(k); incl.set(k, (incl.get(k) ?? 0) + t); } } }
const short = (k) => k.replace(/^_R\w*?sculta_/, '').replace(/Nt?C\w{13}_\d+/g, '').slice(0, 130);
[...incl].filter(([k]) => k.includes(process.argv[3] ?? '')).sort((a, b) => b[1] - a[1]).slice(0, +(process.argv[4] ?? 40)).forEach(([k, t]) => console.log((t / 1e6).toFixed(2), short(k)));
