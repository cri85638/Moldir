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
- El usuario escribe en español: responde en español. Exige calidad profesional y no acepta un «terminado» con defectos a la vista. Muestra imágenes y di con honestidad lo que falta.

## 2. Lo que ha pedido el usuario

**Ronda 1 (hecha):** eliminar por completo a la chibi de pelo rosa; arreglar la mandíbula metida hacia arriba a 45°; que el cuerpo de las mujeres no sea el de un hombre; ojos más pequeños; pelo con personalidad; seguir mejorando todo e investigar bien. Pidió un agente dedicado solo a investigar y otro dedicado solo a comparar con modelos profesionales desde muchos ángulos.

**Ronda 2 (la actual), sobre una captura anotada:**

> «Más bien, pero aún hay muchas irregularidades por ejemplo eso debajo del cuello esa sombra línea recta queda mal hazla más como el circulado del lado derecho mucho más natural y redondeado. Después viendo las caras en ángulo hay muchas partes que se ven pico redondea todo eso, haz que el pecho y glúteos de las mujeres puedan ser mucho más grandes, los hombres también se ven muy tiesos, haz que tengan pectorales y brazos marcados liberalmente, busca modelos profesionales con estas características y guíate, también si vez de lado a los personajes tienen posturas antinaturales en el cuello y se ven raro, revisa la anatomía humana y su pocicion para corregir esto»

Lo «circulado» era el cuello del modelo profesional A: una sola sombra suave que sigue la curva de la mandíbula.

El usuario **aún no ha visto** el resultado de la ronda 2.

## 3. Estado de la ronda 2

| Petición | Estado |
|---|---|
| Sombra del cuello | Una sola sombra pintada y suave. La luz ya no dibuja una segunda franja con corte recto. Queda una mancha pequeña en la garganta a 60–75° (ver 5) |
| Caras con pico | Barbilla y mejilla redondeadas. A 45°, con la mejilla entre los modelos profesionales medidos |
| Pecho y glúteos | `bust=0..3`, `glutes=0..3`, con ropa que cae bien. El glúteo ya es redondo de lado y la cadera entra en el muslo sin escalón |
| Hombres | `muscle=0..2`: pectorales planos, torso en V, hombro redondo, y bíceps, tríceps y codo dibujados. Postura `stand` con el peso en una pierna y posturas nuevas `casual` y `strong` |
| Postura de lado | El cuello se inclina hacia delante desde una espalda alta redondeada y la cabeza queda sobre los hombros |

También: cuello y ribete de la camiseta, forro de la manga, puntas del pelo largo sin corte en sierra, y dos ejemplos nuevos, `kai` (hombre fuerte) y `rei` (mujer de figura más llena).

**Comprobado sobre el código actual:** 22/22 pruebas de `sculta-anime` y 7/7 de personajes en `sculta-lang`; clippy sin avisos en `sculta-anime`; `npm test` correcto con el WASM recompilado (3 000 009 bytes, límite 3 200 000). El editor compila y abre sin errores, con los siete personajes (`EDITOR_DEPS=S/deps node extras/anime-editor/build.mjs S/editor.html` y luego `node S/tools/editor.mjs`).

**Fallan 5 pruebas que no son de este trabajo:** `test_documented_limits_and_actionable_limit_errors`, `test_topic_usage_hints_on_error_and_spec_discovery`, `statement_level_for_gives_actionable_comprehension_error`, `pipe_camera_and_light_names_point_to_the_render_step` y `ledger_cli_splits_real_mcp_journal_into_five_buckets`. Todas fallan igual en el commit original `a589048`.

**Sin comprobar:** el comparador revisó una versión anterior a los últimos arreglos y no ha visto la actual. Tampoco se han revisado expresiones, física del pelo ni otros visores.

## 4. Decisión que se mantiene

Las tallas grandes de pecho y glúteos son **solo para figuras adultas**. `Figure::fullest()` permite hasta 3 si la base es `woman` o `man` y tiene proporciones adultas (al menos 6,8 cabezas y 1,50 m). En `girl` y `boy` el tope es 0,70 aunque se pida más, y se avisa. Hay una prueba que lo vigila (`full_figures_are_for_grown_women`). No la quites. Aoi, Yuki, Mio y Ryu son adolescentes; Sora, Rei y Kai son adultos. Todo va vestido y sin tono sexual. El usuario todavía no sabe de este límite: explícaselo en una frase.

## 5. Pendiente, por orden

1. Mancha oscura pequeña donde la barbilla se une a la garganta a 60–75°, en Kai y Ryu. Está en `character.rs`, bloque `"neck"`: los pesos `chin` y `jaw` de las normales. A Ryu le sale además una mancha clara en la punta de la nariz a 75°.
2. Cuello marinero de Mio: borde blanco y verde dentado sobre los hombros, visto de frente. La blusa y el cuello se cruzan (`cloth.rs`, `Top::Sailor`, tabla `outer`).
3. Defectos que señaló el comparador y no se han tocado: lóbulos de las orejas en punta; contorno de la mandíbula roto en un lado de frente (Kai); cinturilla separada de la camisa vista desde arriba con tallas grandes; pantorrilla con una esquina de lado.
4. Pasar otra vez el comparador sobre la versión actual, con las cinco peticiones de la ronda 2.
5. Rehacer `assets/readme_anime.png`: es de la ronda 1. Escena en `handoff/lineup.sculta`. Convendría incluir a Kai y Rei y actualizar el texto alternativo de `README.md` («Five anime characters…»).
6. Enseñar imágenes al usuario y pedir su opinión.

Si se cambia código Rust hay que recompilar `wasm/sculta.wasm` (`npm run build:wasm`, con `wasm-opt` en el PATH; viene en `S/deps/node_modules/.bin`).

## 6. Mapa del código (`crates/sculta-anime/src`)

| Archivo | Qué tiene |
|---|---|
| `body.rs` | `TORSO`, `LEG`, `ARM` (medidas), `HEAD_Z`, `BUST`/`PECS`/`SEAT` y `Swell` (volúmenes), `fullest()`, `arm()`, `leg()`, `bones()` |
| `head.rs` | `LOOPS`, `FALL_JAW`, `RISE_JAW` (cara), `neck_shade` y `arm_shade` (sombra pintada), `neck_normal`, `jaw_edge` |
| `character.rs` | Montaje, normales de cara, cuello y pelo, avisos `odd_proportions` |
| `cloth.rs` | Toda la ropa: `form` (caída), `shell` (torso y mangas), `SKIRT`, pliegues pintados |
| `hair.rs`, `pose.rs`, `parts.rs` | Peinados, posturas, palabras y límites del lenguaje |

- Medidas de cabeza en alturas de cabeza: barbilla `y=0`, coronilla 1, cara hacia +Z. Las del cuerpo son proporciones de `girth` y alturas de `MARKS`.
- El cuello y los brazos llevan sombra pintada. Si la luz les pone otra encima aparecen bordes duros: por eso las normales del cuello miran hacia arriba.
- Documentación del lenguaje: `ANIME_TOPIC` en `crates/sculta-lang/src/lib.rs`, `skills/sculta-anime/SKILL.md` y `examples/anime/README.md`.

## 7. Herramientas de render y medida

La carpeta temporal del chat anterior no se conserva. Se reinstala así (S = carpeta temporal del chat nuevo):

```bash
bash handoff/setup.sh S
SIZE=640 S/tools/go.sh prueba 300 "kai rei" full "0,45,90" face "45"    # imagen: S/prueba/g.png
```

- Vistas: `face`, `bald` (sin pelo), `body` (maniquí), `full`, `bust`, `arm`, `hand`, `eye`. Ángulo `45^-20` = 45° visto desde abajo.
- `CAST=figs.txt` cambia de reparto. Archivos en `S/lab`: `cast` (los siete personajes), `figs` y `seat` (tallas), `m` y `men` (hombres), `hairs`, `faces`, `tops`, `bodies`.
- `S/tools/ed.py`: edición por reemplazos que solo escribe si encajan todos.
- `node S/tools/dump.mjs X.vrm S/dump/z_X.json` y después `python3 S/tools/contour.py z_X` (contorno de la cara) o `seatprof.py X` (perfil del glúteo).
- `handoff/guia-anatomia.md`: medidas de modelos profesionales reunidas por el agente investigador.

Pruebas:

```bash
cargo test -p sculta-anime --test character --config 'profile.test.opt-level=1' --config 'profile.dev.opt-level=1'
cargo clippy -p sculta-anime --all-targets
npm test
```

**Modelos de referencia, solo para medir:** no se copian mallas ni texturas al repositorio ni se publican renders suyos. Son `madjin/vrm-samples`, `vrm-c/vrm-specification` y `makehumancommunity/mpfb2` (anatomía CC0, usar solo cuerpos adultos). `mh.py` espera el último en `/home/user/makehumancommunity/mpfb2`.

## 8. Normas

- Los agentes anteriores no se pueden reanudar desde otro chat. Si hace falta comparar, lanza uno nuevo con las cinco peticiones, las rutas y la orden de no editar el repositorio.
- No envíes datos personales del usuario a servicios externos.
- La carpeta `handoff/` es solo para el relevo. Bórrala antes de fusionar la rama.

## 9. Mensaje para pegar en el chat nuevo

> Continúa el proyecto sculta-anime en la rama `claude/quirky-mccarthy-d877xv`. Lee entero `handoff/HANDOFF.md` y síguelo. Empieza por los pendientes de la sección 5 y enséñame imágenes. Cuando llegues a 800k de contexto, para y crea un handoff nuevo para cambiar de chat.
