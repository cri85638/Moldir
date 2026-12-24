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

**Ronda 3 (hecha, a falta de la opinión del usuario):**

> «Ten especial atención a que los cuerpo tengan congruencia y sean anatómicamente correctos al cuerpo humano en todo»

Al final de este turno se le enseñaron un antes/después de los maniquíes y el reparto completo.

**Ronda 4 (la actual):** nueva forma de trabajar, con sus palabras:

> «Vamos a cambiar el proceso vamos a ir parte por parte del cuerpo y no cambiamos de parte del cuerpo hasta que esta quede lista, iniciaremos con la cabeza.»

- **No pases a otra parte hasta que el usuario apruebe la actual.** Orden: cabeza (en curso) y después la axila, que marcó como «anti natural»: quiere pliegue delantero, trasero y hueco realistas.
- Eligió «dupe ajustable» de dos modelos CC0: **Sakurada Fumiriya** para el hombre y **Sendagaya Shino** para la mujer. Son excepción a la regla de no usar mallas ajenas: solo estos dos, y por ser CC0.
- Hecho: `crates/sculta-anime/data/heads.bin` (forma, párpados, pestañas, cejas, orejas y degradado de piel de ambos), leído por `src/kin.rs`; `Face::kin` va de 0 (mujer) a 1 (hombre). La cara y el cuello ya no reciben sombra de la luz: está pintada (`paint_skin`, `paint_neck`). El cuello se dobla con el cuerpo.
- El usuario marcó la mandíbula: en el hombre baja hasta un ángulo bajo la oreja y sube recta al lóbulo; en la mujer se curva hacia abajo. Corregido con el borde real de las mallas (`JAW` en `fithead.py`, leído con `ridge.py`).
- Se regenera con `refhead.py` (lectura), `handoff/data/grid0.txt` (superficie base, copiar a `S/`; `fit_chin.npy` también), `fithead.py` y `bakehead.py`. Necesita `madjin/vrm-samples` en `S/vrm-samples` y un venv con `numpy pillow opencv-python-headless mapbox_earcut`. Comparación: `CAST=heads.txt` y `cmp.py`.
- itch.io exige verificación anti-robots: no se puede descargar desde aquí. Si el usuario quiere modelos de allí, tiene que subirlos.
- Falta: su visto bueno; el pelo (aún es el anterior, solo se apoya en la cabeza nueva); rehacer `assets/readme_anime.png` cuando acabe la ronda.

## 3. Estado

| Tema | Estado |
|---|---|
| Proporciones | Muslo y espinilla iguales, codo en el 54 % del brazo, la punta de los dedos a medio muslo, hombros más anchos que la cadera. Tablas `LEG` y `ARM` medidas en cuatro direcciones sobre un cuerpo adulto de MakeHuman (CC0) y estilizadas un 15-20 % |
| Pies | Pie descalzo completo con tobillo, talón y cinco dedos (`foot_mesh`). `wear("barefoot")` lo muestra; `wear("socks")` detrás da solo calcetines |
| Marcas de anatomía | Clavículas, columna, omóplatos, rodillas; pectorales, abdomen y gemelos con `muscle`. Se ven en `show="body"` y en la piel descubierta |
| Hombros y glúteo | `round_shoulder` y `round_seat` suavizan piel y ropa: ya no hay esquinas |
| Cuello y mandíbula | La sombra termina en un anillo propio de la malla (`Head::under`): un solo borde limpio de 0° a 90° y desde abajo |
| Posturas | `hips` apoya las manos en la cadera, `walk` balancea el brazo contrario, `peace` apoya los dos pies, puño cerrado. Ojo: en `UpperArm` el giro X solo tuerce el brazo; para adelantarlo o atrasarlo se usa Y |
| Ropa | Pantalón recto sin esquina en rodilla o gemelo, camiseta de cuello cerrado, shorts, cuello marinero, jersey sobre cadera grande |

**Comprobado:** 24/24 pruebas de `sculta-anime`, 7/7 de personajes en `sculta-lang`, clippy sin avisos en `sculta-anime`, `npm test` correcto con el WASM recompilado. No se volvió a abrir el editor web ni se pasó la suite completa del repositorio. El comparador revisó la versión anterior a la última tanda de arreglos: de sus 12 defectos se corrigieron todos menos los de la sección 5.

**Fallan 5 pruebas que no son de este trabajo**, igual que en el commit original `a589048`: `test_documented_limits_and_actionable_limit_errors`, `test_topic_usage_hints_on_error_and_spec_discovery`, `statement_level_for_gives_actionable_comprehension_error`, `pipe_camera_and_light_names_point_to_the_render_step` y `ledger_cli_splits_real_mcp_journal_into_five_buckets`.

## 4. Decisión que se mantiene

Las tallas grandes de pecho y glúteos son **solo para figuras adultas**. `Figure::fullest()` permite hasta 3 si la base es `woman` o `man` y tiene proporciones adultas (al menos 6,8 cabezas y 1,50 m). En `girl` y `boy` el tope es 0,70 aunque se pida más, y se avisa. Hay una prueba que lo vigila (`full_figures_are_for_grown_women`). No la quites. Aoi, Yuki, Mio y Ryu son adolescentes; Sora, Rei y Kai son adultos. Todo va vestido y sin tono sexual. Se le explicó al usuario en el mensaje final de la ronda 3.

## 5. Pendiente, por orden

1. Recoger la opinión del usuario sobre la ronda 3 y seguir por ahí.
2. Detalles pequeños que quedan: rayas del cuello marinero algo revueltas en lo alto del hombro, vistas de frente; la boca de la manga corta se ve poligonal con el brazo levantado (`strong`); un punto claro entre el pelo corto por detrás (Kai a 135°); a 75° asoma una raya de la pestaña del ojo lejano sin flequillo.
3. El editor web (`extras/anime-editor/app.js`) aún no ofrece «Descalzo».
4. `check_budgets.py --native target/release/sculta` falla en CI: 7,49 MB frente a un límite de 4,5 MB. Ya fallaba antes de la ronda 3 (7,39 MB). El WASM sí cabe (3 029 824 bytes de 3 200 000).
5. Sin revisar: expresiones, física del pelo, los once peinados y otros visores.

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
- Maniquí: vistas `foot`, `knee`, `hip` (con `MAN=1` también `arm`, `bust`, `hand` sin ropa). `CAST=poses.txt` son todas las posturas.
- Anatomía: `OBJ=1 CAST=bodies.txt S/tools/go.sh body 330 "woman man" body 0` y luego `python3 S/tools/anat.py S/body mhF woman mhM man` (articulaciones y secciones frente al cuerpo real) o `sect.py` (secciones en ocho direcciones).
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

**Modelos de referencia, solo para medir** (salvo Sakurada y Shino, ver ronda 4)**:** no se copian mallas ni texturas al repositorio ni se publican renders suyos. Son `madjin/vrm-samples`, `vrm-c/vrm-specification` y `makehumancommunity/mpfb2` (anatomía CC0, usar solo cuerpos adultos). `mh.py` espera el último en `/home/user/makehumancommunity/mpfb2`.

## 8. Normas

- Los agentes anteriores no se pueden reanudar desde otro chat. Si hace falta comparar, lanza uno nuevo con las cinco peticiones, las rutas y la orden de no editar el repositorio.
- No envíes datos personales del usuario a servicios externos.
- La carpeta `handoff/` es solo para el relevo. Bórrala antes de fusionar la rama.

## 9. Mensaje para pegar en el chat nuevo

> Continúa el proyecto sculta-anime en la rama `claude/quirky-mccarthy-d877xv`. Lee entero `handoff/HANDOFF.md` y síguelo. Empieza por los pendientes de la sección 5 y enséñame imágenes. Cuando llegues a 800k de contexto, para y crea un handoff nuevo para cambiar de chat.
