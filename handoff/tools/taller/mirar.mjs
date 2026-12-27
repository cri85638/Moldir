import { open } from './ed.mjs';
const { b, p, errors, wait } = await open({ quiet: 300 });
await p.evaluate(() => window.editor.open({ v: 2, name: 'Aoi', base: 'girl', bare: false, state: { hair: { word: 'twin_tails', color: '#eec05a', tips: '#f29a86' }, top: { word: 'sweater' }, bottom: { word: 'skirt', color: '#7a3b4a', pattern: 'plaid' } } })); await wait(600);
await p.evaluate(() => window.editor.visit('ropa')); await wait(900);
await p.screenshot({ path: process.argv[2] }); console.log(errors.length, 'errores'); await b.close();
