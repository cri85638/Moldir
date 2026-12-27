# Herramientas de VRoid Studio en Rust — plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Que el editor web de Sculta tenga las herramientas de VRoid Studio, con el cálculo en Rust y todo escrito en la receta.

**Architecture:** Cada herramienta es una pieza del lenguaje (`parts.rs`) que `Character` guarda y el montaje aplica. Una mesa de trabajo (`studio.rs`) responde en vivo a la página con las mismas funciones que usa el montaje. La página (`extras/anime-editor`) solo dibuja y manda el puntero.

**Tech Stack:** Rust sin dependencias nuevas, WebAssembly, three.js 0.170 y @pixiv/three-vrm 3 en la página.

**Spec:** `docs/superpowers/specs/2026-12-27-herramientas-vroid-design.md`

**Estado:** hecho. Se construyó como dice cada tarea, con estos cambios:

- La huella de la base no es un archivo de hashes: `handoff/tools/taller/iguales.sh vrm 92379ea` vuelve a hacer los personajes con el motor de entonces y los compara.
- `Finish` y `Tone` viven en `finish.rs`; PNG se lee con `sculta_core::picture`; la mesa es un objeto (`studio::Desk::call`) y en WebAssembly se llama por `sculta_studio`.
- Los archivos de la página son `app catalog recipe ui engine stage live store hair paint photo extra files`.

## Global Constraints

- Quien no use piezas nuevas obtiene el mismo `.vrm` que en `92379ea`, byte a byte.
- Cuerpos, cabezas, ojos y pelo aprobados no cambian. Chica y Chico siempre vestidos. Ninguna imagen del cuerpo sin ropa.
- 4 herramientas MCP; ninguna dependencia nueva; el tamaño del WASM se ignora de momento.
- Medidas de cabeza en alturas de cabeza desde la barbilla; las del cuerpo en metros, en postura T.

## Review Focus

- Un mechón de un solo toque o con todos los puntos iguales → error claro o se ignora, nunca `NaN` (tarea 2).
- Pintar, y luego cambiar estatura o prenda → lo pintado sigue en su sitio de la tela (tarea 3).
- Sticker con un PNG roto, enorme o entrelazado → mensaje claro, sin bloquear (tarea 3).
- Mano pedida a 5 m del hombro → brazo estirado hacia allí, sin giros imposibles (tarea 6).
- Proyecto guardado con una versión anterior del editor → se abre, y lo desconocido se descarta con aviso (tarea 10).

---

### Task 1: Rehacer rápido
**Files:** Create `src/cache.rs`; Modify `src/character.rs`, `src/avatar.rs`; Test `tests/tools.rs`
**Produces:** `cache::made_once<T: Clone + 'static>(key: &str, f: impl FnOnce() -> T) -> T`; `Figure::view_file(&self) -> Vec<u8>` (sin las 52 de seguimiento).
- [x] Huella de referencia: `tests/data/base_files.txt` con el hash de los `.vrm` de las 4 bases y 10 ejemplos en `92379ea`; prueba `nobody_changes_without_new_tools`.
- [x] Guardar cabeza, ropa y piel por separado. Cambiar solo el pelo tarda menos de 0,2 s en nativo.

### Task 2: Mechones a mano y procedurales
**Files:** Create `src/hair/free.rs`; Modify `src/hair.rs`, `src/parts.rs`, `src/character.rs`; Test `tests/tools.rs`
**Produces:** `Tress { points: Vec<[f64; 4]>, width, thick, section: Section, twist, taper, root, end, layer, mirror, zone, color: Option<Rgb>, tips: Option<Rgb> }`; `Section::{Leaf, Round, Diamond, Flat, Square}`; `Comb { zone, from, to, count, start, length, uneven, spread, sweep, lift, curl, wave, curls, … , look: Tress }`; `Hair::tresses(&Comb) -> Vec<Tress>`; `Hair::loosened(&Head) -> Vec<Tress>`; `free::{smoothed, retouched, flipped, fitted}` sobre `&[[f64; 4]]`; `Swing { zone, stiff, drag, gravity, limit, bones }`.
- [x] Pruebas: un mechón libre pasa por sus puntos a menos de 0,01; `mirror` da la pareja exacta; cada sección tiene volumen positivo; `strands(count=n)` da `n`; `loosened` conserva la silueta del peinado (distancia media < 0,02); el color propio crea su material; `swing` cambia rigidez y número de huesos; puntos iguales → error.
- [x] Implementar, mirar en personajes vestidos, commit.

### Task 3: Texturas con capas
**Files:** Create `src/canvas.rs`, `src/stickers.rs`, `src/png.rs`; Modify `src/paint.rs` (alfa), `src/vrm.rs`, `src/toon.rs`, `src/parts.rs`; Test `tests/tools.rs`
**Produces:** `Layer { on, name, blend: Blend, opacity, locked, hidden, ops: Vec<Op> }`; `Op::{Stroke, Fill, Sticker}`; `Sheet::new(&Mesh, w, h)` (de UV a sitio en 3D); `canvas::composed(&Image, &Sheet, &[Layer]) -> Image`; `Tone { hue, sat, light, contrast }`; `png::read(&[u8]) -> Result<Rgba, String>`.
- [x] Pruebas: modos de fusión con valores conocidos; borrar deja ver la capa de abajo; el alfa bloqueado no sale de lo pintado; un trazo en 3D cruza la costura sin corte; el espejo pinta el otro lado; el bote no cruza un borde; lo pintado sigue a la prenda al cambiar `body(height=)`; PNG de 1, 3 y 4 canales, y rotos.
- [x] Implementar y commit.

### Task 4: Look y calibración
**Files:** Create `src/finish.rs`; Modify `src/model.rs`, `src/toon.rs`, `src/vrm.rs`, `src/parts.rs`
**Produces:** `Finish { line, ink, shade, shift, soft, rim, rim_color, rim_width, glow, glow_color }` por grupo (`all skin hair clothes eyes` o una pieza); campos `shift soft rim glow` en `Toon`.
- [x] Pruebas: `toon("hair", line=0)` quita solo el contorno del pelo; la luz de borde llega al MToon del archivo; calibrar el tono gira el color medio.

### Task 5: Expresiones
**Files:** Modify `src/faces.rs`, `src/character.rs`, `src/parts.rs`, `src/vrm.rs`, `src/pose.rs`
**Produces:** `Character::looks: Vec<(String, Expression)>`; `face="happy:0.5 aa:0.3"`.
- [x] Pruebas: editar `happy` cambia su forma y ninguna otra; una propia sale en `expressions.custom`; la mezcla suma.

### Task 6: Posturas, animación y foto
**Files:** Create `src/reach.rs`, `src/vrma.rs`, `src/photo.rs`; Modify `src/toon.rs`, `src/avatar.rs`, `src/parts.rs`
**Produces:** `reach::solve(bones, turns, tip, goal, pole) -> Vec<(usize, [f64; 4])>`; `vrma::{write, read}`; `Photo { background, light, light_color, strength, bloom, … }`; piezas `joint`, `reach`, `photo`.
- [x] Pruebas: la mano llega a menos de 2 mm de un punto alcanzable y se estira hacia uno lejano; el largo de los huesos no cambia; un `.vrma` escrito y leído da los mismos giros; fondo transparente → alfa 0.

### Task 7: Accesorios
**Files:** Modify `src/worn.rs`, `src/avatar.rs`, `src/parts.rs`, `crates/sculta-lang/src/pipeline/character.rs`
**Produces:** `move=`, `turn=` en cada accesorio; `prop(ancla o hueso, malla, at=, rot=, size=)`.
- [x] Pruebas: moverlo solo lo mueve a él; un hueso cualquiera vale como ancla.

### Task 8: Exportación
**Files:** Create `src/slim.rs`, `src/vrm0.rs`; Modify `src/vrm.rs`, `src/avatar.rs`, `src/parts.rs`
**Produces:** `FileOptions { version, title, author, contact, reference, license…, hair, atlas, bones, texture, track, thumbnail }`; `slim::slimmed(Model, &FileOptions) -> Model`; `vrm0::write`; cuentas en `Figure::summary`.
- [x] Pruebas: `hair=0.5` baja triángulos del pelo a menos del 60 %; `atlas=2048` deja como mucho 2 materiales por tipo con la misma imagen al dibujar; `bones` deja los del cuerpo; VRM 0.0 y 1.0 se abren en `three-vrm` con cara, huesos y muelles.

### Task 9: Mesa de trabajo
**Files:** Create `src/studio.rs`; Modify `crates/sculta-wasm/{Cargo.toml,src/lib.rs}`
**Produces:** `studio::call(&Figure, request: &[u8]) -> Result<Vec<u8>, String>` con `pick`, `guide`, `draw`, `retouch`, `smooth`, `loosen`, `paint`, `texture`, `reach`, `vrma`; exportación WASM `sculta_session_studio(id, ptr, len)`.
- [x] Pruebas: pintar en vivo y rehacer desde la receta dan la misma imagen; el rayo toca lo que se ve.

### Task 10: Editor
**Files:** Modify `extras/anime-editor/*`; Create `areas.js`, `recipe.js`, `hairtools.js`, `paint.js`, `photo.js`, `files.js`
- [x] Nueve áreas, deshacer y rehacer, atajos, proyecto, clóset; las herramientas de las tareas 2 a 8.
- [x] Prueba en Chromium: dibujar un mechón, retocar, pintar una prenda, sticker, posar una mano, foto, exportar 0.0 y 1.0, deshacer todo; sin errores en consola. En tamaño de escritorio y de móvil.

### Task 11: Entrega
- [x] Guía `anime`, skill, ejemplos, `parts.md`, README del editor, WASM recompilado, suite completa, `handoff/HANDOFF.md`, push.

## Ejecución

Nativa, en esta sesión, como el plan anterior: las tareas comparten interfaces y la calidad se decide mirando.
