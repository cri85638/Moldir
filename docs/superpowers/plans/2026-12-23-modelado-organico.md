# Modelado orgánico y Opus 5.6 — plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Que `Sculta-Pipe` modele personas y animales en una sola pasada y que Opus 5.6 sepa usarlo.

**Architecture:** Un campo implícito único (`organic::field`) combina volúmenes, tallas y pintura; un octree equilibrado 2:1 con *surface nets* (`organic::mesher`) lo convierte en malla cerrada, fina donde los volúmenes son pequeños. Las bases (`organic::{human,quadruped,bird,fish}`) solo generan listas de volúmenes. El lenguaje añade un tipo de valor (`Val::Clay`) y la función `sculpt`.

**Tech Stack:** Rust (sin dependencias nuevas), Python stdlib en `bench/`.

**Spec:** `docs/superpowers/specs/2026-12-23-modelado-organico-design.md`

## Global Constraints

- Ninguna prueba que pasaba antes puede fallar.
- Rust puro sin dependencias nuevas; `cargo clippy -D warnings` limpio.
- 4 herramientas MCP, esquema ≤ 4.200 B; `sculta.wasm` ≤ 3,2 MB; ≤ 200.000 caras por pieza.
- `WT=ok NM=0 B=0` en modo estricto. Figuras mirando a -Y, Z arriba.
- Todo recorte de detalle emite aviso. Personas siempre vestidas.

## Review Focus

- `units("mm")` seguido de `human()` → persona de 1.750 mm, no de 1,75 mm (tarea 4).
- `detail=` muy alto → se reduce hasta caber en 200.000 caras y avisa (tarea 2).
- Volumen suelto que no toca al resto → se modela y se avisa de que hay piezas separadas (tarea 3).
- Medidas nulas, negativas o no finitas, lista vacía o solo tallas → error claro, sin pánico (tarea 3).
- Pose que acerca la mano al cuerpo → no se funden mano y muslo (tarea 4).

---

### Task 1: Campo implícito
**Files:** Create `crates/sculta-core/src/organic/{mod.rs,field.rs}`; Modify `crates/sculta-core/src/lib.rs`
**Produces:** `Clay { prims, role: Role, blend, blend_tip, color, soft, grow, tag }`; `Role::{Add,Carve,Paint}`; `Prim::{blob,limb,block}(…) -> Result<Prim,String>`; `Clay::mirrored_x()`; `Field::new(&[Clay]) -> Result<Field,String>`; `Field::eval(p) -> f64`; `Field::paint(p) -> ([f32;3], tag)`.
- [x] Pruebas: distancia de esfera y elipsoide en puntos conocidos; radio interpolado de `limb`; `limb` recta = cápsula; pareja simétrica da el mismo valor en `±x`; una talla resta; `grow` desplaza la superficie.
- [x] Implementar, pasar, commit.

### Task 2: Malla adaptativa
**Files:** Create `crates/sculta-core/src/organic/mesher.rs`; Test `crates/sculta-core/tests/organic_mesh.rs`
**Produces:** `sculpt(&[Clay], &SculptOptions { detail, max_faces, op_id }) -> Result<Sculpted { mesh, cell_min, cell_max, reduced }, String>`.
- [x] Pruebas: esfera (volumen ±1 %); esfera grande + dedo fino de 1/40 (cerrada, el dedo conserva su diámetro ±10 %); 60 combinaciones aleatorias con semilla fija, todas `WT=ok NM=0 B=0`; simetría de vértices ≤ 1e-6; `max_faces` se respeta y `reduced=true`.
- [x] Implementar octree 2:1, nodos colgantes interpolados, reparación de celdas ambiguas, polígonos duales, color por esquina y etiquetas. Commit.

### Task 3: Lenguaje
**Files:** Create `crates/sculta-lang/src/organic_ops.rs`, `crates/sculta-lang/tests/organic.rs`; Modify `crates/sculta-lang/src/{pipeline.rs,lib.rs}`
**Produces:** `blob`, `limb`, `block`, `carve`, `paint`, `sculpt(shapes, sym="none"|"x", k=, detail=1, color=)`; tema `organic`.
- [x] Pruebas: receta mínima; `sym="x"` duplica; errores del *Review Focus*; aviso de piezas sueltas; el resultado admite `mat`, `move`, `cut`.
- [x] Implementar y commit.

### Task 4: Persona
**Files:** Create `crates/sculta-core/src/organic/{rig.rs,human.rs}`
**Produces:** `HumanSpec` (altura, `heads`, `build`, `muscle`, `figure`, pose, extremidades, pelo, ropa, colores) → `Figure { clay, anchors }`; en el lenguaje `human(...)`.
- [x] Pruebas: altura exacta ±1,5 %; simetría sin pose; 5 dedos separados por mano (`section` con 10 contornos en T-pose); 2 contornos a media pierna; todas las poses cerradas y sin fundir mano y muslo; `units("mm")`.
- [x] Iterar mirando la imagen hasta que cara y manos se lean bien. Commit.

### Task 5: Cuadrúpedo, ave y pez
**Files:** Create `crates/sculta-core/src/organic/{quadruped.rs,bird.rs,fish.rs}`
**Produces:** `quadruped("dog"|"cat"|"horse"|"bear", …)`, `bird("songbird"|"duck"|"eagle", …)`, `fish("trout"|"tropical"|"shark", …)`.
- [x] Pruebas: 4 contornos a media pata, 2 en ave; altura o largo ±3 %; todas las variantes cerradas; especie desconocida → error con la lista válida.
- [x] Iterar mirando la imagen. Commit.

### Task 6: Primeros planos y puntos de referencia
**Files:** Modify `crates/sculta-core/src/{render.rs,scene.rs}`, `crates/sculta-mcp/src/main.rs`, `crates/sculta-cli/src/main.rs`
**Produces:** vista de primer plano `view="front@x,y,z,size"` en MCP, CLI y WASM (se cambió `focus=` por esto: `view` ya viaja como texto por todos los clientes); las bases informan sus puntos (`head`, `hand_l`…) en la respuesta.
- [x] Pruebas: el primer plano cambia el encuadre; `focus` inválido → error; presupuesto MCP.
- [x] Implementar y commit.

### Task 7: Opus 5.6
**Files:** Create `skills/sculta-organic/SKILL.md`, `bench/organic_tasks.py`, `bench/model_params.py` (las tareas se ejecutan con `eval_mcp_ax.py --suite organic`, sin un segundo arnés); Modify `skills/sculta/SKILL.md`, `AGENTS.md`, `README.md`, `llms.txt`, `docs/how-to/connect-ai-agents.md`, `docs/reference/language-and-formats.md`, `package.json`, `bench/eval_mcp_ax.py`, `bench/eval_matrix.py`, `wasm/sculta.wasm`
- [x] Arnés: sin `temperature` para Claude 4.7 o posterior, tope de salida mayor, modelo `claude-opus-5-6`.
- [x] Tareas orgánicas con verificación geométrica y modo sin red.
- [x] Recompilar WASM; batería completa, clippy, presupuestos. Commit.

## Ejecución

Nativa, en esta sesión: las tareas comparten interfaces y la calidad se decide mirando imágenes.
