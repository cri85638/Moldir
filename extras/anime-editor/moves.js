// What a figure does while its springs are looked at. act(vrm, t, kind, arms) sets the pose of a moment, with arms
// that hang `arms` radians below the shoulders and legs that swing no further than `step`; returns wind.
export const ACTS = { quieto: 4, girar: 6.4, cabeza: 4, asentir: 4, caminar: 3, correr: 3, saltar: 3, brazos: 6, agacharse: 5, viento: 5 };
const ss = (a, b, t) => { t = Math.min(1, Math.max(0, (t - a) / (b - a))); return t * t * (3 - 2 * t); }, mix = (a, b, t) => a + (b - a) * t;
export function act(vrm, t, kind, arms = 1.2, step = 9) {
  vrm.humanoid.resetNormalizedPose();
  const bn = (n, x, y, z) => vrm.humanoid.getNormalizedBoneNode(n)?.rotation.set(x, y, z), g = vrm.scene, br = Math.sin(t * 1.7);
  let yaw = 0, hy = 0, hx = 0, hz = 0, w = 0, sx = 0.01 * br, px = 0, py = 0;
  let la = [0.05, 0, -arms], ra = [0.05, 0, arms], le = [0, -0.18, 0], re = [0, 0.18, 0], ul = 0, ur = 0, kl = 0, kr = 0;
  if (kind === 'quieto') { hy = 0.10 * Math.sin(t * 0.7); hz = 0.04 * Math.sin(t * 0.9); }
  if (kind === 'girar') { const c = t % 3.2, k = ss(0, 0.65, c) - ss(1.6, 2.25, c); yaw = mix(-0.75, 0.75, k); hy = 0.25 * Math.sin(Math.PI * k) * (c < 1.6 ? 1 : -1); }
  if (kind === 'cabeza') hy = 0.60 * Math.sin(t * 4.2) * ss(0, 0.5, t % 4) * (1 - ss(3, 3.8, t % 4));
  if (kind === 'asentir') { hx = 0.42 * Math.sin(t * 3.1); hz = 0.22 * Math.sin(t * 1.55); }
  if (kind === 'caminar' || kind === 'correr') { const run = kind === 'correr', p = t * (run ? 10 : 5.6), a = Math.min(run ? 0.75 : 0.42, step); ul = a * Math.sin(p); ur = -ul; kl = a * 1.4 * Math.max(0, Math.cos(p)); kr = a * 1.4 * Math.max(0, -Math.cos(p)); la[1] = a * Math.sin(p); ra[1] = a * Math.sin(p); if (run) { le = [0, -1.3, 0]; re = [0, 1.3, 0]; sx = 0.12; } py = (run ? 0.045 : 0.018) * Math.abs(Math.cos(p)); px = 0.012 * Math.cos(p); hz = 0.03 * Math.cos(p); yaw = 0.05 * Math.sin(p); }
  if (kind === 'saltar') { const c = t % 1.5; const j = c < 0.35 ? -0.05 * Math.sin(Math.PI * c / 0.35) : c < 0.95 ? 0.15 * Math.sin(Math.PI * (c - 0.35) / 0.6) : -0.045 * Math.sin(Math.PI * Math.min(1, (c - 0.95) / 0.3)); py = j; const b = Math.max(0, -j) * 9; ul = ur = -b; kl = kr = 2 * b; la[2] += Math.max(0, j) * 2.6; ra[2] -= Math.max(0, j) * 2.6; }
  if (kind === 'brazos') { const k = ss(0.2, 1.4, t) - ss(4.4, 5.6, t), f = ss(2, 3, t) - ss(3.2, 4.2, t); la[2] = mix(-arms, 0.9, k * (1 - f)) + f * 1.0 * k; ra[2] = -la[2]; la[1] = -1.1 * f; ra[1] = 1.1 * f; hy = 0.2 * Math.sin(t * 2); }
  if (kind === 'agacharse') { const k = ss(0.3, 1.5, t) - ss(3, 4.4, t); sx = 0.55 * k; hx = 0.30 * k; hy = 0.3 * k * Math.sin(t * 2.5); }
  if (kind === 'viento') { w = 1; hy = -0.15; hz = -0.03; }
  // The foot behind pushes off over its toes, the one in front lands on its heel.
  if (kind === 'caminar' || kind === 'correr') for (const [s, u] of [['left', ul], ['right', ur]]) { const off = Math.max(0, u); bn(`${s}Foot`, 0.9 * off - 0.35 * Math.max(0, -u), 0, 0); bn(`${s}Toes`, -0.95 * off, 0, 0); }
  g.position.set(px, py, 0); g.rotation.y = yaw; bn('hips', 0, 0, 0); bn('spine', sx * 0.5, 0, 0); bn('chest', sx * 0.5, 0, 0); bn('neck', hx * 0.4, hy * 0.35, hz * 0.4); bn('head', hx * 0.6, hy * 0.65, hz * 0.6);
  bn('leftUpperArm', ...la); bn('rightUpperArm', ...ra); bn('leftLowerArm', ...le); bn('rightLowerArm', ...re); bn('leftUpperLeg', ul, 0, 0); bn('rightUpperLeg', ur, 0, 0); bn('leftLowerLeg', kl, 0, 0); bn('rightLowerLeg', kr, 0, 0);
  return w;
}
/** How far arms can hang down before the hands touch wide hips or a skirt. Asked of a figure at rest. */
export function hang(vrm) {
  const at = (n) => vrm.humanoid.getRawBoneNode(n).getWorldPosition(vrm.scene.position.clone()), s = at('leftUpperArm'), h = at('leftHand'), long = h.x - s.x, wide = new Map();
  vrm.scene.traverse((o) => { if (!o.isMesh || !/^(skirt|trousers)$/.test([o.material].flat()[0].name)) return; const p = o.geometry.attributes.position; for (let i = 0; i < p.count; i++) { const k = Math.round(p.getY(i) * 50); wide.set(k, Math.max(wide.get(k) ?? 0, Math.abs(p.getX(i)))); } });
  const clear = (a) => [0, 0.08, 0.15].every((f) => { const y = s.y - (long + f) * Math.sin(a), k = Math.round(y * 50); return s.x + (long + f) * Math.cos(a) > Math.max(...[-2, -1, 0, 1, 2].map((d) => wide.get(k + d) ?? 0)) + 0.022; });
  let a = 1.2; while (a > 0.8 && !clear(a)) a -= 0.02; return a;
}
/** How far a leg can swing to either side in what it wears: in a long narrow skirt nobody takes long steps. Asked of
 * a figure at rest. The way round the cloth has to do for both legs, which stand the further apart the lower it is. */
export function stride(vrm) {
  const at = (n) => vrm.humanoid.getRawBoneNode(n).getWorldPosition(vrm.scene.position.clone()), hip = at('leftUpperLeg').y, foot = at('leftFoot').y, rows = new Map();
  vrm.scene.traverse((o) => { if (!o.isMesh || [o.material].flat()[0].name !== 'skirt') return; const p = o.geometry.attributes.position; for (let i = 0; i < p.count; i++) { const y = p.getY(i), k = Math.floor(y / 0.06); if (y > foot && y < hip - 0.15) { if (!rows.has(k)) rows.set(k, []); rows.get(k).push([p.getX(i), p.getZ(i)]); } } });
  // Down to the shins it would wind round the feet.
  const low = rows.size ? Math.min(...rows.keys()) * 0.06 : 9; let most = low < foot + 0.30 * (hip - foot) ? 0.32 : 9;
  for (const [k, all] of rows) {
    const mid = [0, 1].map((c) => (Math.min(...all.map((p) => p[c])) + Math.max(...all.map((p) => p[c]))) / 2), out = new Array(36);
    for (const [x, z] of all) { const a = Math.floor((Math.atan2(x - mid[0], z - mid[1]) / Math.PI + 1) * 17.99), r = Math.hypot(x - mid[0], z - mid[1]); if (!(out[a]?.r > r)) out[a] = { x, z, r }; }
    const ring = out.filter(Boolean); if (ring.length < 24) continue;
    const round = ring.reduce((s, p, i) => s + Math.hypot(p.x - ring.at(i - 1).x, p.z - ring.at(i - 1).z), 0), leg = 0.36 * (hip - foot) / 0.76;
    most = Math.min(most, Math.asin(Math.min(1, Math.max(0.14, (round - leg) / (4 * (hip - (k + 0.5) * 0.06))))));
  }
  return most;
}
/** Wind for the joints of the hair: a push that comes and goes, from the side or the way `way` says. */
export function blow(vrm, w, t, way) {
  let i = 0; for (const j of vrm.springBoneManager?.joints ?? []) { if (/Bust/.test(j.bone.name)) continue; j.settings0 ??= { p: j.settings.gravityPower, d: j.settings.gravityDir.clone() }; const g = w * (0.62 + 0.38 * Math.sin(t * 2.3 + i * 0.13)) * (0.75 + 0.25 * Math.sin(t * 5.1 + i * 0.31)); if (w) { j.settings.gravityDir.set(...(way ?? [0.95, 0.1, -0.3])).normalize(); j.settings.gravityPower = 0.55 * g; } else { j.settings.gravityDir.copy(j.settings0.d); j.settings.gravityPower = j.settings0.p; } i++; }
}
