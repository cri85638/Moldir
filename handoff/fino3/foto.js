import { make, still, THREE, act, blow } from './fino.js';
const r = new THREE.WebGLRenderer({ antialias: false, preserveDrawingBuffer: true }); let api;
window.load = async (url, o) => { api = await make(r, url, o); window.hold('quieto', 0); return api.kinds; };
window.hold = (kind, t) => { const v = api.vrm; act(v, 0, kind); v.update(1 / 60); v.springBoneManager.reset(); for (let i = 0; i < 40; i++) { act(v, 0, kind); v.update(1 / 60); } for (let i = 1; i <= t * 60; i++) { blow(v, act(v, i / 60, kind), i / 60); v.update(1 / 60); } v.scene.updateMatrixWorld(true); };
window.shot = (mode, o) => { api.set(mode); const hd = api.vrm.humanoid.getRawBoneNode('head').getWorldPosition(new THREE.Vector3()); return still(r, api, { ...o, at: [hd.x + (o.dx ?? 0), hd.y + (o.dy ?? 0.07), hd.z + (o.dz ?? 0)] }).toDataURL('image/png'); };

window.step = (k, t, dt) => { const v = api.vrm, n = Math.round(dt * 60); for (let i = 1; i <= n; i++) { const x = t + i / 60; blow(v, act(v, x, k), x); v.update(1 / 60); } v.scene.updateMatrixWorld(true); };
window.isReady = true;
