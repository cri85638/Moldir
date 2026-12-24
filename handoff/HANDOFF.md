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

**No pases a otra parte hasta que el usuario apruebe la actual.** La **cabeza está aprobada entera**:

> «Si apruebo la cabeza completa, pero créame el hand off para cambiar de chat»

Al enseñarle la axila pidió dejarla para el final:

> «Aún no vamos a hacer eso, quiero terminar de hacer el cuerpo de los dos, compara nuestros cuerpos con los modelos profesionales»

Se le enseñó la comparación con dos cuerpos base de VRoid (`fem_vroid.vrm` y `masc_vroid.vrm` de `vrm-samples`, solo para medir) y aprobó este orden:

> «Si lo apruebo, pero aún no hagas la parte de la ropa»

**No toques la ropa** hasta que lo diga. No se corrige aunque la piel asome; se apunta aquí abajo.

### El cuerpo, mujer y hombre a la vez: base aceptada; tipos y huesos del busto enseñados, FALTA SU VISTO BUENO

Al ver el primer torso modelado a mano dijo:

> «Todavía le falta bastante detalle, tanto los glúteos de los dos, hombre y mujer, en los cuales no hay la separación entre ambos, como la forma del Busto en la mujer, que no es ni siquiera muy parecida a la del profesional. En el profesional son más como globos de agua y lo tuyo son más como triángulos suavizados. […] En cuanto al hombre, su pecho está demasiado marcado Y en las dos, la parte entre el pubis y el abdomen es inexistente. […] ( no muestres los modelos 3D sólidos completos en gris, que solo se vean en tipo malla)»

> «Veo que una parte del problema es que usas muchas subdivisiones en la malla, tu densidad de malla es mucha, intenta copiar las mallas de los modelos profesionales»

**Regla nueva: al usuario, el cuerpo solo se le enseña en malla** (`malla.mjs`, `mallas.sh`), nunca en sólido gris. El barro (`cerca.sh`, `cp.sh`) es solo para revisar uno mismo.

**Qué se hizo:** la piel ya no se genera con filas y tubos. Es la malla de dos cuerpos CC0 de VRoid, `HairSample_Female` y `HairSample_Male` (mismo cuerpo base que el `fem_vroid` que se le enseñó; ese y `masc_vroid` son «Other» y no se copian). 8 400 triángulos en la mujer y 8 000 en el hombre; antes 55 200. Con ella llegaron axila, codos, manos con uñas, rodillas y pies con arco, así que los pasos de cadera, piernas, brazos, manos, pies y axila están hechos a la vez.

- `data/bodies.bin` (130 kB) y `src/bodies.rs`: media malla en cuadros, pesos de los huesos, aro del cuello y cuánto separa el busto la piel de las costillas. Se rehace con `python3 S/tools/horneacuerpo.py && python3 S/tools/bodiesbin.py crates/sculta-anime/data/bodies.bin`.
- `Figure::skin` (`body.rs`): cada punto conserva su sitio en torso, pierna o brazo y se mueve lo que ese sitio de la figura difiere del cuerpo original (`Figure::model`). Con las medidas normales sale el cuerpo tal cual.
- Las tablas `MARKS`, `TORSO`, `LEG` y `ARM` se midieron en esos cuerpos (`S/tools/tablascuerpo.py`), por sexo, y la ropa las sigue. Las proporciones son las profesionales: rodilla más alta, espinilla más larga que el muslo, brazo y antebrazo iguales. Las pruebas de anatomía se cambiaron a esas medidas.
- Busto: `busty()` (menos de 1 se hunde hacia las costillas, más de 1 crece como una bola). Pecho del hombre: `plate()`, solo lo que pasa de su músculo base (0,6).
- Adolescentes: torso liso como un maniquí (`grown` falso), como se prometió.
- El cuello de la cabeza y el cuerpo se unen en `root_of_neck`, en el aro `head::COLLAR`.
- Lo vigila `bare_bodies_have_the_forms_of_finished_ones`.

**Ropa: no se rediseña hasta que él lo diga.** Solo se tocó lo justo para que siga cubriendo: `SKIRT` algo más ancha, la piel que queda bajo la tela se hunde 5 a 9 mm (`Character::build`) y los zapatos siguen al tobillo (`Figure::heel`). Queda apuntado: agujeritos en la axila de casi todas las prendas (la ropa sigue con la unión vieja del brazo, `torso_half`) y piel a la vista junto al cuello del suéter del hombre.

**Herramientas:** `S/tools/cp.sh torso "woman man"` compila y deja los maniquíes en `S/ya` (repartos en `lab/bodies.txt`); `S/tools/mallas.sh "fem woman" 0.80 0.46 "0,45,90,180" salida.png` y `malladetalle.mjs` sacan las mallas; `S/tools/barro.sh sal "woman man"` las cuatro posturas del brazo; `S/tools/tabla.py`, `seccion.py` y `busto.py` comparan cortes; `S/tools/licencias.py` lista las licencias; `S/tools/pruebas_partes.sh filtro` pasa solo algunas pruebas.

**Pidió ver todos los cuerpos** («Muéstrame tus múltiples modelos de cuerpo de hombre y de mujer para los diferentes personajes, todos en malla»). Al verlos, con las mejoras que se le propusieron (cuerpos anchos con barriga, abdomen y espalda en los musculosos, tipos con nombre), dijo:

> «Bien, haz todo lo que dices que puedes mejorar y agrega huesos a los senos y busto de las mujeres, para que puedan tener algo de físicas»

**Hecho y enseñado; falta su visto bueno a esto último:**

- **Tipos de cuerpo:** `body("slim|athletic|muscular|curvy|stout|petite")` (`BUILDS` en `parts.rs`), también en el editor («Tipo de cuerpo»). Son factores sobre la base; las claves de la misma llamada mandan. `curvy` solo para `"woman"`; en adolescentes solo cambia la complexión. Aoi es `petite`, Yuki `slim` y Mio `athletic`.
- **Cuerpos anchos:** la cintura crece de las costillas a la cadera (`torso`) y hay barriga (`belly`, cuarto campo de `Form`, que la ropa también sigue). Piernas gruesas, más separadas (`stance` mueve los zapatos).
- **Músculos:** `relief` marca abdomen, oblicuos, columna y dorsales desde `muscle` 1,2 más o menos. Sus filas caen sobre las filas de puntos de la malla; si se cambia la malla hay que volver a mirarlas (`cargo run --release --example filas` en `S/lab`).
- **Huesos del busto:** `leftBust`, `rightBust` y sus puntas `...End`, hijos de `upperChest`, con un muelle cada uno (`Character::bust`). **Solo mujeres adultas** (`Figure::breast` usa el mismo límite que `fullest`); no quitar ese límite ni su prueba. `body(sway=0..1.5)` y «Movimiento del busto» en el editor; 0 los quita. La ropa se mueve con ellos (`on_breast` en `skin_at`). El viento del editor no los empuja.
- Medido en three-vrm (`bash S/tools/bundle_muelle.sh` una vez y `node S/tools/muelle.mjs S/cu rei,sora`): 3 a 4 mm al andar, 8 a 17 mm al saltar, para en menos de 0,2 s. `S/tools/huesos.mjs` (antes, `bundle_huesos.sh`) los dibuja sobre la malla.
- **Ropa, lo mínimo:** la blusa sigue a la falda cuando el cuerpo es más ancho que ella (`stout` en `form`).
- Pruebas nuevas: `bodies_come_in_named_builds` y `only_a_grown_womans_bust_hangs_on_bones`. El editor se prueba con `node S/tools/editor_cuerpos.mjs` (y `editor_cuerpos.mjs fotos`).

Las hojas se hacen con `MAN=1 MANVRM=1 lab cuerpos.txt ../cu`, `SIZE=64 VRM=1 lab cast.txt ../cu full:0`, `mallavarias.mjs`, `mallatorso.mjs` y `reparto.py`. A los adolescentes se les enseña siempre vestidos.

**Pidió un personaje por cuerpo** («Genérame un personaje por cada cuerpo con todo lo demás aleatorio»). `bash S/tools/azar.sh 7` sortea 13 adultos vestidos (siete mujeres, seis hombres) y deja en `S/azar` las hojas en color, los `.vrm` y las recetas; otro número da otro reparto. Las recetas enviadas están en `handoff/azar`. Al verlos se corrigió que la pantorrilla atravesara calcetas y botas (`Figure::stocking`, medido con `cargo run --release --example pierna` en `S/lab`; hojas con `S/tools/pies.sh`). Pendiente para la ropa: con `pose="hips"` las manos entran en el saco del cuerpo robusto, y se ve blanco o piel junto al cuello de sacos y suéteres.

**Después de que lo apruebe:** la ropa, si él lo dice, empezando por la unión de las mangas.

### Ronda 13: ajustes del editor que nunca salgan feos, busto, tipos, cuerpo bajo la ropa y físicas (EN CURSO)

El usuario descargó el editor en su computadora y escribió:

> «Claudio. Mira, descargué en mi computadora el editor de personajes y me puse a jugar un poco con él. Veo muchísimas fallas. Para empezar, cuando se hacen, por ejemplo, los ajustes de nariz, boca, cráneo, todo eso, la mayoría de los ajustes están muy mal. Tiene muchos problemas de que hace atrocidades muy feas. Entonces no sé si hay forma de corregir eso, porque salen caras de repente muy feas, muy antiestéticas. Me gustaría que absolutamente todo lo que salga sea generalmente estético, bonito a la vista. También, por ejemplo, el busto de la mujer, cuando se agranda, no lo hace muy bien respecto a lo humanamente normal. Queda muy caído y muy hacia abajo. Queda extraño. También me gustaría que corrijas todo eso. No me gusta. Intenta probar algo como en Blender, la opción que da de que cuando mueves un polígono, los de alrededor también como que se mueven para que sea más natural el movimiento. No sé si eso puede ayudar. Luego las físicas, les falta un poco las físicas, y de momento hay que ignorar completamente la ropa. De momento quiero que al cuerpo le des textura completamente, a los dos, hombre y mujer, en todas sus variaciones, porque se les va a poder quitar y poner la ropa, y queda raro que en tus modelos abajo de la ropa está vacío, no hay cuerpo. Entonces, que el modelo del cuerpo siempre esté ahí, incluso con la ropa. Le vas a dar textura, pero no quiero que muestres absolutamente nada de eso en el chat. Lo vas a dejar únicamente para el archivo. No quiero que abras ninguna imagen en la que se vea el personaje sin ropa dentro del chat. Todo debe quedar en el archivo que voy a abrir para el editor. Investiga con más modelos profesionales cómo funciona los tipos de cuerpo, como el atlético, el delgado, qué cambia y cómo puedes adaptarlo mejor al nuestro. También investiga cómo hacer eso de los ajustes y que no queden raros. No sé si poner una limitante o algo, pero ajusta todo eso.»

> «Aquí no me gusta el cambio de cómo se afinó el mentón, redondeado queda mejor, corrije y continúa en lo que estés»

> «Antes de que hagas la parte de la textura del cuerpo haz un guardado se seguridad»

**Regla fija nueva: no abrir ni enviar NINGUNA imagen del cuerpo sin ropa** (tampoco malla, barro ni la textura suelta). Se comprueba con números y pruebas; para mirar, solo personajes vestidos (`S/tools/vestidos.sh`).

**Hecho (falta que él lo vea en el editor):**

- **Cabeza (`bend.rs`):** la cabeza se construye siempre como la CC0 terminada y cada medida es un campo suave que arrastra piel, orejas, ojos, cejas, boca, pelo y gafas (como la edición proporcional de Blender). `Face::limits()` da el margen de cada medida, sacado de 10 cabezas VRoid y de los controles de MakeHuman; `Face::settled()` modera combinaciones extremas, evita contornos huecos y separa labios, nariz, cejas y pestañas. El mentón redondo reproduce el contorno aprobado (medir con `S/tools/menton.py`); una barbilla larga o bajo mandíbula fina también queda redonda. **Le gusta el mentón redondeado, no afinado.** Hojas al azar: `python3 S/tools/carasazar.py woman S/ex/r 36 21 extremos`.
- **Busto:** lo que pasa de 1 es una cúpula sobre las mismas costillas (`Swell::dome`): crece hacia delante y arriba, con el pliegue fijo. Medir con `cargo run --release --example busto` y `--example liso`.
- **Tipos:** `BUILDS` por sexo con las medidas de MakeHuman; brazos y piernas engordan en la carne y casi nada en codo, muñeca, rodilla y tobillo (`arm_flesh`, `leg_flesh`); `Shape::LIMITS` y `Shape::settled()` mantienen el cuerpo proporcionado; mejillas y mandíbula acompañan al cuerpo (`Character::settled`).
- **Piel (`skin.rs`):** imagen de 2048 × 1024 con sitio propio para torso, piernas, brazos, manos, pulgares y pies (`ENDS`, `spot` en `body.rs`). El color de cada punto sale de las texturas CC0 de los mismos dos cuerpos (`S/tools/tonos.py`, 3 bytes por punto en `bodies.bin`; las uñas son piezas `Nail`). Que nada se pise en la imagen lo mide `cargo run --release --example pisa`. La capa base (top y short en la mujer, short en el hombre) va pintada en la propia textura (`skin::under`); así la llevan también los modelos de VRoid. Color: `body(under=)`. Con blusa marinera, sin tirantes.
- **Cuerpo completo bajo la ropa (`fit.rs`):** solo adultos (`Figure::whole`). La piel cede donde la tela queda cerca y copia sus pesos (`under`), también con los brazos abajo (`dent`); los pies se meten en el zapato (`Tailor::into_shoes`). `cargo run --release --example asoma "filtro"` cuenta los píxeles de piel que asoman sin guardar imágenes; `--example fuera` da los puntos.
- **Quitar ropa:** `wear("no_top")`, `wear("no_bottom")`. **Solo mujer y hombre con medidas de adulto; a los adolescentes no se les quita y su piel tapada no va en el archivo. No quitar ese límite ni sus pruebas** (`only_grown_ups_take_clothes_off`, `a_plain_layer_is_part_of_the_skin`, `grown_ups_are_whole_under_their_clothes`).
- **Físicas:** busto con el freno de VRoid (0,08 a 0,11; antes 0,22 a 0,28): 4 a 6 mm al andar, 12 a 25 mm al correr o saltar. Pelo un 25 % menos rígido, se mueve un 20 a 45 % más y choca igual o menos (`choque.mjs`).
- **Editor:** márgenes de cada control sacados del motor (`limits` en `examples/measures.rs`; lo que no hace nada en ese personaje no se ofrece), «Con ropa / Sin ropa» y «Sin prenda», color de la capa base, movimientos Correr y Agacharse, y «Sacudir» (arrastrar al personaje). La piel y la cara ya no se repintan al mover medidas que no las cambian. Se prueba con `node S/tools/ajustes_wasm.mjs` (cada control a sus dos topes en el motor, unos 10 minutos), `node S/tools/editor_ajustes.mjs` (la interfaz; `sacudir` para solo eso) y `node S/tools/editor_foto.mjs` (fotos, solo vestidos). Ninguna saca imágenes sin ropa.
- **Medidas que se acompañan:** cadera y muslo se arrastran entre sí (`torso` y `leg_round`), ninguna parte se aleja mucho del resto (`Shape::settled`), el pantalón cae de la cadera al muslo (`fall`), y los brazos que cuelgan se abren si la cadera o la falda es ancha (`into_hips` en `parts.rs`, `hang` en `moves.js`). Hojas al azar, siempre vestidas: `python3 S/tools/cuerposazar.py woman ex/c 27 5 extremos`.

**Pendiente apuntado (ropa, cuando él lo diga):** agujerito de la tela en la axila al andar, por el que se ve algo de piel en los cuerpos musculosos; mangas de la unión vieja; manos que entran en el saco del cuerpo robusto con `pose="hips"`.

### Ojos y cejas: aprobados

> «Bien me gustó y apruebo por completo los ojos y cejas»

> «Vamos a perfeccionar la cabeza, quiero que hagas que los ojos tengan profundidad, que no se vean planos, además de muchas variaciones en cuanto a forma y color, que una capa sea la variación de la forma y otra la variación del color, que también tenga una variedad de cejas amplia»

> «Los ojos que llevas si me gustan, pero también me gustaría que pusieras de este estilo» (con tres láminas de ojos anime: cuñas y alas gruesas, picos, nube, pestañas sueltas, trazo fino, rasgados, delineado ahumado, párpado con sombra, iris planos o con círculos, pupila de punto)

Se le enseñaron diez hojas con todo. Lo que hay:

- **Forma:** `eyes("palabra")`, 40. Las 19 primeras llevan las pestañas pintadas de la cabeza CC0 (las que ya le gustaban); las 21 siguientes tienen contorno propio (`Lids`) y pestañas dibujadas. Claves `peak top bottom inner outer fold shadow`.
- **Pestañas:** `lashes("palabra")`, 18 (`src/lashes.rs`, tabla `INKS`): banda, ala, picos y pestañas inferiores hechos con números. Cada forma trae las suyas y se pueden cambiar aparte.
- **Color:** `iris("palabra")`, 40 paletas, 12 dibujos, 8 pupilas, 6 brillos, `left=` para un ojo de otro color.
- **Cejas:** `brows("palabra")`, 29: 19 con pelos y 10 de borde limpio (desde `CLEAN`), `slit=` para el corte.
- **Profundidad:** globo hundido (`sink`), iris en cuenco (`BOWL`), brillo flotante (`shine`), pared oscura arriba y piel abajo (`RIM`), delineado pintado en la piel junto al párpado (`Spot::rim`) y un borde que no se estira al cerrar (`hem` en `eye_rings`). El rubor de los ojos sigue su tamaño y su sitio (`Spot::unmoved`).
- Los siete personajes de ejemplo y el editor web ya los usan (pestañas «Ojos», «Color» y «Cejas»).

### Mirada móvil y barbilla: aprobadas («Lo apruebo y hay que pasar al pelo»)

> «Si, añade la la mirada móvil, pero también quiero ver algo de un ajuste en la cabeza porque noté que la barbilla está muy puntiaguda en algunos personajes femeninos como yuki, sora y reí»

- **Mirada:** huesos `leftEye` y `rightEye` (`Head::pivot`), `lookAt` de tipo hueso en el `.vrm`, `look="ahead|left|right|up|down"` o `(izquierda, arriba)` en `character()`, y botón «Te mira» en el editor. Límites en `pose::LOOK`. El borde del globo se hunde bajo los párpados (`sink`) para no atravesar la piel; lo vigila `eyes_look_around_under_the_lids`.
- **Barbilla:** `Head::round_chin` ensancha la punta (`point` por debajo de 0,5 es más redonda) y una barbilla larga también se ensancha. Base `woman`: `chin=1.03 point=0.35`. Yuki, Sora y Rei tienen valores nuevos. Lo vigila `chins_of_women_are_round`.

### Pelo: aprobado

Aprobó el pelo, los 27 peinados nuevos y el pelo fino. Lo que hay, por si pide cambios:

> «Si mejora como tú dices e intenta hacer una prueba en la que a los mechones de pelo modelado les pongas una textura súper realista de pelo fino, con transparencia para ver que tal queda, esto solo va a ser una prueba»

**Ronda 8:**

1. **Coronilla:** la tapa sigue la misma superficie que los mechones (`on_shell` + `shell`), sin escalón ni rendijas.
2. **Raya de atrás:** el pelo recogido es una sola superficie peinada con surcos (`combed` → `ridged`), con raya limpia.
3. **Coletas:** 15 mechones finos alrededor de su línea (`TAIL`), con la goma a la vista.
4. **Largo por detrás:** los tonos de las capas se igualan hacia abajo (`tone` en `paint_hair`), ya no hay corte seco.
5. **Perfil de Sora y Rei:** mechones de debajo hasta el cuello del vestido; se mueven con la melena.
6. **Brillo:** un aro de luz continuo con dientes finos arriba y abajo.
7. **`messy`:** mechones sueltos también en los lados (`FLICKS`). **`short`:** cortado alrededor de la oreja, pegado en la nuca (`crop` en `shell`).
8. **Siete peinados nuevos** (18 en total): `braid`, `twin_braids`, `half_up`, `wolf`, `curly`, `undercut`, `slick`. Además `curls=0..1` en cualquier peinado y `tails(braided=true)`; tipos de coleta nuevos `low` y `half_up`. `Cut` guarda el rapado y el peinado hacia atrás. Todos están en el editor web.

Choques con el cuerpo, medidos: 0 a 0,028 % en los siete personajes; en los nuevos, 0 a 0,019 %; `hime`, 0,047 %.

Después contestó:

> «Agrega otros 20 peinados, pero más estilo medievales e investiga cómo funciona lo que te digo del pelo fino como textura, y cómo hacer que se vea bien, porque no me termina de convencer pero se que se puede mejorar»

**Ronda 9:**

- **20 peinados medievales** (38 en total): `crown_braid maiden temple_braids ram_horns long_braids crespine coazzone valkyrie shieldmaiden braided_bun loop_braids princess florentine tonsure page bowl norman viking suebian squire`. Las piezas están en `src/hair/plaits.rs`: trenzas por cualquier línea (`plait`), coronas, caracoles, redes de oro, nudo, cinta cruzada, diadema de metal y perlas. Se combinan con cualquier peinado: `braids("band|thin|rows|crown")`, `tails(..., wrapped=, knotted=)`, `hair(fillet=, pearls=, metal=)`. Cortes nuevos: `Cut::Bowl`, `Norman`, `Tonsure`. Los mechones de una misma línea van más finos donde se juntan (`now` en `ridged`), o la línea de tinta llena los surcos.
- Fuentes: la búsqueda web da resúmenes, pero la red no deja abrir las páginas. Escudera, princesa y vikingo son más de fantasía que históricos; se le dijo.
- La segunda prueba de pelo fino, hecha con cintas, le gustó, y pidió más:

> «Me gustó bastante la última prueba de pelo fino, pero creo que se puede mejorar aún más, investiga a profundidad e implementa mejoras»

**Pelo fino, tercera prueba (ronda 10): APROBADA.** Dijo:

> «Si lo apruebo, de los peinados medievales solo falta que por ejemplo las dos coletas/trenzas que tienen algo rojo a lo largo de ellas se ponga un poco más grande o algo porque atraviesan el pelo y se ve pelo de por medio»

- **Ya está en el editor** como acabado opcional (pestaña Pelo → «Acabado»: Anime o Pelo fino, con tres controles): `extras/anime-editor/groom.js` (peinado) y `fine.js` (luz). El `.vrm` se descarga siempre con el pelo anime. Se prueba con `S/tools/editor_fino.mjs` (móvil) y `editor_fino.mjs pc`; solo, porque sin tarjeta gráfica tarda unos 3 minutos.
- **Cintas de las trenzas, corregidas:** eran aros redondos sobre una trenza más ancha que gruesa. Ahora son una cinta plana con la forma de la trenza (`ribbon`), que además la aprieta (`drawn` en `Plaited`). Igual con las ligas de la punta y del arranque (`gathered` rellena el hueco). Se le enseñó antes y ahora, y aprobó la cabeza.

El banco de la prueba sigue en `handoff/fino3`. Las dos anteriores están en el historial (commits `dd40130` y `615e99d`).

- **Peinado** (`peinar.js`): cada mechón del modelo es una guía suavizada (`guides`). De ella salen haces de cintas en 4 niveles (`cards`) con un atlas de 16 mechoncitos (`atlas`, 4096 × 2048, haces y dentro hacecillos de un tercio). Encima van hebras sueltas de geometría real, de 0,1 mm, que miran a la cámara (`wisps`), también en el nacimiento del pelo. Los huesos se mezclan entre filas.
- **Sombra de volumen** (`light`): cuenta el pelo en celdas de 5 mm y mira en 18 direcciones. Sustituye al tono distinto por capa, que hacía parches.
- **Luz** (`fino.js`): reflejo, paso y rebote interior de la hebra (R, TT y TRT, aproximación de Karis sobre Marschner, escrita de memoria porque la red no deja abrir el artículo), luz que rebota entre hebras y tiñe la sombra del color del pelo, contraluz y sombra del pelo sobre cara, cuello y ropa.
- **Sin parches:** el relieve de la textura desplaza la profundidad (`relief`), así las cintas que se cruzan se entretejen.
- **Sin grano al moverse** (`live=1`): primero lo opaco y luego los bordes mezclados. Es una sola pasada y es lo que usan la página, el vídeo y las imágenes finales. `live=0` es la transparencia exacta por acumulación.
- Coste: unos 107 000 triángulos de cintas y 44 000 de hebras en Sora. Solo se ha probado en Chromium sin tarjeta gráfica, nunca en un teléfono.
- `fino3/foto.sh` (imágenes), `fino3/video.mjs` (vídeo), `fino3/pagina.mjs` (`prueba-pelo-fino-3.html`, con tono, movimiento y ajustes). Antes hay que crear los `.vrm`: `CAST=cast.txt S/tools/vrms.sh sora,kai,rei` y `CAST=medio.txt S/tools/vrms.sh princess,longbraids,shield`.
- Posible siguiente paso, si lo pide: llevar las cintas a Rust para el `.vrm`, donde cada visor pone su luz y se vería más sencillo.

Detalles menores que se le contaron y no pidió cambiar: el nacimiento del pelo fino algo dentado en peinados tirantes, el paso del lateral a la nuca en `slick`, el flequillo liso de `curly`, las trenzas de sien rozan la oreja con unos trazos oscuros, y las trenzas de los peinados `ram_horns`, `loop_braids`, `temple_braids` y `crespine` van fijas a la cabeza (no se balancean). Se le preguntó en su día si quería más o menos movimiento en flequillo, lados o melena y no contestó.

Se le enseñaron cuatro técnicas y luego una mezcla (prototipo en `handoff/pelo`, ya no hace falta). Eligió:

> «Hay forma de combinar el a y b?, me gustó del B que tiene ya como una forma y aún se mueve pero manteniendo esa forma sin verse completamente estirado el pelo y del A me gustó el acomodado del pelo y la textura que tiene y en capas, no se ve plano»

> «Si me gustó el a+b, pero hay que checar las colisiones con el cuerpo y hacer que el flequillo también tenga ese movimiento»

- **Forma** (`hair.rs`): cada mechón nace con su curva (`Fall`: `bell`, `tuck`, `flick`, `back`, `bend`, `arch`), lleva acompañantes finos (`clump`) y la melena va en tres capas con tonos distintos (`Lock::layer`, franjas de `paint_hair`). El pelo recogido se peina con mechones finos (`combed`).
- **Movimiento:** todo el pelo suelto cuelga de cadenas `VRMC_springBone`, flequillo incluido (`Hair::chains`, máximo `MOST_JOINTS`; el archivo admite 255 huesos). Rigidez, freno y tope por zona en `Character::hair`. VRM endereza cada tramo respecto al anterior, así que la curva se conserva sola. El tope usa la extensión `VRMC_springBone_limit`, que otros visores pueden ignorar.
- **Colisiones:** `Character::balls` (cabeza, cara, cuello, tronco, cadera, pecho, hombros, brazos). Cada cadena choca solo con lo que en reposo tiene fuera, y no exige más holgura que la que tiene en reposo.
- **Medido** en `three-vrm`, malla contra malla, con `S/tools/medir.sh` y `choque.mjs`: puntos del pelo a más de 5 mm dentro del cuerpo, 0 a 0,04 % en los siete personajes y hasta 0,13 % en casos raros; sin choques, el largo pasaba de 0,6 %. Flequillo: las puntas se mueven de 2 a 5 cm.
- **Pruebas:** `all_hair_hangs_on_chains`, `the_balls_follow_the_body`, `hair_swings_and_stays_out_of_the_body` (repite el paso de los visores).
- El editor tiene movimientos (`moves.js`): girar, cabeza, caminar, saltar y viento.

**Corregido en la ronda 7, a petición suya:**

> «Noto que de lado se ve muy grueso el pelo largo y queda raro, corrige eso, además el peso despeinado messy se ve con mucha textura en l parte baja y muy plano arriba tipo bowl corrije eso»

- De perfil, la melena larga cae pegada a la espalda (`rear` en `Hair::locks`); de frente y por detrás conserva el ancho. Los mechones junto a la cara despejan la mejilla y solo van hacia delante bajo la barbilla (`Fall::back` negativo): si caen rectos, se meten en el hombro.
- `messy`: mechones revueltos arriba que rompen el contorno (`TUFTS`, según `wild`) y abajo menos mechones, más anchos y gruesos. Ojo: levantarlos mucho en la coronilla forma asas por las que se ve el cielo.
- Vuelto a medir: 0 a 0,023 % en los siete, `hime` 0,055 %, `messy` 0 %. Figuras de prueba en `handoff/lab/mix2.txt`.

Pendiente menor: las imágenes de Sculta muestran el pelo en reposo, sin física; con los brazos en cruz (T) y girando la cabeza, algún mechón largo queda atrapado un instante en el brazo.

## 3. Historia resumida

| Ronda | Petición | Resultado |
|---|---|---|
| 1 | Quitar la chibi de pelo rosa, mandíbula hundida a 45°, cuerpos de mujer propios, ojos más pequeños, pelo con personalidad | Hecha |
| 2 | Sombra del cuello suave, caras sin picos, pecho y glúteos mucho más grandes en mujeres, hombres con pectorales y brazos marcados y menos tiesos, cuello natural de lado | Hecha |
| 3 | «Ten especial atención a que los cuerpo tengan congruencia y sean anatómicamente correctos al cuerpo humano en todo» | Hecha: proporciones medidas sobre un cuerpo adulto de MakeHuman, pies con dedos, posturas corregidas. Queda la axila |
| 4 | Parte por parte, empezando por la cabeza; «dupe ajustable» de dos modelos | Cabeza hecha. El usuario la dio por casi lista («Ya casi lo logras») y marcó la mandíbula, ya corregida |
| 5 | Ojos con profundidad, capas de forma y color, muchas cejas, y estilos de sus láminas | Hecha y aprobada |
| 6 | Mirada móvil y barbillas menos puntiagudas en mujeres | Hecha y aprobada |
| 7 | Pelo A+B con forma propia, capas, flequillo que se mueve y colisiones | Hecha y aprobada |
| 8 | Los 8 defectos del pelo, 7 peinados nuevos y una prueba de pelo fino realista con transparencia | Hecha; la prueba no le convenció del todo |
| 9 | 20 peinados medievales e investigar cómo hacer bien el pelo fino | Hecha y aprobada |
| 10 | Investigar a fondo y mejorar más el pelo fino | Aprobada |
| 11 | Cintas de las trenzas que dejaban ver pelo; pelo fino en el editor | Hecha; con ella aprobó la cabeza entera |
| 12 | Comparar los cuerpos con modelos profesionales y terminarlos, sin tocar la ropa | Malla profesional CC0 adaptada, pendiente de aprobar |

### Cabeza nueva (ronda 4)

- Sigue a dos modelos de muestra de VRoid **CC0**: **Sakurada Fumiriya** (hombre) y **Sendagaya Shino** (mujer). Con los cuerpos `HairSample_Female` y `HairSample_Male`, también CC0, son la única excepción a la regla de no usar mallas ajenas.
- `crates/sculta-anime/data/heads.bin` guarda forma, párpados, pestañas, cejas, orejas y degradado de piel; lo lee `src/kin.rs`. `Face::kin` va de 0 (mujer) a 1 (hombre). Con todos los controles a 1 sale la cabeza original.
- La cara y el cuello **no reciben sombra de la luz**: está pintada (`paint_skin`, `paint_neck`), como en los originales. El cuello se dobla con el cuerpo. Con el pelo largo suelto las orejas se pegan (`Head::tuck`).
- Mandíbula: en el hombre baja hasta un ángulo bajo la oreja y sube recta al lóbulo; en la mujer se curva hacia abajo. Se leyó de las mallas (`JAW` en `fithead.py`, con `ridge.py`).
- itch.io pide verificación anti-robots: no se puede descargar desde aquí ni abrirle un navegador al usuario. Si quiere modelos de allí, tiene que subirlos él.

**Comprobado en el último commit de código:** 37/37 pruebas de `sculta-anime`, 9/9 de personajes en `sculta-lang`, `npm test` correcto, WASM de 3 374 307 bytes, **174 KB por encima del límite** de `check_budgets.py` (3 200 000) (no se cambió el límite porque el usuario pidió ignorar el tamaño de momento; hay que decidirlo antes de fusionar), y el editor web usado en un navegador, en formato móvil y de PC, sin errores. Eso del navegador es de la ronda 11; desde entonces no se ha repetido. Suite completa del repositorio (pasada en `a44adf0`, antes de la mirada y la barbilla): 971 pruebas pasan y fallan 7, todas ajenas (abajo). No se han probado otros visores además de `three-vrm`.

**Fallan 7 pruebas que no son de este trabajo.** Cinco ya fallaban en el commit original `a589048`: `test_documented_limits_and_actionable_limit_errors`, `test_topic_usage_hints_on_error_and_spec_discovery`, `statement_level_for_gives_actionable_comprehension_error`, `pipe_camera_and_light_names_point_to_the_render_step` y `ledger_cli_splits_real_mcp_journal_into_five_buckets`. Las otras dos se comprobaron en una copia limpia de `6c1298a`, sin los ojos nuevos, y fallan igual: `mcp_jsonrpc_lists_tools_and_executes_cad_calls` (`sculta-cad`) y `text3d_names_unsupported_characters` (`sculta-core`). También falla `check_budgets.py --native` (7,5 MB frente a 4,5), que ya fallaba antes.

## 4. Decisión que se mantiene

Las tallas grandes de pecho y glúteos son **solo para figuras adultas**. `Figure::fullest()` permite hasta 3 si la base es `woman` o `man` y tiene proporciones adultas (al menos 6,8 cabezas y 1,50 m). En `girl` y `boy` el tope es 0,70 aunque se pida más, y se avisa. Hay una prueba que lo vigila (`full_figures_are_for_grown_women`). No la quites. Aoi, Yuki, Mio y Ryu son adolescentes; Sora, Rei y Kai son adultos. Todo va vestido y sin tono sexual. Se le explicó al usuario en el mensaje final de la ronda 3.

## 5. Detalles pequeños pendientes

- Empalme apenas visible a mitad de la mandíbula, donde la línea de la barbilla se une con la pintada.
- Rayas del cuello marinero algo revueltas en lo alto del hombro, de frente.
- Boca de la manga corta poligonal con el brazo levantado (`strong`).
- Los siete personajes tienen la misma expresión seria en reposo.
- Las pestañas de Sora asoman un poco por fuera de la montura de las gafas.
- En `happy` queda un rubor vertical suave bajo los ojos muy altos (`magical`).
- `assets/readme_anime.png` es de la ronda 3. La cabeza y el pelo ya están aprobados, así que toca rehacerlo; conviene hacerlo después de la axila, que cambia el hombro. Se hace con `handoff/lineup.sculta` (`sculta eval --strict --scene --view front --size 1500 --render`, y recortar a 1840 de ancho).

Si se cambia código Rust hay que recompilar `wasm/sculta.wasm` (`npm run build:wasm`, con `wasm-opt` en el PATH: `S/deps/node_modules/.bin`; antes, `rustup target add wasm32-unknown-unknown`).

## 6. Mapa del código (`crates/sculta-anime/src`)

| Archivo | Qué tiene |
|---|---|
| `eyes.rs` | Formas (`SHAPES`), colores (`PALETTES`), cejas (`BROWS`), párpados (`lids`), globo, iris, brillo y sus pinturas; `Spot` coloca los colores alrededor del ojo |
| `lashes.rs` | Pestañas dibujadas con números (`INKS`) |
| `head.rs` | `LOOPS` y superficie base, `fit` (desplazamiento a las cabezas CC0), `under` (cuello y mandíbula), `ear`, `eye_rings`, `mouth`, `paint_skin`, `paint_neck`, `paint_body` |
| `kin.rs`, `data/heads.bin` | Datos de Sakurada y Shino |
| `body.rs` | `MARKS`, `TORSO`, `LEG`, `ARM`, `ELBOW` (medidas), `BUST`/`PECS`/`SEAT` y `Swell` (volúmenes), `fullest()`, `skin()`, `busty()`, `root_of_neck()`, `bones()`, `skin_at()` (pesos de la ropa) |
| `character.rs` | Montaje de las piezas, expresiones, avisos `odd_proportions` |
| `cloth.rs` | Toda la ropa: `form` (caída), `shell` (torso y mangas), `SKIRT`, pliegues pintados |
| `hair.rs` | Peinados: mechones con su curva (`draped`, `clump`), capas, pelo peinado (`combed`, `ridged`), coletas, cortes, cadenas (`chains`) y su pintura |
| `hair/plaits.rs` | Trenzas, caracoles, redes, nudo, cintas, diadema y perlas |
| `bodies.rs`, `data/bodies.bin` | Los dos cuerpos CC0 de los que sale la piel |
| `pose.rs`, `parts.rs` | Posturas, y palabras y límites del lenguaje |

- Medidas de cabeza en alturas de cabeza: barbilla `y=0`, coronilla 1, cara hacia +Z. Las del cuerpo son proporciones de `girth` y alturas de `MARKS`.
- En las posturas, el giro X de `UpperArm` solo tuerce el brazo; para adelantarlo o atrasarlo se usa Y.

## 7. Herramientas de render y medida

La carpeta temporal del chat anterior no se conserva. Se reinstala así (S = carpeta temporal del chat nuevo):

```bash
bash handoff/setup.sh S
SIZE=640 S/tools/go.sh prueba 300 "kai rei" full "0,45,90" face "45"    # imagen: S/prueba/g.png
```

- Vistas: `face`, `bald` (sin pelo), `eye`, `full`, `bust`, `body` (maniquí), `arm`, `hand`, `foot`, `knee`, `hip` (con `MAN=1`, estas sin ropa). Ángulo `45^-20` = 45° visto desde abajo. Vista y ángulos van siempre en pares.
- Vistas sin pelo de los ojos: `ojo` (los dos) y `lado` (primer plano de uno). Si solo se piden `ojo`, `lado` o `bald`, se monta solo la cabeza y va mucho más rápido.
- Hojas con todas las palabras de una parte: `SIZE=720 S/tools/hoja.sh formas girl eyes 5 440 0.24 0.70 "Título"` deja `S/formas.png` (partes `eyes`, `iris`, `brows`, `lashes`; los nombres en español están en `S/lab/*.lab`). `st`, `cb`, `dp` y `exn` son los repartos de dibujos del iris, combinaciones, profundidad y expresiones.
- **Pelo.** `S/tools/pelos.sh p1 "bob long messy" "0,45,90,180"` deja la hoja `S/p1.png` (nombres de `S/lab/hairs.txt`). `CAST=mix2.txt SIZE=640 S/tools/go.sh lado 480 "sora rei messy" face "0,45,90,180"` es la vista de cerca más útil: mira siempre el perfil a 90° y la silueta por detrás.
- **Choques y movimiento del pelo.** `CAST=cast.txt S/tools/vrms.sh rei,sora` escribe los `.vrm` en `S/ha` y empaqueta el medidor; `node S/tools/choque.mjs S/ha rei,sora` mide cuánto pelo entra en el cuerpo (`NOCOL=1` mide sin choques, como control); `raros.txt` tiene cuerpos y pelos extremos. `peli.mjs` graba fotogramas para vídeo (se unen con `ffmpeg`) y `tira.mjs` hace tiras. `node S/tools/editor_pelo.mjs` prueba los movimientos del editor (necesita `S/editor.html`).
- Editor web: `EDITOR_DEPS=S/deps node extras/anime-editor/build.mjs S/editor.html` y luego `node S/tools/editor_ojos.mjs`, que lo usa como una persona, en PC y en móvil.
- `CAST=archivo.txt` cambia de reparto, en `S/lab`: `cast` (los siete), `heads` (cabeza base de hombre `k` y mujer `w`), `ojos`, `ex` (expresiones), `poses`, `bodies`, `figs`, `seat`, `mix`, `men`, `hairs`, `tops`, `bare`.
- Comparar con los originales: clonar desde `/` con `GIT_LFS_SKIP_SMUDGE=1 git clone --depth 1 https://github.com/madjin/vrm-samples S/vrm-samples`, luego `node S/tools/sheet.mjs S/vrm-samples/vroid/beta/Sakurada_Fumiriya.vrm S/pro/K head` y `.../Sendagaya_Shino.vrm S/pro/W1 head`, y `CAST=heads.txt SIZE=900 S/tools/go.sh hd 640 "k w" bald "0,45,60,90"`. Después `cmp.py` (cabezas) o `jawsheet.py` (mandíbula).
- Rehacer `heads.bin` (solo si se cambia la forma): venv con `numpy pillow opencv-python-headless mapbox_earcut` y, por orden, `fithead.py` y `bakehead.py crates/sculta-anime/data/heads.bin`. Usan `S/grid0.txt` y `S/fit_chin.npy`, que `setup.sh` ya copia.
- Anatomía: `OBJ=1 CAST=bodies.txt S/tools/go.sh body 330 "woman man" body 0` y luego `python3 S/tools/anat.py S/body mhF woman mhM man`, con `makehumancommunity/mpfb2` clonado en `/home/user/makehumancommunity/mpfb2`.
- `S/tools/pruebas.sh` pasa las pruebas de personajes y resume lo que falla; `S/tools/editor_peinados.mjs` y `editor_medievales.mjs` tocan los peinados nuevos en el editor. `CAST=medio.txt` son los 20 medievales.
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

> Continúa el proyecto sculta-anime en la rama `claude/quirky-mccarthy-d877xv`. Lee entero `handoff/HANDOFF.md` y síguelo. La cabeza está aprobada. El cuerpo usa mallas profesionales CC0; falta que yo dé el visto bueno a los tipos de cuerpo y a los huesos del busto. Enséñame el cuerpo solo en malla. No toques todavía la ropa. No pases a otra parte hasta que yo apruebe la actual. Cuando llegues a 800k de contexto, para y crea un handoff nuevo para cambiar de chat.
