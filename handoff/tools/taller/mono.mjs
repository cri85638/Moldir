// mono.mjs area[,area] [base] : touches every control of every page of some areas and tells what the engine or the page complains about.
import { open } from './ed.mjs';
const areas = process.argv[2].split(','), base = process.argv[3] ?? 'girl', { b, p, errors, wait } = await open({ quiet: 100 }); let n = 0; const bad = new Set();
await p.evaluate((base) => { const e = window.editor; e.stage.renderer.setAnimationLoop(null); return e.open({ v: 2, name: 'Mono', base, state: {}, bare: false }); }, base); await wait(50);
const settle = async (what) => { await p.evaluate(async () => { const e = window.editor; await e.settled(); await e.chain; }); const t = await p.evaluate(() => { const n = document.querySelector('#note'); return n.classList.contains('bad') ? n.textContent : ''; }); if (t) { if (!bad.has(t)) console.log('  QUEJA', what, '->', t.slice(0, 260)); bad.add(t); await p.evaluate(() => { window.editor.note(''); window.editor.go(-1); }); await p.evaluate(async () => { await window.editor.settled(); await window.editor.chain; }); } };
for (const a of areas) for (const g of await p.evaluate((a) => { window.editor.visit(a); return window.editor.area.pages.map((x) => x.id); }, a)) { if (process.argv[4] && !process.argv[4].split(',').includes(g)) continue;
  await p.evaluate(([a, g]) => window.editor.visit(a, g), [a, g]); await settle(`${a}/${g}`); if (g === 'mano') { await p.evaluate(async () => { await window.editor.hair.loosen(); window.editor.hair.chosen = new Set([1, 2]); window.editor.draw(); }); await settle('mechones'); }
  if (g === 'pintar') await p.evaluate(async () => { const e = window.editor; e.paint.on = 'top'; e.paint.add('top'); await e.settled(); });
  for (let round = 0; round < 2; round++) {
    const count = await p.evaluate(() => document.querySelectorAll('#panel button, #panel input, #panel select, #panel summary').length);
    for (let i = 0; i < Math.min(count, 130); i++) {
      const what = await p.evaluate(([i, round]) => {
        const all = document.querySelectorAll('#panel button, #panel input, #panel select, #panel summary'), x = all[i]; if (!x || x.disabled) return ''; const t = (x.textContent || x.title || x.getAttribute('aria-label') || x.closest('label')?.textContent || x.type || '').slice(0, 40);
        if (/Descargar|Guardar|Abrir|Cargar|Importar|Usar mi|Añadir desde|Tomar|Sin fondo|Grabar|Copiar|Eliminar|Quitar|Restablecer|Vaciar|Acercar$|Imagen/.test(t)) return round && /^(Quitar|Restablecer)$/.test(t) ? (x.click(), t) : '';
        if (x.tagName === 'INPUT') { const go = (n) => x.dispatchEvent(new Event(n, { bubbles: true })); if (x.type === 'range') { const lo = +x.min, hi = +x.max, v = [hi, lo, lo + (hi - lo) * 0.37][(i + round) % 3]; x.value = v; go('input'); go('change'); return `${t} = ${x.value}`; } if (x.type === 'color') { x.value = ['#c04060', '#4060c0'][round]; go('input'); go('change'); return t; } if (x.type === 'checkbox') { x.click(); return t; } return ''; }
        if (x.tagName === 'SELECT') { x.selectedIndex = (x.selectedIndex + 1 + round) % x.options.length; x.dispatchEvent(new Event('change', { bubbles: true })); return `${t} -> ${x.value}`; } x.click(); return t;
      }, [i, round]); if (!what) continue; n++; await settle(`${a}/${g}: ${what}`);
    }
  }
  console.log(`${a}/${g} hecho, ${n} toques`);
}
console.log(areas.join('+'), base, n, 'toques,', bad.size, 'quejas,', errors.length, 'errores'); await b.close();
