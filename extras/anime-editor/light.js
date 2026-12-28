// What the light does beside the two tones of a toon: the figure throws shadows on itself, threads and
// seams stand up from the cloth, narrow places are darker, and light that goes into skin comes out of it
// redder where it turns to shade.
import * as THREE from 'three';

const SKIN = ['body', 'neck', 'face', 'tan_lines'], DRAWN = ['eye_white', 'iris', 'eye_shine', 'lash', 'brow', 'lid_line', 'mouth', 'halo'], HAIR = /^(hair(_cut|_\d)?|cat_ears)$/;
/** How sure a shadow is on a piece: a face keeps its drawing, and hair has shades of its own. */
const share = (n) => n === 'face' ? 0.62 : HAIR.test(n) ? 0.5 : SKIN.includes(n) ? 0.9 : 0.82;

/** Changes of the toon's program. One that is not found, in another edition of three-vrm, leaves it as it is. */
const EDITS = (file) => [
  ['struct MToonMaterial {', 'uniform float depth_; uniform float cast_; uniform float form_;\nstruct MToonMaterial {'],
  // Even in full light the form of cloth shows, and the folds and threads of its map with it.
  ['reflectedLight.directDiffuse += getDiffuse( material, shading, directLight.color );', 'reflectedLight.directDiffuse += getDiffuse( material, shading, directLight.color ) * ( 1.0 + form_ * ( dotNL - 0.62 ) );'],
  // A shadow turns to shade what is lit, and makes nothing darker that lies in the shade already.
  ['  shading *= shadow;\n  return shading;', '  return min( shading, 1.0 - cast_ * ( 1.0 - shadow ) );'],
  ['vec3 col = lightColor * BRDF_Lambert( mix( material.shadeColor, material.diffuseColor, shading ) );', 'float turn = 4.0 * shading * ( 1.0 - shading );\n  vec3 body = mix( material.shadeColor, material.diffuseColor, shading );\n  body += material.diffuseColor * vec3( 0.085, -0.030, -0.050 ) * ( turn * depth_ );\n  vec3 col = lightColor * BRDF_Lambert( max( body, vec3( 0.0 ) ) );'],
  // How open a place is lies where the picture of slopes would be clear; a file has a grey picture of its own for it, and its shift allows for that.
  ['material.shadingShift += texture2D( shadingShiftTexture, shadingShiftTextureUv ).r * shadingShiftTextureScale;', `float open_ = texture2D( shadingShiftTexture, shadingShiftTextureUv ).${file ? 'r' : 'a'};\n    material.shadingShift += ${file ? 'open_' : '( open_ - 1.0 )'} * shadingShiftTextureScale;\n    vec3 shut_ = mix( vec3( 0.66, 0.63, 0.72 ), vec3( 1.0 ), open_ );\n    material.diffuseColor *= shut_; material.shadeColor *= shut_;`],
];

/** Prepares the materials of a piece; `file` for those of a file as they are. */
export function lit(mesh, name, file = false) {
  const all = [mesh.material].flat(), drawn = DRAWN.includes(name);
  for (const m of all) {
    if (!m.isMToonMaterial || m.isOutline || m.uniforms.cast_) continue; let f = m.fragmentShader;
    if (EDITS(file).some(([a]) => !f.includes(a))) continue; for (const [a, b] of EDITS(file)) f = f.replaceAll(a, () => b);
    m.fragmentShader = f; m.uniforms.depth_ = { value: SKIN.includes(name) ? 1 : 0 }; m.uniforms.cast_ = { value: share(name) }; m.uniforms.form_ = { value: SKIN.includes(name) || HAIR.test(name) || drawn ? 0 : 0.34 }; m.needsUpdate = true;
  }
  mesh.castShadow = !drawn && !all.some((m) => m.transparent); mesh.receiveShadow = !drawn;
}

/** Shadows of the key light. `wanted` is what was chosen; a page that cannot keep up goes without. */
export class Shade {
  constructor(renderer, key) {
    Object.assign(this, { renderer, key, wanted: 1, skin: 1, firm: false, slow: 0, tired: false, last: 0 }); renderer.shadowMap.enabled = true; renderer.shadowMap.type = THREE.PCFShadowMap;
    const s = key.shadow, n = matchMedia('(max-width:820px)').matches ? 1024 : 2048; s.mapSize.set(n, n); s.bias = -0.0004; s.normalBias = 0.005; s.camera.near = 0.1; s.camera.far = 8;
  }
  /** Puts the lamp so that its shadows reach all that is seen: around `mid`, `far` metres each way. */
  aim(way, mid, far) {
    const { key } = this, s = key.shadow, c = s.camera, on = this.wanted > 0 && !this.tired; if (key.castShadow !== on) key.castShadow = on;
    key.target.position.copy(mid); key.position.copy(mid).addScaledVector(way.normalize(), 4); key.target.updateMatrixWorld(); if (!on) return;
    if (Math.abs(c.right - far) > 0.02 * far) { c.left = c.bottom = -far; c.right = c.top = far; c.updateProjectionMatrix(); s.radius = Math.min(3, Math.max(1, 0.0028 / (2 * far / s.mapSize.x))); }
  }
  /** Counts moments that took too long. */
  pace(ms) { if (this.firm || this.tired || !this.key.castShadow || document.hidden) return; this.slow = ms > 45 ? this.slow + 1 : Math.max(0, this.slow - 2); if (this.slow > 90) this.tired = true; }
  /** How strong it all is on these pieces. */
  tune(pieces) { for (const { mesh, name } of pieces) for (const m of [mesh.material].flat()) { if (!m.uniforms?.cast_) continue; m.uniforms.cast_.value = share(name) * Math.min(1.15, this.wanted); m.uniforms.depth_.value = SKIN.includes(name) ? this.skin : 0; } }
}
