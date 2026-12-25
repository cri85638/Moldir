// A recorded movement on any figure: turns of its bones and the way of its hips, in lengths of its leg.
// Made from points in space by handoff/baile/giros.py.
import data from './dance.json';

const N = data.bones.length, FRAMES = data.move.length / 3, dt = 1 / data.fps;
export const LONG = FRAMES * dt;
/** The mood of the face through the dance: [from, to, expression, how much]. */
const FACE = [[0.2, 3.0, 'happy', 0.55], [3.1, 3.6, 'aa', 0.6], [3.6, 6.0, 'happy', 0.45], [8.4, 10.0, 'happy', 0.55], [10.2, 11.0, 'aa', 0.5], [12.2, 14.5, 'happy', 0.9]];
const legs = new WeakMap();
function leg(vrm) {
  if (legs.has(vrm)) return legs.get(vrm);
  const at = (n) => vrm.humanoid.getNormalizedBoneNode(n).position, l = Math.hypot(...at('leftLowerLeg').toArray()) + Math.hypot(...at('leftFoot').toArray());
  const rest = vrm.humanoid.normalizedRestPose.hips.position; legs.set(vrm, { l, rest }); return legs.get(vrm);
}
/** Sets the moment `t` in seconds; it starts over at the end. */
export function dance(vrm, t) {
  const x = (((t % LONG) + LONG) % LONG) / dt, f = Math.min(FRAMES - 1, Math.floor(x)), g = Math.min(FRAMES - 1, f + 1), k = x - f, { l, rest } = leg(vrm);
  const m = (i) => ((1 - k) * data.move[f * 3 + i] + k * data.move[g * 3 + i]) / 10000 * l;
  const hips = vrm.humanoid.getNormalizedBoneNode('hips'); vrm.scene.position.set(0, 0, 0); vrm.scene.rotation.y = 0;
  hips.position.set(rest[0] + m(0), rest[1] + m(1), rest[2] + m(2));
  data.bones.forEach((b, i) => { const n = vrm.humanoid.getNormalizedBoneNode(b); if (!n) return; const a = (f * N + i) * 4, c = (g * N + i) * 4, q = [0, 1, 2, 3].map((j) => (1 - k) * data.turn[a + j] + k * data.turn[c + j]); n.quaternion.set(...q).normalize(); });
}
/** Expression of a moment: { happy: 0..1, aa: 0..1 }. */
export function mood(t) {
  const x = ((t % LONG) + LONG) % LONG, out = { happy: 0, aa: 0 };
  for (const [a, b, n, w] of FACE) out[n] = Math.max(out[n], w * Math.min(1, Math.max(0, Math.min(x - a, b - x) / 0.18 + (b >= LONG && x > a + 0.2 ? 1 : 0))));
  return out;
}
/** What is worn over it wins where skin or a shirt comes within a finger's breadth of its outside: wide kicks fold cloth
 *  deeper than the engine makes room for. `far` is the distance of the camera in metres. */
const seen = new WeakMap();
export function behind(vrm, far = 6.5) {
  const old = seen.get(vrm); if (old && Math.abs(old - far) < 0.1 * far) return; seen.set(vrm, far);
  const one = 0.05 * 2 ** 24 / (far * far);
  vrm.scene.traverse((o) => { if (o.isMesh) for (const m of [o.material].flat()) { const deep = /^body/.test(m.name) ? 0.014 : /^(shirt|socks)/.test(m.name) ? 0.007 : 0; if (deep) { m.polygonOffset = true; m.polygonOffsetUnits = deep * one; m.polygonOffsetFactor = 0; m.needsUpdate = !old; } } });
}
