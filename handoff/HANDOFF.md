# Handoff: personajes anime de Sculta

Para retomar el proyecto en un chat nuevo. Léelo entero antes de tocar nada.

## 0. Regla fija: relevo a los 800k de contexto

Vale para este chat y para todos los siguientes.

1. Cuando la conversación llegue a unos **800 000 tokens de contexto**, para. No empieces ninguna mejora nueva.
2. Deja el código compilando, pasa las pruebas y haz commit y push en la rama de trabajo.
3. Reescribe este archivo (`handoff/HANDOFF.md`) con el estado real: qué se hizo, qué se comprobó, qué falta y qué pidió el usuario con sus palabras. Copia esta regla tal cual.
4. Guarda en `handoff/tools` y `handoff/lab` las herramientas nuevas que solo existan en la carpeta temporal.
5. Envía el archivo al usuario con el mensaje para pegar en el chat nuevo, y dile que cambie de chat.

Si no ves un contador exacto, calcula por lo alto y haz el relevo antes, nunca después. Si el contexto se resume solo antes de llegar, actualiza este archivo en cuanto ocurra.

## 1. Proyecto

- Repositorio `lucasliconaguilar-hash/sculta-anime`, rama `claude/quirky-mccarthy-d877xv`. Solo se empuja a esa rama. No hay pull request y no se abre si el usuario no lo pide.
- Rust. `crates/sculta-anime` genera personajes anime completos (malla, ropa, pelo, esqueleto, sombreado toon) y los exporta a `.vrm`.
- El usuario escribe en español, desde el móvil, y marca las imágenes en rojo. Responde en español, claro y corto. Exige calidad profesional y no acepta un «terminado» con defectos a la vista. Enséñale imágenes y di con honestidad lo que falta.

## 2. Cómo se trabaja ahora

> «Vamos a cambiar el proceso vamos a ir parte por parte del cuerpo y no cambiamos de parte del cuerpo hasta que esta quede lista, iniciaremos con la cabeza.»

**No pases a otra parte hasta que el usuario apruebe la actual.** Vamos por la **cabeza**.

### Lo que toca hacer ya (última petición, sin terminar)

> «Vamos a perfeccionar la cabeza, quiero que hagas que los ojos tengan profundidad, que no se vean planos, además de muchas variaciones en cuanto a forma y color, que una capa sea la variación de la forma y otra la variación del color, que también tenga una variedad de cejas amplia»

Hay un **borrador avanzado que compila y se ve bien** en `handoff/wip/ojos.patch`. No está aplicado: la rama se dejó en el último estado aprobado y probado. Aplícalo con `git apply handoff/wip/ojos.patch` y borra `handoff/wip` cuando esté dentro. Trae:

- **`src/eyes.rs`** (nuevo): todo lo de ojos y cejas, sacado de `head.rs`.
- **Profundidad real:** globo hundido detrás de los párpados (`sink`), iris en forma de cuenco (`BOWL`), brillo en una pieza aparte que flota delante (`eye_shine`), pared del párpado (`LID`) y sombra del párpado pintada sobre blanco e iris siguiendo su curva.
- **Capa de forma:** `eyes("palabra", ...)`, 19 formas (`SHAPES`) y claves nuevas `peak top bottom inner outer` (estructura `Cut`).
- **Capa de color, independiente:** parte nueva `iris("palabra", color=, second=, night=, left=, style=, pupil=, light=)`: 34 colores (`PALETTES`), 8 estilos, 7 pupilas, 6 brillos, y `left=` para un ojo de cada color. `eyes(color=)` sigue funcionando.
- **Cejas:** `brows("palabra", ...)`, 20 tipos (`BROWS`) y claves `arch peak corner length inner outer`.

Lo que se vio en los primeros renders (`CAST=ojos.txt S/tools/go.sh oj 420 "o1 o2 o3 o4 o5 o6" bald "0,45" eye "0,45"`):

1. Forma, color, heterocromía y cejas funcionan y se distinguen bien.
2. A 45° la pared rosa del párpado, en el lado de la nariz, se ve demasiado ancha: hazla menos profunda (`LID`, `sink`) o de un tono más cercano a la piel.
3. A 45°, el segundo brillo y el iris del ojo lejano hay que revisarlos; también a 60°, 75° y desde abajo.
4. Falta una hoja con **todas** las formas, otra con todos los colores y otra con todas las cejas, en chica y en hombre, y quitar o corregir las que no se distingan.
5. Falta revisar las expresiones (`CAST=ex.txt`): ojos cerrados, felices y sorpresa con las formas nuevas.
6. Falta pasar pruebas, clippy y WASM; añadir pruebas (cada forma, color y ceja cambia lo suyo y nada más: las dos capas son independientes); documentar en `ANIME_TOPIC` (`crates/sculta-lang/src/lib.rs`), `skills/sculta-anime/SKILL.md` y `docs/reference/language-and-formats.md`; y añadirlo al editor web (`extras/anime-editor/app.js`, `examples/measures.rs`).
7. Dar ojos y cejas distintos a los siete personajes de ejemplo.

### Después, en este orden

1. **Pelo**, como parte de la cabeza: es el antiguo, solo apoyado en la cabeza nueva, y es lo que más desentona (sobre todo la parte de atrás de Aoi). Se propuso guiarse por el de Sakurada y Shino, que es CC0. El usuario aún no ha contestado a eso.
2. **Axila y unión del brazo**, que marcó en rojo:

> «también hay un problema con la coneccion del cuerpo con los brazos, esta es anti natural y sin sentido, corrigiendo para que sea una axila realista»

   Causa: el brazo es un tubo cosido a un agujero cuadrado del torso; al bajarlo unos 70° la piel se aplasta y queda una ranura. Plan contado al usuario: modelar pliegue delantero (pectoral), trasero (dorsal) y hueco, rehacer la unión, comprobarla con el brazo abajo, a 45°, en cruz y levantado, y ajustar las mangas.
3. El resto del cuerpo, parte por parte.

También dijo que **se ignore de momento el tamaño del programa**, y se decidió seguir con estilo anime sobre anatomía creíble (no realista).

## 3. Historia resumida

| Ronda | Petición | Resultado |
|---|---|---|
| 1 | Quitar la chibi de pelo rosa, mandíbula hundida a 45°, cuerpos de mujer propios, ojos más pequeños, pelo con personalidad | Hecha |
| 2 | Sombra del cuello suave, caras sin picos, pecho y glúteos mucho más grandes en mujeres, hombres con pectorales y brazos marcados y menos tiesos, cuello natural de lado | Hecha |
| 3 | «Ten especial atención a que los cuerpo tengan congruencia y sean anatómicamente correctos al cuerpo humano en todo» | Hecha: proporciones medidas sobre un cuerpo adulto de MakeHuman, pies con dedos, posturas corregidas. Queda la axila |
| 4 | Parte por parte, empezando por la cabeza; «dupe ajustable» de dos modelos | Cabeza hecha. El usuario la dio por casi lista («Ya casi lo logras») y marcó la mandíbula, ya corregida. En curso: ojos y cejas |

### Cabeza nueva (ronda 4)

- Sigue a dos modelos de muestra de VRoid **CC0**: **Sakurada Fumiriya** (hombre) y **Sendagaya Shino** (mujer). Son la única excepción a la regla de no usar mallas ajenas.
- `crates/sculta-anime/data/heads.bin` guarda forma, párpados, pestañas, cejas, orejas y degradado de piel; lo lee `src/kin.rs`. `Face::kin` va de 0 (mujer) a 1 (hombre). Con todos los controles a 1 sale la cabeza original.
- La cara y el cuello **no reciben sombra de la luz**: está pintada (`paint_skin`, `paint_neck`), como en los originales. El cuello se dobla con el cuerpo. Con el pelo largo suelto las orejas se pegan (`Head::tuck`).
- Mandíbula: en el hombre baja hasta un ángulo bajo la oreja y sube recta al lóbulo; en la mujer se curva hacia abajo. Se leyó de las mallas (`JAW` en `fithead.py`, con `ridge.py`).
- itch.io pide verificación anti-robots: no se puede descargar desde aquí ni abrirle un navegador al usuario. Si quiere modelos de allí, tiene que subirlos él.

**Comprobado en el último commit de código:** 24/24 pruebas de `sculta-anime`, 7/7 de personajes en `sculta-lang`, `npm test` correcto y WASM de 3 078 347 bytes (límite 3 200 000). No se ha vuelto a abrir el editor web, ni se pasó la suite completa del repositorio, ni se han probado otros visores.

**Fallan 5 pruebas que no son de este trabajo**, igual que en el commit original `a589048`: `test_documented_limits_and_actionable_limit_errors`, `test_topic_usage_hints_on_error_and_spec_discovery`, `statement_level_for_gives_actionable_comprehension_error`, `pipe_camera_and_light_names_point_to_the_render_step` y `ledger_cli_splits_real_mcp_journal_into_five_buckets`. También falla `check_budgets.py --native` (7,5 MB frente a 4,5), que ya fallaba antes.

## 4. Decisión que se mantiene

Las tallas grandes de pecho y glúteos son **solo para figuras adultas**. `Figure::fullest()` permite hasta 3 si la base es `woman` o `man` y tiene proporciones adultas (al menos 6,8 cabezas y 1,50 m). En `girl` y `boy` el tope es 0,70 aunque se pida más, y se avisa. Hay una prueba que lo vigila (`full_figures_are_for_grown_women`). No la quites. Aoi, Yuki, Mio y Ryu son adolescentes; Sora, Rei y Kai son adultos. Todo va vestido y sin tono sexual. Se le explicó al usuario en el mensaje final de la ronda 3.

## 5. Detalles pequeños pendientes

- Empalme apenas visible a mitad de la mandíbula, donde la línea de la barbilla se une con la pintada.
- Rayas del cuello marinero algo revueltas en lo alto del hombro, de frente.
- Boca de la manga corta poligonal con el brazo levantado (`strong`).
- Los siete personajes tienen la misma expresión seria en reposo.
- El editor web no ofrece «Descalzo».
- `assets/readme_anime.png` es de la ronda 3: rehacerlo cuando la cabeza y el pelo estén aprobados, con `handoff/lineup.sculta` (`sculta eval --strict --scene --view front --size 1500 --render`, y recortar a 1840 de ancho).

Si se cambia código Rust hay que recompilar `wasm/sculta.wasm` (`npm run build:wasm`, con `wasm-opt` en el PATH: `S/deps/node_modules/.bin`; antes, `rustup target add wasm32-unknown-unknown`).

## 6. Mapa del código (`crates/sculta-anime/src`)

| Archivo | Qué tiene |
|---|---|
| `head.rs` | `LOOPS` y superficie base, `fit` (desplazamiento a las cabezas CC0), `under` (cuello y mandíbula), `ear`, `eye_rings`, `mouth`, `paint_skin`, `paint_neck`, `paint_body` |
| `kin.rs`, `data/heads.bin` | Datos de Sakurada y Shino |
| `body.rs` | `MARKS`, `TORSO`, `LEG`, `ARM`, `ELBOW` (medidas), `BUST`/`PECS`/`SEAT` y `Swell` (volúmenes), `fullest()`, `foot_mesh`, `round_shoulder`, `round_seat`, `bones()`, `skin_at()` |
| `character.rs` | Montaje de las piezas, expresiones, avisos `odd_proportions` |
| `cloth.rs` | Toda la ropa: `form` (caída), `shell` (torso y mangas), `SKIRT`, pliegues pintados |
| `hair.rs`, `pose.rs`, `parts.rs` | Peinados, posturas, y palabras y límites del lenguaje |

- Medidas de cabeza en alturas de cabeza: barbilla `y=0`, coronilla 1, cara hacia +Z. Las del cuerpo son proporciones de `girth` y alturas de `MARKS`.
- En las posturas, el giro X de `UpperArm` solo tuerce el brazo; para adelantarlo o atrasarlo se usa Y.

## 7. Herramientas de render y medida

La carpeta temporal del chat anterior no se conserva. Se reinstala así (S = carpeta temporal del chat nuevo):

```bash
bash handoff/setup.sh S
SIZE=640 S/tools/go.sh prueba 300 "kai rei" full "0,45,90" face "45"    # imagen: S/prueba/g.png
```

- Vistas: `face`, `bald` (sin pelo), `eye`, `full`, `bust`, `body` (maniquí), `arm`, `hand`, `foot`, `knee`, `hip` (con `MAN=1`, estas sin ropa). Ángulo `45^-20` = 45° visto desde abajo. Vista y ángulos van siempre en pares.
- `CAST=archivo.txt` cambia de reparto, en `S/lab`: `cast` (los siete), `heads` (cabeza base de hombre `k` y mujer `w`), `ojos`, `ex` (expresiones), `poses`, `bodies`, `figs`, `seat`, `mix`, `men`, `hairs`, `tops`, `bare`.
- Comparar con los originales: clonar desde `/` con `GIT_LFS_SKIP_SMUDGE=1 git clone --depth 1 https://github.com/madjin/vrm-samples S/vrm-samples`, luego `node S/tools/sheet.mjs S/vrm-samples/vroid/beta/Sakurada_Fumiriya.vrm S/pro/K head` y `.../Sendagaya_Shino.vrm S/pro/W1 head`, y `CAST=heads.txt SIZE=900 S/tools/go.sh hd 640 "k w" bald "0,45,60,90"`. Después `cmp.py` (cabezas) o `jawsheet.py` (mandíbula).
- Rehacer `heads.bin` (solo si se cambia la forma): venv con `numpy pillow opencv-python-headless mapbox_earcut` y, por orden, `fithead.py` y `bakehead.py crates/sculta-anime/data/heads.bin`. Usan `S/grid0.txt` y `S/fit_chin.npy`, que `setup.sh` ya copia.
- Anatomía: `OBJ=1 CAST=bodies.txt S/tools/go.sh body 330 "woman man" body 0` y luego `python3 S/tools/anat.py S/body mhF woman mhM man`, con `makehumancommunity/mpfb2` clonado en `/home/user/makehumancommunity/mpfb2`.
- `handoff/guia-anatomia.md`: medidas de modelos profesionales.

Pruebas:

```bash
cargo test -p sculta-anime -p sculta-lang --test character --config 'profile.test.opt-level=1' --config 'profile.dev.opt-level=1'
cargo clippy -p sculta-anime --all-targets
npm test
```

**Otros modelos de referencia, solo para medir:** no se copian sus mallas ni texturas al repositorio ni se publican renders suyos. Al usuario sí se le pueden enseñar en el chat.

## 8. Normas

- Los agentes anteriores no se pueden reanudar desde otro chat. Si hace falta comparar, lanza uno nuevo con las peticiones, las rutas y la orden de no editar el repositorio.
- No envíes datos personales del usuario a servicios externos.
- La carpeta `handoff/` es solo para el relevo. Bórrala antes de fusionar la rama.

## 9. Mensaje para pegar en el chat nuevo

> Continúa el proyecto sculta-anime en la rama `claude/quirky-mccarthy-d877xv`. Lee entero `handoff/HANDOFF.md` y síguelo. Vamos por la cabeza: aplica el borrador de los ojos (`handoff/wip/ojos.patch`) y termínalo: ojos con profundidad, una capa de formas, otra de colores y muchas cejas. Enséñame hojas con todas las variaciones. No pases a otra parte hasta que yo apruebe la cabeza. Cuando llegues a 800k de contexto, para y crea un handoff nuevo para cambiar de chat.
