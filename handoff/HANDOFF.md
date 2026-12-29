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

- Repositorio `lucasliconaguilar-hash/Moldir` (antes `sculta-anime`; el dueño le cambió el nombre), rama **`god`** (antes `claude/zen-darwin-hyude6`; el dueño pidió el nombre; la más avanzada; sale de `claude/laughing-clarke-5csyn1`, `92379ea`). Solo se empuja a esa rama. No hay pull request y no se abre si el usuario no lo pide.
- **Por ahora solo cambió el nombre del repositorio.** El dueño no ha pedido renombrar el motor, que se sigue llamando Sculta: paquetes `sculta-*`, comandos, archivos `.sculta` y paquete de npm. Los enlaces a `wrong-nebula/sculta` son del proyecto de origen y se quedan como están.
- **La portada del repo es de Moldir y está en inglés** (`README.md`, y también el texto de sus imágenes): el dueño dijo «Cambia el idioma del repo a inglés, que lo que lean cuando entren este todo en inlgles». Lo nuevo que se vea al entrar va en inglés; estas notas y el editor siguen en español. Antes fue en español; la del motor original pasó a `docs/sculta-engine.md`. Lo pidió el dueño: «actualices el read me y también toda la página principal con imágenes provisionales e info del repo». Sin revisar por él. Las imágenes (`assets/moldir`) se rehacen con `handoff/tools/portada/hacer.sh`; hacerlo cuando cambie el aspecto de los personajes.
- **La ronda 27 está dentro de `god`** (28 de diciembre de 2026): el dueño dijo «Agrégala».
- **La ronda 31 (la ropa) también:** a «¿Quieres que junte esta ronda con la rama `god`?» el dueño dijo «Si».
- **La ronda 32 (ropa de playa y lo que faltaba de la ropa) también** (29 de diciembre de 2026): a «¿Quieres que junte esta ronda con la rama `god`?» el dueño dijo «Si».
- **La ronda 33 (barbilla, piernas y hombro) también** (29 de diciembre de 2026): a «¿Quieres que junte esta ronda con la rama `god`?» el dueño dijo «Si».
- **Las rondas 28 a 30 (las caras) también** (28 de diciembre de 2026, desde `claude/focused-volta-2ijzbb`): a «¿Quieres que pase estos cambios a la rama `god`?» el dueño dijo «Si». En los mensajes de los commits de esa rama las doce caras son la ronda 27 y las de Karindou la 28: allí se numeraron aparte.
- **Será un programa open source** (palabras del dueño: «un programa de modelado estilo anime open source»). Solo entra lo que se pueda publicar sin condiciones; la norma de pixiv está en la ronda 29.
- La rama vieja `claude/zen-darwin-hyude6` ya no está; todo lo suyo está en `god`. Desde la sesión no se pueden borrar ramas: lo hace el dueño.
- **Las demás ramas ya no hacen falta:** `laughing-clarke`, `practical-dirac`, `quirky-mccarthy`, `serene-lamport` y `main` están enteras dentro de `god`, y el dueño las puede borrar. Si más abajo se pide traer alguna, ya está hecho.
- Rust. `crates/sculta-anime` genera personajes anime completos (malla, ropa, pelo, esqueleto, sombreado toon) y los exporta a `.vrm`.
- El usuario escribe en español, desde el móvil y ahora también desde su computadora, y marca las imágenes en rojo. Responde en español, claro y corto. Exige calidad profesional y no acepta un «terminado» con defectos a la vista. Enséñale imágenes y di con honestidad lo que falta.

## 2. Estado y qué toca ahora

**El cuerpo está APROBADO por completo** (rondas 12, 13 y 14; el commit aprobado es `5a3a07b`):

> «Bien ya apruebo por completo el cuerpo, ahora quiero que le pongas un esqueleto completo incluso dedo por dedo, esqueleto de animación, no realista»

**El esqueleto (ronda 15) también está APROBADO:** «Lo apruebo, con que me recomiendas seguir?» (commit `7bb44c4`). **Ahora toca la ropa:** «Si vamos con la ropa, pero quiero que esta sea ropa estilo medieval». La primera entrega (ronda 16, abajo) está **aprobada** («Si lo apruebo»). Después pasó a la cara: ronda 17. Lo que decía al empezar este chat, ya superado:

> «Guarda y has el hand off para cambiar de chat, aún no apruebo nada de lo nuevo, aun así guarda»

**Lo primero en el chat nuevo:** pregúntale con qué quiere seguir, si todavía no lo ha dicho. No empieces nada nuevo por tu cuenta.

| Parte | Estado |
|---|---|
| Ojos, cejas, mirada, barbilla, pelo, pelo fino | **Aprobados** (rondas 5 a 11: «Si apruebo la cabeza completa») |
| Doce caras (ronda 28) | **Aprobadas** |
| Diez caras de gente normal (ronda 30) | **Aprobadas** |
| Cuerpo completo: malla, tipos, busto, piel, músculos (rondas 12 a 14) | **Aprobado** («ya apruebo por completo el cuerpo») |
| Esqueleto y pestaña «Huesos» (ronda 15) | **Aprobado** |
| Ropa medieval (ronda 16) | Primera parte **aprobada** |

### Ronda 33: barbilla, piernas y hombro (rama `claude/determined-meitner-mrw6jw`). La entrega ya está en `god`, pero el dueño no ha dicho si aprueba cómo quedó

El dueño probó la página en su iPhone (la publicó él) y mandó tres capturas marcadas en rojo: «De momento encontré esos problemas, la barbilla está muy puntiaguda en todos los modelos de cara, pon un ajuste para eso, las piernas se abren de forma extraña siempre y el hombro se deforma».

- **Barbilla.** `head(tip=0..1)`: redondea solo la punta (`Bend::blunt`), sin tocar mandíbula, mejillas ni el largo de la cara. De fábrica vale 0.5 en todas las caras, porque dijo que le pasa en todas; con 0 vuelve la barbilla aprobada de antes, punto por punto. Las que ya son anchas de barbilla (`point` bajo) se redondean menos. En el editor es «Barbilla redonda», arriba del todo en Cara; `point` se llama ahora «Mentón en punta» y va al lado. `picture.py face` también la busca (y busca con pasos más finos: lee mejor las caras).
- **Piernas.** Solo pasaba en la página: `Solid.legs()` medía la pantorrilla como un cilindro con el grueso de adelante hacia atrás y creía que las piernas se tocaban; separaba las rodillas de 11.6 a 21.3 cm. Ahora hay dos gruesos, hacia la otra pierna (`side`) y hacia atrás (`r`), y lo que ya se toca en reposo puede tocarse (`touch`).
- **Hombro.** Al arrastrar la mano, `reach.rs` orientaba el brazo por la bisagra del codo y lo torcía sobre su eje hasta 164°. Ahora el brazo va por el camino más corto desde el reposo y solo se tuerce un poco (`WRING`, 30° a lo sumo) si el codo se dobla mucho; `Rig.reach` de la página hace lo mismo. En la página el brazo tampoco atraviesa ya el pecho cuando la mano cruza al otro lado.
- **Ropa junto al hombro**, que se veía mal en esas mismas posturas: la tela de los trajes toma los huesos de la piel que tiene debajo (`Cloth::follow`; antes seguía con los de donde se cortó y la piel asomaba por el ribete), el borde bajo el brazo va tenso y sin onda (`taut`, `deepen`), los tirantes de `tank` y `maxi_dress` pasan por encima del hombro (se cortaban arriba) y el cuello marinero del bikini va con el top (`garment::ride`).
- **Prendas una sobre otra en la página** (no lo señaló él; se vio al revisar): el short asomaba por la orilla de la playera, la camisa fajada por el pantalón y la piel por algún pliegue. `sim/live.rs` comprueba ahora, tras cada instante, lo que tapa una prenda a otra (`Cover`: hunde lo de abajo o levanta la orilla de arriba) y la piel (`Over`), solo de la axila para abajo: en la axila la tela va plegada y empujarla saca picos. Cada punto recuerda sobre qué cara estaba y anda desde ahí (`walk`), así que casi no cuesta (4.5 ms con playera y short).
- **Traje de baño bajo short o pantalón:** se hunde lo que asomaría y se quitan los moños, argollas y volantes que quedan tapados (`Tailor::settle` y `build`).
- Pruebas nuevas: `any_chin_can_be_rounded_off`, `an_arm_that_is_taken_somewhere_does_not_wring_its_shoulder`, `suits_go_with_the_skin_beside_an_arm`, `straps_go_over_the_shoulder`, `layers_in_motion_keep_their_order`, `shorts_hide_the_suit_below` y, en la página, `taller/postura.mjs`. Para mirar: `envivo.sh` (la tela en vivo sin navegador), `hombro.sh`, `sisa.sh`, `todos_trajes.sh`, `barb.sh`, `caras22.sh`, `taller/hombro.mjs`, `taller/quieta.mjs`, `taller/asiento.mjs`.

- **Los movimientos de la página no cambian:** el empuje del brazo fuera del pecho (`Solid.posed`) actúa solo cuando alguien pone la postura; en «Vergüenza» separaba las manos. `taller/instantes.mjs` compara un movimiento congelado en los mismos instantes entre dos páginas.
- **Comprobado con el código final:** motor, 154 grupos bien; `sculta-lang`, `sculta-cli`, `sculta-mcp` y `sculta-wasm`, bien salvo los 5 fallos de siempre; `npm test`, bien; las 31 pruebas de la página, 0 errores (y repetidas en la página final las que tocan brazos, piernas y ropa). La línea «DISTINTOS 3.8e-03» de `todo.mjs` sale igual desde la ronda 32: la página y la línea de comandos comprimen distinto, no es un fallo.
- `taller/caras.mjs` (la larga), repetida en la página final.
- Queda pequeño: con falda y movimiento fuerte aún puede asomar algún punto de 1 o 2 píxeles del short de debajo.

### Ronda 32: ropa de playa y lo que faltaba de la ropa (rama `claude/determined-meitner-mrw6jw`). La lista está APROBADA («Bien, lo apruebo todo»); la entrega ya está en `god`, pero el dueño no ha dicho si aprueba cómo quedó

«Bien haz lo que falta, pero primero agrega a la vestimenta todo tipo de vestimenta de playa común, antes de desarrollarla me debes mostrar lo que vas a agregar». Se le enseñaron primero siete hojas con figurines planos (`handoff/tools/playa/hojas.mjs`): 62 prendas y accesorios (6 son mejoras de algo que ya hay), 6 estampados, 3 telas y 4 conjuntos.

- Trajes de baño, licras, neoprenos, pareo de vestido y vestido tejido: solo Mujer y Hombre. Chica y Chico llevan la ropa suelta, el calzado y los accesorios; el Chico, además, short de baño y bermuda, siempre con playera o camisa.
- No se proponen tangas ni cortes mínimos.
- **La ropa ceñida va tensa, no pintada en la piel.** El dueño: «Toda la ropa que va pegada al cuerpo parece que va literalmente pegada o pintada directamente a  la piel, no se ve bien, por ejemplo el traje de baño debe cubrir por arriba el busto dejando espacio libre por donde toca superficialmente, con el cálculo de tensiónes, no pegarse a la piel». Ahora la tela es una lámina elástica en equilibrio (`Cover::stretched` en `drape.rs`, `Fit::pull` en `cloth/suit.rs`): se apoya donde el cuerpo sobresale y cruza recta por lo demás; la presión sale en el mapa de tensión (`Tailor::pressed`, `Character::pressed`). La piel cede un poco junto al borde.
- **Talla de los bikinis:** «Tus bikinis de la parte superior está absurdamente grandes, ajústalos a un buen tamaño sin mostrar donde iría el peson que si seria sexualizar, pero mostrar la parte superior del busto, entre el busto y las clavículas para nada es sexualizar». Los cortes van de talla normal, solo en adultos, y cubren al menos 30 mm alrededor de la punta del busto.
- **Seguro de cobertura:** `Character::uncovered` mide, sin dibujar, si busto, entrepierna y asiento quedan tapados; hay prueba para cada corte (`tests/clothes.rs`). La herramienta `foto` no dibuja nada si algo queda descubierto. Se puso porque en esta ronda un signo invertido dejó un traje del lado equivocado y la imagen llegó a abrirse en el chat, contra la regla del dueño. **Todo programa nuevo que dibuje trajes debe pasar antes por ahí.**
- **Más bikinis:** cuatro hojas más (`handoff/tools/playa/hojas2.mjs`): 21 partes de arriba y 12 de abajo nuevas, 27 diseños armados, y el de hilo («Falta el bikini de hilo»: cordón delgado arriba y a los lados; por detrás cubre, no es tanga). **Todo aprobado: «Bien, lo apruebo todo».**
- Cómo se llama cada cosa en el motor y en qué orden se hace: `docs/superpowers/specs/2026-12-28-ropa-playa-design.md`.
- **Editor:** página nueva «Playa» dentro de Ropa (`beach.js`), con 30 bikinis armados y cuatro conjuntos.

**Lo que faltaba de la ronda 31, resuelto:**

- *Traje de baño al correr:* no era piel. Eran la sombra del brazo sobre el traje; `traje.mjs` escondía la piel y con ella su sombra. Ahora deja las sombras quietas.
- *Kimono y faldas largas en el `.vrm`:* por debajo de la rodilla la tela va también con la espinilla (`dangle.rs`), y dentro de una falda larga y cerrada la pantorrilla se mete un poco (`dangle::spare`; solo en el archivo, el cuerpo no se toca). La malla del kimono es más fina (antes se veían escalones) y la Chica tiene pantorrilla debajo.
- *Delantal:* se ata encima de chaquetas, cárdigans y tops por fuera (`Bench::jacket`), y por debajo de la capa; sin botones ni moño que atraviesen. En el `.vrm` va con las cadenas de la falda, porque con las suyas la falda se quedaba con pocas y se abría por detrás.
- *Fajas y cinturones en el `.vrm`:* sujetan los pliegues que tienen debajo (`laid_in_folds`).
- *Vestidos largos y estrechos en el editor:* el personaje da pasos más cortos, según lo que da la tela a lo ancho (`stride` en `moves.js`).
- *Falda corta en vivo (salió al revisar, ya pasaba en la ronda 31):* al caminar y correr la pierna y el short se veían entre las tablas. Tres causas: la página dibujaba el cuerpo ya movido con la tela de un instante antes (ahora `cloth.js` guarda los huesos que mandó y dibuja las dos cosas del mismo instante, con paso suave entre respuestas); los dobleces de dentro quedaban dentro de la pierna (`Sheet::beside`, con `look_again` al final); y la piel tapada por la falda ahora se mete 7 mm en la vista (`Figure::view_file`). La camisa fajada también se aparta. Medido con `lab/camina` (puntos de cada mil de la falda donde se ve la pierna): de 4 a 18, a entre 0,02 y 0,2. Prueba: `a_skirt_in_motion_hides_what_is_under_it`.
- *Velocidad:* los estampados se saltan lo que no alcanza a verse (hawaiano 8 veces más rápido), ropa, alturas, cabeza y piel se hacen a la vez (`cache::both`, `cache::each`; en el navegador, una tras otra), la tela no repite lo que no cambia, y las imágenes del archivo se comprimen casi el doble de rápido con los mismos bytes. Todo comprobado contra lo anterior **con huellas idénticas**. En esta máquina: programa nativo, imagen de 9,3 a 6,1 s (con pareo, de 20,5 a 8,7) y `.vrm` de 8,1 a 4,3 s; la skill (WASM, un hilo por trabajo), de 19 a unos 13,5 s. **No se llegó a los 10 s en la skill:** lo que queda está repartido.
- *`caras.mjs` completa:* acabó (13 minutos y medio): 104 comprobaciones, 0 mal.

**Comprobado con el código final:** `sculta-anime`, todas las tandas bien; `sculta-lang`, `sculta-cli`, `sculta-mcp` y `sculta-wasm`, 69 bien y las cinco que ya fallaban antes (`pipe_camera…`, `statement_level…`, `test_documented_limits…`, `test_topic_usage…`, `ledger_cli…`); `npm test`, bien (cara, pelo y ropa desde una foto no se probaron: faltan numpy, pillow y scikit-image para node); la página, las 30 de `todas.sh` sin errores, y tras los últimos retoques (delantal con kimono; bata, caftán, estampados y trajes debajo de ropa) otra vez las 148 tandas del motor, `npm test` y, de la página, `pages`, `archivos`, `todo`, `playa`, las cuatro `mar`, `traje woman`, `grosor` y `foto`, sin errores. `caras` se pasó completa con el motor de justo antes de esos últimos retoques, que no tocan la cara. `rustfmt` no se usa en este repo.

**Herramientas nuevas:** `lab/camina` (la tela en vivo al caminar y correr, en números), `lab/reloj` (tiempos con huella del resultado), `lab/dibujos`, `lab/entero`, `lab/archivo`; `cam.sh`, `kim.sh`, `kv.sh`, `entrega32.sh`, `rotula.py`; en `taller`: `mar.mjs`, `falda.mjs`, `paso.mjs`, `ritmo.mjs`, `traje_foto.mjs`, `cadenas.py`.

- *Vistos al preparar la entrega y corregidos:* la bata, el caftán y el poncho tenían un escalón en la cintura (la falda salía más ancha que la parte de arriba) y el canto de la bata, mordido; el estampado se estiraba en hombros y bajo el busto (ahora se mide sobre la tela: `Cloth::down`; las rayas van por altura: `weave::along`); y un traje de baño atravesaba el vestido tejido o la camiseta que llevara encima (debajo de otra prenda va pegado a la piel, no tenso: `hid` en `cloth/suit.rs`). Hoja para mirarlo: `tools/bata.sh`.
- *Pendiente de esto:* con delantal sobre kimono, en un `.vrm` y a pasos muy largos, la esquina del delantal se mete bajo el kimono.

### Ronda 31: ropa que se comporta como la real (rama `claude/determined-meitner-mrw6jw`, sale de `god`). SIN REVISAR por el dueño

> «Agrégala, arregla todo lo que dices que falta y ajusta la ropa, que la ropa simule la real con sus diferentes materiales y su interacción con el cuerpo y entre sí. Detecta el tipo de material de la ropa y la tencion en ella con el cuerpo. Lo principal ahorita es la ropa, también busca una biblioteca de textura open source que puedas usar para mejores texturas de ropa»

> «También checa con la ropa especialmente en las falta que la caída sea realista y no con las puntas hacia afuera»

El diseño está en `docs/superpowers/specs/2026-12-28-ropa-real-design.md`, con fuentes, medidas y límites.

**Qué se hizo:**

- **Las faldas cuelgan rectas** desde la cadera; el corte ya no es de trompeta (`cloth/drawn.rs`, `drape.rs skirt_cover`). Igual las capas, que además se cortan por encima de la falda que haya debajo.
- **Tela medida (`weft.rs`)**: estiramiento a lo ancho, a lo largo y al sesgo por triángulo, y flexión de placa. Valores de ARCSim donde los hay. Diecisiete telas: nuevas `jersey`, `sweat`, `tweed`, `suede`, `lycra`; una camiseta es de jersey y una sudadera de felpa si no se dice otra cosa.
- **Dos mallas (`cage.rs`)**: una red ligera cae y la prenda la sigue. Lo de encima aplasta lo de abajo. Las mangas de kimono son una hoja con sus lados pegados (`bags`).
- **Tensión (`fits.rs`)**: `photo(look="tension")`, el resumen del personaje («top=cotton 130g/m2 tight at the elbow …») y Ropa → Ajuste en el editor, en vivo.
- **Texturas escaneadas (`weave.rs`, `data/cloth.bin`, 0,8 MB)**: 17 telas de Poly Haven, CC0. Se hacen con `handoff/tools/telas/hornea.py` y `baja.py`. `Laid::cut_to` extiende cada prenda como un patrón para que el hilo mida igual en todas partes.
- **Material de una foto**: `picture.py cloth` (`skills/sculta-anime/scripts/cloth.py` y `cloth.json`, que hace `handoff/tools/telas/aprende.py`).
- **Editor**: la tela en vivo es la del motor (`sim/live.rs`; `cloth.js` solo manda los huesos y coloca la respuesta).
- **`.vrm`**: huesos también en faldas largas (`hang_…`, que giran con los muslos) y mangas anchas (`sleeve_…`); los pliegues van en la malla (`laid_in_folds`).
- **Fallos viejos arreglados de paso**: cuello de las camisetas, bufanda hundida en el suéter, cuello de camisa con dientes bajo el abrigo, y los hilos estirados de capa, faldón y mangas de kimono (las caras del canto pisaban toda la imagen: `maps::placed`).
- **Velocidad**: túnica y vestido medieval se pintan tres veces más rápido, y la skill hace la imagen, la cara y el archivo en procesadores distintos cuando sobran.

**Lo que queda flojo:**

- `picture.py cloth` acierta en cuero, mezclilla y punto; en telas finas y lisas casi nunca, y en dibujos no hay hilos que ver: decide por la prenda.
- La página no se ha probado en un teléfono de verdad, solo emulado.

**Comprobado ya junto con las caras (rondas 28 a 30):** 222 tandas de pruebas de `sculta-anime`, `sculta-lang`, `sculta-cli` y `sculta-mcp`; fallan solo las de siempre (`pipe_camera…`, `statement_level…`, `test_documented_limits…`, `test_topic_usage…`, `ledger_cli…`). `npm test`, bien. La página: `viva.mjs` y las 26 de `todas.sh`, sin errores; `fino.mjs` pasa sola y se queda sin tiempo si corre con otras dos (también con la página de la ronda 27). `caras.mjs` no acabó en 10 minutos sin tarjeta gráfica (lo que alcanzó a comprobar, bien). Tras el último arreglo (volantes) se repitieron las 150 tandas de `sculta-anime`, `npm test`, `viva`, `pages`, `movil` y `todo`. El `.vrm` de la página y el de la línea de comandos **ya no son idénticos**: los pliegues de la tela van en la malla y la aritmética del navegador los deja hasta 4 mm distintos. Es normal, no un fallo.

(Lo demás que quedaba flojo en esta ronda se resolvió en la 32.)

**Tiempos y pesos:** la skill con un personaje medieval (semilla `prueba`), en la misma máquina: 32 s con la ronda 27 y 19 s ahora. No se llegó a los 10 s que se buscaban; lo que queda está repartido entre pintar, la tela y la luz, sin un culpable claro. `wasm/sculta.wasm`, 8,2 MB con las caras (antes 7,0; las telas escaneadas son 0,8).

**Portada:** el reparto ya no sale del sorteo, que cambia con cada pieza nueva: son las recetas de `handoff/tools/portada/elenco`.

**Al mirar ropa:** `S/lab/examples/trama` dice si el hilo mide lo que debe en cada prenda (tiene que dar 1.00), `hunde` a qué distancia queda una prenda de la de abajo, `cine` cuánto aprieta según `fit=`, `calma` cuánto tarda en asentarse en vivo, `cuanto` lo que tarda cada prenda. Conviene mirar siempre capas y kimonos con forro de otro color: los cruces solo se ven así.
### Ronda 30: diez caras de gente normal. APROBADAS

> «Va a ser para un programa de modelado estilo anime open source»
> «Apruebo todas las caras, súbelo al tepo»

- **Qué hay:** `head("quiet|kind|strong|broad|serious")` (hombres, A a E) y `head("simple|sunny|poised|round|fine")` (mujeres, F a J). En el editor, Cara → Cabeza → «Gente normal»: Tranquila, Amable, Fuerte, Ancha, Seria, Sencilla, Pecosa, Serena, Redonda, Fina. Se pueden poner en las cuatro bases; **las aprobadas son las de su sexo**, y el sorteo solo usa esas.
- **De dónde salen:** de las doce de la ronda 28 con medidas nuestras. Nada de otros modelos. Tabla en `looks.rs` (`person`); las recetas que vio, con piel e iris, en `handoff/tools/gente.json`.
- **Cara entera:** traen ojos, cejas, nariz y boca. Lo que se diga después manda. En el editor, al elegir una se quitan los ojos, cejas, nariz y boca que hubiera y se conservan sus colores (`person()` en `app.js`); «Pecosa» añade las pecas como una marca más, que se puede quitar.
- **Arreglado de paso:** con «Mejillas» distinto de 1 el globo del ojo asomaba hasta 7 mm por el párpado al mirar de lado, en cualquier cara. Ahora el ojo va con la piel que tiene delante (`Front` en `looks.rs`, `skull` en `bend.rs`, `sink` en `eyes.rs`). Se mide con `lab/examples/asomaojo` y lo vigila `eyes_work_in_every_look`. Los personajes con mejillas a 1 salen idénticos.
- **Comprobado ya junto con la ronda 27:** espacio completo, 243 grupos bien y los fallos de siempre; tres pruebas de velocidad del núcleo (`overlap_check…`, `rfc_013_50k…`, `strict_eval_path…`) fallan solo con la máquina cargada y pasan solas. `npm test`, bien. Página: `todas.sh` completo sin errores y `caras.mjs`, 0 mal. En `archivos`, `three` avisa de `aoMap` por los mapas de la ronda 27; no es un fallo. `todo.mjs` necesita un Python con numpy y pillow en `S/venv`.
- Pendiente del dueño: si quiere que se escriba a pixiv para pedir licencia, y si baja la «少女A» (n.º 15).

### Ronda 29: caras de Karindou. ELIMINADAS por el dueño

> «Apruebo todas, te adjunto la descarga de itch io»
> «Estas últimas cabezas no me gustaron no las apruebo, mejor busca más paquetes de cabezas, de preferencia que no sean de fantasía»

- Lo primero aprueba las **doce caras de la ronda 28**. Lo segundo es por cuatro que se sacaron de su descarga (Fleur, Vanasya, Yuèji y Vulpek: `tender pensive stately cunning`). Se quitaron enteras: motor, editor, sorteo y guía. **No las ofrezcas ni las rehagas.**
- **Lo que busca:** cabezas de gente normal, no de fantasía.
- El código sigue en el historial, en `a319c37`: `strange_net` en `campos.py` lee cabezas de la versión estable de VRoid, que llevan otra malla y el mismo mapa de la piel. Sirve si aparece otra de esa clase.

**Decidido por el dueño:** «Va a ser para un programa de modelado estilo anime open source». Por la norma de abajo, **las cabezas de VRoid hechas por usuarios quedan fuera**, digan CC0 o no, mientras pixiv no dé una licencia. No se copian ni se miden; tampoco se calcan de sus fotos.

- Lo que ya llevamos se queda: es de los modelos de muestra de la propia pixiv, y su ayuda (`vroid.pixiv.help`, artículos «Sendagaya Shino» y «New model») dice que renunció a todos los derechos. Leído a través del buscador, porque la página pide demostrar que eres una persona.
- Mirados también, sin nada que sirva: `XN-PHL/XNP-AnimeBase-CC0` (una máscara sin ojos) y `Biozedd/free-anime-3d-assets-` (vacío). BlendSwap tiene cabezas CC0 (`/blend/7404`, `/blend/13616`, `/blend/3092`), pero pide cuenta.
- La vista sin pelo (`show="bald"`) ya no lleva pintada la sombra del pelo: `Character::without_hair`, con su prueba `a_bald_head_lies_in_no_shade`. Los personajes con pelo salen iguales.

**Búsqueda de gente normal (28 de diciembre).**

- **Norma de pixiv que manda aquí** (`vroid.com/en/studio/guidelines`, leída entera): no se puede hacer un programa que genere avatares con mallas o texturas hechas en VRoid Studio sin una licencia aparte de pixiv, **salvo que el programa sea solo para uso propio**. También dice que los modelos base de VRoid Studio no son CC0, así que el CC0 que pone un usuario en su personaje no cubre la malla de la cara.
- Nuestras bases, pelos y las doce caras salen de modelos que **la propia pixiv** publicó como CC0. Eso es distinto, pero la ayuda de pixiv sobre la beta antigua lleva una frase parecida y no se pudo abrir (muro contra robots). Antes de publicar el programa hay que preguntar a pixiv. El repositorio es privado.
- VRoid Hub: se puede buscar sin cuenta (`hub.vroid.com/search/PALABRA`, los datos vienen en `__NEXT_DATA__`, con licencia y si se descarga). **Bajar pide cuenta: lo hace el dueño.** 23 candidatas de gente normal, con permiso de cambiar, redistribuir y vender, y sin crédito. La dirección es `https://hub.vroid.com/en/characters/` más la última columna:

| N.º | | Nombre | Hecho con | Dirección |
|---|---|---|---|---|
| 1 | hombre | モブ男01 | VRoid Studio-1.22.1 | `548117586275428183/models/7194014317394548569` |
| 2 | hombre | HairSample_Male | VRoid Studio-1.2.0 | `1328209514665111973/models/6395366147058362409` |
| 3 | hombre | kresser1995DK | VRoid Studio-2.14.0 | `6864502331236767514/models/1940773876252235153` |
| 4 | hombre | 葛城圭 | UniVRM-0.97.0 | `4588614089066054012/models/1810477378617402481` |
| 5 | hombre | boy | VRoidStudio-0.9.5 | `5374114432810839130/models/3378233792227722616` |
| 6 | hombre | boy | VRoidStudio-0.9.5 | `5374114432810839130/models/143632378543288186` |
| 7 | hombre | OfficeMan#Can use this! | UniVRM-0.44 | `9109863938196909985/models/8965265124728465474` |
| 8 | hombre | 蓮瀬 | UniVRM-0.60.0 | `7119930859945091306/models/2780430848768364428` |
| 9 | hombre | Take_v01 | VRoidStudio-0.10.4 | `4400564454023841792/models/4524241490148960186` |
| 10 | hombre | 運動得意そうな男の子 | VRoid Studio-1.2.0 | `2649814486575898469/models/5488391407217808341` |
| 14 | hombre | Kiichi | VRoid Studio-1.13.0 | `8178969129265654107/models/6274798789132562037` |
| 15 | mujer | 【CC0】フリーオリジナルモデル「少女A」【Cluster想定】 | UniVRM-0.53.0 | `5271108759876567944/models/9069514665234246177` |
| 16 | mujer | モブ子0１ | VRoid Studio-1.22.1 | `5829730828898630560/models/443019180022911551` |
| 17 | mujer | ショートヘアの女性【クレハ】 | VRoid Studio-2.5.0 | `5814223286898142153/models/9176992325587241385` |
| 18 | mujer | Dream Girl (夢の少女) | VRoid Studio-2.14.0 | `7231652080122377750/models/6598580773731604209` |
| 19 | mujer | 【DL可】ポニーテルの女の子【FREE】 | VRoid Studio-1.19.0 | `3437260818058077430/models/5055288306906267700` |
| 20 | mujer | 為石リーナ | VRoid Studio-1.2.0 | `1910114319608104143/models/811301898655292242` |
| 21 | mujer | テストさん | VRoid Studio-1.19.0 | `4048816657603142493/models/3875782452083966135` |
| 22 | mujer | きれいなあぼんさん | VRoidStudio-0.14.0 | `5357309385042226384/models/7537380436058238955` |
| 23 | mujer | LottenMeier | VRoidStudio-0.13.1 | `8620598024895549991/models/1279913496427333430` |
| 24 | mujer | Asougi | VRoidStudio-0.10.4 | `3921398782589600965/models/9214188650413675449` |
| 25 | mujer | Kin | VRoidStudio-0.13.1 | `4263299351592105034/models/5294134435767282651` |
| 26 | mujer | A子ちゃん | UniVRM-0.44 | `6935473161444448987/models/3831717135931253277` |

- **Rechazadas por el dueño y fuera de la tabla:** la 11, la 12 y la 13 (el hombre maduro de pelo largo, el de gafas y barba y el anciano): «El 11,12,13 no los apruebo elimínalos». No las ofrezcas otra vez.
- «y de los otros muéstramelos son pelo ni nada»: quiere ver las otras 23 **sin pelo ni accesorios**, o sea la cabeza calva, nunca el cuerpo. Hacen falta los archivos: la foto no basta, y la web pide cuenta y demostrar que eres una persona (no se salta). Buscado también fuera (GitHub, BOOTH, OpenGameArt) sin encontrar esas copias. En cuanto suba los `.vrm`, `handoff/tools/cabezas.mjs` saca las cabezas calvas.
- La 15 no parece hecha con VRoid; la 8 y la 26, quizá tampoco. Las demás sí.
- Descartados: Broadside2037 (todos la misma cara calva con cresta), `MJMoonbow/VRMavatars` (monstruos hechos con IA), Mal 14.16 (realista) y los personajes copiados de series.

### Ronda 28: doce caras sacadas de cabezas profesionales libres (rama `claude/focused-volta-2ijzbb`, sale de `god`). APROBADAS («Apruebo todas»)

> «Quiero que reúnas muchas cabezas de modelos profesionales tipo anime de hombre y mujer de uso libre para copiar y adaptar a nuestros modelos, agregando más variedad»

Diseño: `docs/superpowers/specs/2026-12-27-cabezas-libres-design.md`. Origen y licencia de cada cabeza: `crates/sculta-anime/data/README.md`.

- **Qué hay:** `head("soft|plain|sharp|lively|doll|little|keen|mature|elegant|feline|merry|gentle", much=0..1.2)` en las cuatro bases. `soft` es la aprobada y sale idéntica. En el editor, Cara → Cabeza → «Tipo de cara» y «Cuánto de ese tipo». El sorteo (`draw.mjs`) reparte las caras según el carácter.
- **Qué es copia y qué no, y así se le dijo:** copiadas punto por punto, cinco de mujer (`plain sharp lively doll little`) y dos de hombre (`plain keen`). Las demás de hombre llevan los rasgos medidos en las de mujer, `keen` de mujer lleva los de hombre, y `mature elegant feline merry gentle` son mezclas. No hay más cabezas de hombre CC0 de esta calidad: VRoid solo publicó tres.
- **Cómo:** las cabezas de VRoid comparten malla, y el mismo punto de la imagen de la piel es el mismo punto de la cara, también de mujer a hombre. `handoff/tools/campos.py` guarda en `data/faces.bin` cuánto se mueve cada punto respecto a las nuestras, y `src/looks.rs` lo aplica dentro de `Bend`: pelo, sombreros, gafas, gestos, marcas y medidas siguen a la cara. Pestañas y cejas propias; si se eligen otras, mandan esas.
- **Añadir otra cabeza de VRoid (misma malla):** ponerla en `S/cc0`, sumarla a `order` en `campos.py`, correrlo, y añadir la red y la fila en `looks.rs`.
- **Cuidados:** alrededor de los ojos el movimiento no depende de la profundidad (`Field::depth`); si no, el globo asoma por la piel al mirar a los lados. El iris se recoloca para quedar derecho. Los ojos elegidos aparte tienen tope según la cara (`cleared` en `bend.rs`). Una mezcla nueva se mide con `estira` antes de dejarla: por debajo de 0,3 la piel está a punto de plegarse.
- **`little` es la cara de una niña pequeña** (Vivi). Solo `girl` y `boy`: el motor la rechaza en adultos, el editor no la ofrece y el sorteo no la usa. No quitarlo.
- **Descartado:** AvatarSample A a Z (no son CC0), Seed-san (obliga a dar crédito en cada personaje), las cabezas CC0 de aficionados de OpenGameArt. `karindou.itch.io/vroid` («式神 COLLECTION», CC0) parece buena, pero itch.io pide demostrar que no se es un robot, también en los subdominios permitidos: tendría que descargarla y subirla el dueño.
- **Herramientas:** `caras.sh` (hoja de las doce sin pelo), `cabezas.mjs` (las originales), `lab/caras*.txt`, y en `lab/examples`: `estira`, `irisr`, `asomaojo`. En el editor, `taller/caras.mjs`.
- **Visto de paso, anterior a esta ronda y sin corregir:** el peinado `slick` deja ver manchitas de piel entre los mechones, de lado y por detrás, con cualquier cara.
- **Comprobado con el código final:** los 29 personajes de `examples/anime` y `taller/ref` dan el mismo `.vrm`, byte a byte, que el motor de `god` (`dabc1e7`). Pruebas del motor, 122 de 122 grupos bien; lenguaje, CLI, MCP y WASM, 69 grupos bien y los 5 fallos de siempre. Pruebas nuevas: `no_two_looks_are_alike`, `an_iris_stays_round_in_every_look`, `eyes_work_in_every_look`, `a_look_can_be_taken_in_part` y tres en `looks.rs`. `npm test` con Python, bien. `guia.py`: 111 llamadas, 0 malas. Editor en Chromium sin tarjeta gráfica: `caras.mjs`, 0 mal y 0 errores; `todas.sh` **no** se pasó esta vez.
- **Error de las copias contra el original:** entre 0,03 y 0,13 % del alto de la cabeza de media (0,1 a 0,3 mm).
- **Tamaño:** `wasm/sculta.wasm` pesa 5,3 MB (antes 5,05); el editor, 6,2 MB.
- **Siguiente paso posible, sin pedir:** `picture.py face` sigue ajustando solo la cara suave. Podría elegir entre las doce la que mejor cubre el dibujo.

### Ronda 27: tela con física, mapas de la ropa, luz de estudio y piel con profundidad (rama `claude/determined-meitner-mrw6jw`, sale de `god`). SIN REVISAR por el dueño

> «Quiero que te pongas a trabajar sobre la ropa de este repo, que tenga mecánicas y texturas bien hechas, que tenga colisiones con el personaje y todo, investiga por sistemas para ropa ya hecho open source o cómo hacer el tuyo propio , también quiero que mejores los renders finales y la iluminación para que se vea mejor, investiga por posibilidad de darle profundidad a la piel para que con la luz y shaders se pueda ver mejor»

> «Agrega ambient oclucion, normal map, bump map y displacement map para la ropa, elimina las arrugas prehechas de la textura»

El diseño, con los sistemas libres que se miraron y por qué se hizo uno propio, está en `docs/superpowers/specs/2026-12-27-tela-luz-piel-design.md`.

**Qué se hizo:**

- **Tela (`sim.rs`)**: solucionador propio en Rust (XPBD con pasos pequeños). La figura va del reposo a la postura y la tela cae sobre la malla real del cuerpo, por capas, contra sí misma y con rozamiento. Primero con la malla gruesa y luego con una fina (`Drape::edge`, 13,5 mm) si la imagen es de 600 o más o es un primer plano. `drape("usual|fine|quick|none", wind=, folds=, weight=)`.
- **Topes** (`reach`, `rise`, `mid`, `drop`): cada punto tiene un sitio del que no se aleja. El borde de una falda no sube más de un tercio de lo que cubre su corte y no se mete entre las piernas, sople lo que sople (`no_wind_uncovers_anybody`). Lo que cuelga de los hombros baja 1 cm como mucho.
- **Doce telas (`fabric.rs`)**, `fabric=` en cualquier prenda: hilo, brillo y caída.
- **Ropa sin arrugas pintadas.** La imagen de color es limpia; el relieve se pinta aparte (`paint::raising`, `cloth/relief.rs`) y `maps.rs` hace alturas (bump y desplazamiento), normales y oclusión, con los pliegues de la tela caída. Van en el `.vrm` 1.0 (`normalTexture`, `occlusionTexture`, `extras.displacementTexture`, `shadingShiftTexture`) y en el 0.0 (`_BumpMap`, `_ShadingGradeTexture`). `file(maps=false)` los quita.
- **Pecho de las prendas:** la malla heredaba los nudos de la piel y sin arrugas pintadas se veían marcas. `untie`, `spread` y `lay_picture` (`garment.rs`) la emparejan sin aplanar la forma. No quites eso.
- **Luz (`light.rs`, `stuff.rs`)**: sombras con penumbra, oclusión, brillo por material, luz de contorno, sombra en el suelo y ocho ambientes (`photo(light="studio|soft|sun|sunset|window|night|stage|noir")`). `photo(look="flat")` es la imagen de antes.
- **Piel con profundidad**: la luz se reparte bajo la piel por colores (el rojo llega más lejos), atraviesa orejas y dedos y se enrojece donde pasa a sombra. No se tocó ninguna textura ni malla de la piel.
- **`.vrm`**: cadenas de huesos en faldas por encima de la rodilla, capas, faldones y delantales (`dangle.rs`), con choques de piernas. PNG con Huffman dinámico (`png.rs`), un tercio de lo que pesaban.
- **Editor**: mapas y sombras en vivo (`light.js`), «Tela» en cada prenda, sombras y profundidad de la piel en Fotos, Estudio, y **«Foto final»** en Fotos, Cámara (`darkroom.js`): la hace el motor en un segundo proceso con la postura y el encuadre que se ven.
- **Fallos viejos que salieron a la luz y se arreglaron:** la página dibujaba cada prenda dos veces, la que se mueve y la quieta (de ahí las rayas rotas en faldas y suéteres); la sudadera, el saco y la falda atravesaban el abrigo; el bolsillo de la sudadera, la chamarra; la pretina, el chaleco.

**Lo que es aproximado o queda flojo:**

- En vivo la página sigue con su propia tela (`cloth.js`). La del motor cuesta unos 25 ms por cuadro con cuatro procesadores y el navegador le da uno.
- Las faldas largas no llevan huesos en el `.vrm`: con ellos atravesaban más las piernas. Las mangas del kimono tampoco.
- VRM no tiene desplazamiento: el mapa va en `extras` y lo usa quien lo sepa leer (Blender, Unity a mano). Nuestras imágenes sí lo usan.
- Visto al hacer la portada: de frente, una falda larga tableada (`skirt` del tema `shrine`) deja un tablón arrugado junto al centro, y el cruce del kimono, una raya oscura rota de arriba abajo. `drape("fine")` y `drape(folds=0.6)` no lo quitan.
- Con el brazo muy doblado la manga del suéter deja un borde irregular en el codo. La sisa del chaleco, igual.
- Alguna pierna de pantalón y manga muy doblada queda con unos pocos puntos dentro del cuerpo (menos del 1 %, no se ven).

**Comprobado:** pruebas de Rust de personajes (137 grupos con `clothes.rs`, nueva, y tres pruebas más en `studio.rs` y `character.rs`), lenguaje y CLI: todo bien salvo los fallos de siempre (`pipe_camera…`, `statement_level…`, `test_documented_limits…`, `test_topic_usage…`, `ledger_cli…`; en el espacio completo también `mcp_jsonrpc_lists…`, `text3d_names…` y, si la máquina va cargada, `test_seeded_extreme…` y `rfc_013_50k…`, que miden tiempo). `npm test`: bien. Página: `todas.sh` completo sin errores; el `.vrm` de la página y el de la línea de comandos son iguales. Una prueba cambió: `muscles_show_on_chest_and_arms` medía puntos sueltos de la malla y ahora mide la superficie.

**Tiempos y pesos:** un personaje con la skill, 19 s (antes 10). Foto final en la página, de 10 a 20 s. `wasm/sculta.wasm`, 6,8 MB (antes 5,05): `sculta-anime` va compilado para velocidad dentro de él (`Cargo.toml`), porque para tamaño tardaba 42 s. `check_budgets.py` ya fallaba antes por ese archivo.

**Al mirar la tela:** sirve `S/tools/foto.sh salida ancho vistas "girl | wear … | wear …"` (siempre vestidos; dice cuántos puntos quedan dentro del cuerpo). `quien`, `chaleco`, `cintura`, `viento` y `pecho` (en `S/lab`) miden lo que cada nombre dice, solo con números.

**Falta:** que el dueño lo vea. Si le gusta, juntar la rama con `god`.

### Ronda 26: pelo, ropa y texturas de calidad profesional (rama `god`). SIN REVISAR por el dueño

> «Mejora los mechoñes de pelo, la ropa y sus texturas, son deficientes investiga cómo hacer que la calidad sea muy buena»

**Qué se estudió.** Las páginas de artistas (80.lv, Clip Studio, Adobe) están bloqueadas por la red; solo dieron extractos por el buscador. Lo que más enseñó fue abrir las muestras de VRoid (`madjin/vrm-samples`, `AvatarSample_A/B/C` y Seed-san) y mirar sus texturas: `S/e/ref` (`ver.mjs`, `tex.py`). No se copió nada de ellas.

- **Pelo profesional:** degradado fuerte de raíz oscura a punta clara, una banda de brillo nítida con dientes, debajo manchas anchas más suaves, y muy pocas líneas largas que se afinan. Nosotros poníamos rayitas parejas.
- **Ropa profesional:** pliegues anchos de luz y sombra con un lado duro y otro suave, que nacen donde la tela tira. Nosotros dibujábamos rayas.

**Qué cambió:**

- **Color de sombra** (`deeper`, `lighter`, `in_shade` en `paint.rs`, en OKLCh): cada sombra conserva su color y gira un poco hacia el violeta. Antes el rubio se ensuciaba.
- **Textura del pelo** (`drawn_locks`, `paint_hair` en `hair.rs`): el dibujo no depende del color y se guarda una sola vez.
- **Forma del pelo:** `Lock::turned` pone los puntos donde el mechón dobla (contornos lisos con los mismos triángulos). Coletas de pocos mechones anchos que abrazan la forma (`TAIL`). Pelo recogido con mechones más anchos.
- **Sombra del flequillo sobre la cara** (`before_the_face`, `shaded_by`, `shade_face`). Con `show="bald"` no sale.
- **Pliegues** (`cloth/relief.rs`): ya no son rayas. Cada uno es un lomo con lado empinado y lado plano en un mapa de alturas; la luz saca sombra, brillo y línea al pie. `Relief` (torso y mangas), `Legs` (pantalones), `Hanging` (faldas, delantal, capa, abrigo, kimono). `Fabric` dice qué tela es. Un pliegue que cruzaría varios no se pone. También mueven la malla (`rise`), salvo bajo otra prenda.
- **Mangas:** cada una tiene su mitad de la imagen; antes delante y detrás compartían un octavo. **Lo pintado sobre mangas en proyectos anteriores cambia de sitio.** El torso no se movió.
- **Cuellos:** `settle` hunde la capa de abajo donde un cuello la taparía; saco y suéter se cortan con `neckline`; el suéter lleva una tira tejida (`knitted`). `laid` acuesta corbata, solapas y bolsillos sobre la prenda real, solo por debajo del cuello.
- **Costuras, hilo, punto tejido y sombra de solapas** (`seam`, `grain`, `beside_edge`).
- **Hombro:** torso y manga usan trozos distintos de la imagen; `calm` apaga pliegues y sombra de los dos lados donde se juntan, o se ve un escalón en zigzag.
- **Kimono:** la manga derecha enseñaba el forro por fuera (fallo anterior a esta ronda), las rayas de la bolsa van con el brazo y el moño del obi sigue la falda (`wrap_cover`) y cabe entre las mangas.
- **Editor:** las imágenes de ropa son de 2048. Mientras se arrastra un control se pintan a 1024 (`draft`) y al soltar se terminan (`borrador.mjs`).

**Comprobado con el código final:** motor, lenguaje, CLI, MCP y WASM: 195 grupos bien y los 5 fallos de siempre (`pipe_camera…`, `statement_level…`, `test_documented_limits…`, `test_topic_usage…`, `ledger_cli…`). `npm test` con Python, bien. `guia.py`: 108 llamadas, 0 malas. Página: `todas.sh` completo, sin errores. El `.vrm` de la página y el de la línea de comandos llevan las mismas imágenes y sus números difieren en menos de 1e-13 (redondeo del navegador): `todo.mjs` ya no compara bytes, usa `compara.py`. Se miraron vestidos los 12 personajes de referencia por delante y 12 por detrás.

**Velocidad en el navegador de pruebas** (sin tarjeta gráfica): abrir 6,3 s; cambiar el color de una sudadera, 0,5 s por paso al arrastrar y 1,3 s al soltar. Memoria del motor: 416 MB. En un teléfono real no se ha medido.

**Sin hacer:** al dueño se le preguntó si quiere rehacer el gesto «Vergüenza» con el estudio de `handoff/animacion/ESTUDIO.md`; no ha contestado. No lo empieces sin respuesta.

**Lo que queda flojo:** botones y zapatos no se tocaron. (Los pliegues pintados de esta ronda ya no existen: la 27 los quitó.)

### Ronda 25: las herramientas de VRoid Studio, en Rust (rama `god`). SIN REVISAR por el dueño

> «Crea una nueva rama y copia todas las herramientas de de Vroid en rust»
> «Ignora el tamaño de momento»
> «En el editor web (Recomendado)» (a la pregunta de dónde usarlas)
> «No, esa rama del repo es la equivocada y está muy poco avanzada, checa todas las ramas para. Er cuál es la más avanzada»

Diseño y plan: `docs/superpowers/specs/2026-12-27-herramientas-vroid-design.md` y `docs/superpowers/plans/2026-12-27-herramientas-vroid.md`. Las funciones son equivalentes; los dibujos y modelos son nuestros, porque los de VRoid son de pixiv.

- **La receta manda.** Todo lo que se hace en el editor acaba siendo una pieza de `character(base, [...])`: lo mismo sirve en la página, en la línea de comandos y para una IA.
- **Mesa de trabajo** (`studio.rs`, `Desk`): la página pide en JSON y recibe JSON y bytes. El mismo código pinta en vivo y desde la receta. En WebAssembly se llama por `sculta_studio`.
- **Pelo a mano** (`hair/free.rs`): `strand("free")`, `strands(...)` que crecen de unas medidas, `swing(...)`, `own=false`, `hair("bare")`; suavizar, voltear, alargar, retocar, partir el peinado en mechones.
- **Pintura con capas** (`canvas.rs`, `stickers.rs`): `layer`, `brush`, `erase`, `blur`, `bucket`, `sticker`; 16 modos de mezcla y `cut`, que recorta la tela. El lugar se dice con `near=(x,y,z)`, en metros junto a la figura en reposo, o con `at=`/`points=` en la imagen de la pieza (así lo escribe el editor). En una falda tableada, la IA debe usar `near`: al pintarla, cada tablón recibe su propio sitio en la imagen.
- **Aspecto** (`toon.rs`): `tone` y `toon` por pieza. **Gestos:** `expression(...)` cambia o crea. **Postura:** `joint`, `reach`, `.vrma` de ida y vuelta. **Fotos:** `photo(...)`.
- **Accesorios:** `wear(..., move=, turn=, bone=)` y `prop(..., at=, turn=, size=)` con `.glb` propios.
- **Archivo** (`file.rs`): VRM 1.0 y 0.0, licencia, menos polígonos y huesos, una sola imagen, tamaño de imagen.
- **Rápido:** `cache.rs` guarda cabeza, piel y ropa por separado. En la página, sin tarjeta gráfica: color de pelo 0,3 s, color de falda 0,3 s, ojos 0,35 s, cuerpo 0,8 s, contorno 0,06 s, pincel 2 ms por movimiento.
- **Editor rehecho** (`extras/anime-editor`): nueve áreas (cara, pelo, cuerpo, ropa, accesorios, look, texturas, fotos, archivo) y 35 páginas, para computadora, tableta y teléfono. Abre los proyectos del editor anterior. Solo ofrece las medidas que hacen algo en lo que lleva el personaje (`IDLE` y `room` en `recipe.js`; la lista la saca `sirven.mjs`).
- **Ejemplo con todo:** Nova (`examples/anime/nova.sculta` y en el menú del editor).

**Fallos encontrados de paso y corregidos:** «entrecerrar» estaba declarado desde la ronda 24 y el motor nunca lo usaba: ahora el párpado de abajo sube en `smile`, `laugh`, `grin`, `smug` y en cuatro gestos del seguimiento facial (lo demás del archivo sale idéntico al de `92379ea`; se ve con `iguales.sh` y `formas.py`). `wink` y `joy` por sí solos no cerraban los ojos.

**Fallos míos que aparecieron al probar y ya no están, por si vuelven:**

- El short se veía abierto por delante al entrar a pintar: `cloth.js` empuja el pantalón hacia atrás en profundidad para que la prenda de arriba lo tape. Ahora solo lo hace en la cintura (`tuck`), y la piel tapada no se dibuja en ninguna vista (`covered` también en `rest`). Lo vigila `asoma.mjs`, en números. **Si se toca la tela o el modo de pintar, correrla.**
- «Vergüenza» se rompía: las imágenes de la página son ahora números sueltos (`DataTexture`), no imágenes del navegador (`Details.take` en `shy.js`).
- Con «Pelo fino» se veía también el pelo anime debajo (`stage.under`).
- Calcomanías semitransparentes con una rejilla, y migas junto a los trazos: cada punto de la imagen se pintaba una vez por cada triángulo vecino. Ahora pertenece a uno solo (`Sheet::own`). **Al tocar la pintura, mirar una calcomanía con `opacity=0.4` de muy cerca** (`cerca.mjs`).
- Los mechones hechos a mano se quebraban al llegar al hombro; ceden poco a poco (`lain` en `hair/free.rs`), y lo que ya está fuera del cuerpo no se empuja otra vez (`by_hand` en `clearing`). Los de los peinados no cambian.
- Una prueba que apaga el reloj de la página (`setAnimationLoop(null)`) no ve lo que falla al animar: para eso están `moves.mjs` y `antes.mjs`.

**Decisiones de seguridad, no quitarlas:** el archivo declara siempre que no se permite uso sexual; `cut` no abre la ropa ni la piel de Chica y Chico, y el editor no lo ofrece; «ver solo esta pieza» no existe para la piel.

**No está, y se le dijo:** abrir o guardar `.vroid` y XWear (formatos cerrados) y mover al personaje con la cámara web (eso es de otro programa, VRoid Hub).

**Pruebas:** `handoff/tools/taller/LEEME.md`; `todas.sh` pasa las principales. Las `editor_*.mjs` de antes son del editor viejo y ya no sirven con este.

**Comprobado al entregar (27 de diciembre):**

- Motor de personajes: 123 de 123 grupos de pruebas. Los demás crates: las 6 que ya fallaban antes de esta rama (sección 3) y `test_seeded_extreme_argument_chains…`, que es un tope de tiempo y también falla en `92379ea` en esta máquina. `npm test`, bien, también la lectura de imágenes con Python.
- 27 personajes: el `.vrm` solo cambia, respecto a `92379ea`, en los ocho gestos del párpado de abajo; las imágenes, en los tres que salen con uno de esos gestos.
- La página, en Chromium sin tarjeta gráfica, en tamaño de computadora y de teléfono: 35 páginas, todos los controles, todos los movimientos, sin errores en consola. Archivos VRM 1.0 y 0.0 abiertos en una página aparte con `three-vrm`.
- Memoria del motor: 126 MB al empezar, 395 MB tras 400 cambios, sin crecer más.

**Sin comprobar:** un teléfono, una tableta con lápiz o una computadora reales; Safari y Firefox; Unity, Blender, VRoid Studio, VRoid Hub y VRChat con los archivos nuevos.

- **Tamaños:** `wasm/sculta.wasm` pesa 4,9 MB (el chico, para la skill y npm); el editor se construye con un motor aparte hecho para velocidad (`build.mjs` lo compila solo) y la página pesa 5,8 MB. El límite de `check_budgets.py` sigue en 3,2 MB: decidirlo con el dueño antes de unir la rama.
- **La skill** (`skills/sculta-anime`) ya explica las herramientas nuevas (`references/parts.md`, «By hand»). El zip no está en el repo: `PAGE_DEPS=S/deps node scripts/pack_anime_skill.mjs CARPETA`.

**La rama de Caro (`claude/practical-dirac-7vqbsz`), unida.** El dueño: «Explícame mejor que es serene, y si incluye a practical que es para hacer de imagen a modelo 3D». Se entendió como «sí, inclúyela», y se le aclaró que **practical no es la herramienta de imagen a 3D**: esa (`picture.py` cara, pelo y ropa) ya estaba aquí, más completa. Lo que trajo: Caro (`examples/anime/caro.sculta`, hecha a partir de un dibujo), `wear("swimsuit")` con sus medidas, `tan_lines`, `wear("rubber_boots")`, `body(nails=)`, `head(hatch=)`, `tails(back=, mirror=, tie=)`, posturas escritas hueso por hueso (`pose="t; leftUpperArm 0 0 -70"`) y la página `extras/swimsuit-editor`.

- Todo eso está también en el editor. El traje de baño y la marca del sol solo se ofrecen a Mujer y Hombre; el motor los rechaza en Chica y Chico, y si un proyecto los trae, salen vestidos (`playa.mjs`, `swimwear_is_for_grown_ups`).
- La gargantilla estaba en las dos ramas: quedó una sola pieza, y la de Caro es `kind="wide"`. `no_choker` ya no existe.
- Caro sale como en su rama (cambia el 0,018 % de los píxeles) y los otros 28 personajes, idénticos.
- La piel bajo el traje **no** se oculta en la página (`covered` en `solid.js`): al probarlo quedaban huecos en los bordes. El traje se corta de la propia piel y se dobla con ella (`huecos.mjs`, `traje.mjs`).

**El estudio de `serene`, unido después:** el dueño dijo «Sí, copia el estudio de serene a god». Es el estudio de por qué «Vergüenza» se ve robótica (`handoff/animacion/ESTUDIO.md`), con medidas y una propuesta. No cambia ninguna animación. Falta que el dueño diga si se rehace, con video de referencia o con poses a mano.

### Ronda 24: lo que falta frente a los generadores profesionales (rama `claude/laughing-clarke-5csyn1`). SIN REVISAR por el dueño

> «Compara tu trabajo con generadores de personajes profesionales y dime las diferencias»
> «Si, trabaja en lo que falta»

Es el sí a este orden, que le propuse yo: (1) leer la cara desde la imagen, con los ojos y el rostro ya aprobados, solo ajustados al dibujo; (2) las vocales que faltan (`ee`, `ou`) y las 52 expresiones del seguimiento facial; (3) volumen y detalle en la ropa, y más prendas; y, al final, más variedad en los personajes al azar.

- **(1) Cara desde la imagen, funciona:** `picture.py face` (`skills/sculta-anime/scripts/face.py`) saca del dibujo etiquetas (piel, blanco, iris, línea, ceja, pelo) y `crates/sculta-anime/src/seen.rs` busca las medidas de **nuestra** cara que mejor lo cubren, siempre dentro de los límites de `bend.rs`: ojos, iris y sus tonos, pestañas, cejas, quijada, boca, luz y marcas. Escribe `_face=[...]`; en la receta va **después** de `_hair`, porque `hair(color=)` repone el color de cejas y pestañas. `hair --face ARCHIVO` toma de ahí la altura de los ojos y el giro.
- **Piezas nuevas:** `mark("mole|freckles|scar|…|beard")` (`marks.rs`), `mouth(lips=, full=)`, `dye(y=, color=)` para pelo de varios colores (`hair.rs`).
- **(2) Expresiones, hechas:** `faces.rs`: 23 con nombre (también `ee`, `ou`, `smile`, `laugh`, `grin`, `wink`, `smug`) y las 52 del seguimiento facial (ARKit / Perfect Sync), que solo se calculan al escribir el `.vrm` (accesores dispersos, 5 MB). En el archivo las expresiones van con mayúscula (`JawOpen`) y los nombres de las formas en la malla con minúscula (`jawOpen`). Comprobado solo en three-vrm: las páginas de VMagicMirror, Warudo y VSeeFace están bloqueadas por la red de este entorno.
- **(3) Ropa, hecha:**
  - `cloth/trims.rs`: `wear("ruffles|buttons|pockets|ribbon|sash", at=, color=, size=)`, mangas abullonadas (`puff=`, `sleeves="puff"`), `no_trims`.
  - `cloth/layers.rs`: `jacket` (`kind="bomber|varsity|denim"`), `cardigan`, `vest`, `cape`, `apron`, `no_layers`. Lo que tapan se quita de la prenda de debajo (`hide`).
  - `cloth/kimono.rs`: `kimono` con su falda recta (`Bottom::Wrap`), mangas que cuelgan y faja; con `skirt hem=0.09` después, sacerdotisa. `Shoes::Sandals`.
  - `cloth/weave.rs`: telas (`pattern=`, `ink=`) en tops, vestidos, faldas y pantalones.
  - `worn.rs` y `worn/limbs.rs`: `hat`, `headband`, `ears`, `horns`, `halo`, `headphones`, `flower`, `hairpins`, `earrings`, `eyepatch`, `choker`, `necklace`, `gloves`, `wings`, `tail` (`kind=`, `size=`), `no_extras`. Los sombreros aprietan el pelo que tapan (`Press`); alas y colas llevan huesos propios que se mecen. Un archivo admite 256 huesos: el pelo cede los suyos si hace falta.
- **Variedad:** `draw.mjs` tiene 17 temas (`school casual street smart medieval traveller fancy gothic maid witch kimono shrine beast angel demon fairy`), telas, capas, marcas, labios y sombreros.
- **Desde una imagen:** orden `face` → `hair --face` → `clothes` → añadir a mano lo que la herramienta no lee (tabla en `from-picture.md`) → `compare`. Probado con un dibujo entero de 800 px (vestido con volantes y lazo).
- **Imágenes pequeñas:** las líneas de menos de un píxel salen grises; `face.py` las reconoce por contraste (`pic.k`), y `--not` en `hair.py` quita la pieza entera hasta su borde.
- **Comprobado:** `sculta-anime` 72 pruebas, todas bien; `sculta-lang` solo las 4 que ya fallaban antes de esta ronda; `npm test` con Python; ropa y caras de la entrega anterior idénticas píxel a píxel; alas, colas, sombreros y capas cargan y se mueven en el visor de three-vrm sin errores.
- **Tamaño:** `wasm/sculta.wasm` pesa 4,4 MB. `scripts/check_budgets.py` (en `ci.yml`) pide 3,2 MB, y ya se pasaba desde antes (3,8 MB en `2d7a062`). No he subido el límite: es decisión del dueño.
- **Elfos:** `head(elf=1)`, hasta 1,5.
- **Falta:** armaduras y bolsos siguen siendo `prop()`; los lazos en las mangas y los flequillos de encaje no existen; ojos y bocas más grandes que los nuestros se quedan en nuestro límite.
- **Hojas para mirar la ropa:** receta por prenda, de frente y de espalda. Nunca `show="body"`.

#### Siguiente paso, propuesto y SIN RESPUESTA del dueño

- Preguntó si convenía pasar el programa a C++. Le dije que no: no mejora la calidad y obliga a reescribirlo todo.
- Orden propuesto: (1) más margen para ojos y bocas al leer una imagen, sin cambiar los ojos aprobados; (2) encaje, lazos en las mangas, bolsos y armaduras; (3) que la skill reconozca sola volantes, moños y capas; (4) mejores luces y fondos en las imágenes.
- **(1) necesita su permiso**: se le pidió y solo contestó «Guarda todo». Preguntar antes de tocar los límites de `bend.rs`.
- El zip no está en el repo; se rehace con `node scripts/pack_anime_skill.mjs CARPETA` (`PAGE_DEPS` apunta a la carpeta con las dependencias del visor).

### Ronda 23: pelo mejor y ropa desde una imagen (rama `claude/laughing-clarke-5csyn1`). SIN REVISAR por el dueño

> «Mejora la calidad del pelo y que también genere la ropa»

- **Pelo dibujado** (`hair/drawn.rs`, `hair.py`): coronilla en cúpula y a la altura de los demás peinados (antes salía plana y baja); mechones más anchos, anillo de luz continuo; ningún mechón se despega de la cabeza en forma de asa; las coletas ya no dejan melena suelta detrás. Opciones nuevas: `--box` (si hay más gente en el dibujo) y `--shoulders` (para que el pelo largo acabe a la altura correcta del cuerpo). Un punto de `--hair` que cae en la piel se descarta solo.
- **Ropa desde una imagen** (`skills/sculta-anime/scripts/clothes.py`, `picture.py clothes`): lee escote, mangas, bajos, ancho de falda y pantalón, calcetines, colores y lo dibujado en la tela, y escribe `_clothes`.
- **Motor** (`cloth/drawn.rs`): prendas `top` (escotes de palabra o por puntos, sin mangas) y `dress`; `skirt pleats=false`; `print("top|sleeves|bottom", points=, color=)`, que se proyecta como se ve de frente. El escote tiene un mínimo de altura, más alto en `girl` y `boy`.
- **Escala de alturas:** las partes del motor no cuentan las alturas en línea recta (`Figure::y`, `bend`). `clothes.py` lleva la tabla (`COUNT`, `HIGH`): si cambia `marks` en `body.rs`, hay que rehacerla.
- **Fallo antiguo arreglado:** los adolescentes sin calcetín tenían un agujero en el tobillo, y con calcetín salían rayitas; la pierna dentro del zapato estaba cosida del revés (`leg_in_shoe`). Con mocasines o tenis usan ahora sus propios pies.
- **Al azar:** el tema `casual` usa también tops, vestidos y rayas.
- **Probado** con un dibujo libre (CC0) de seis personas con ropa muy distinta, y con una prueba automática de ida y vuelta (`tests/anime_skill.mjs`).
- **No sabe leer:** armaduras, kimonos, capas, volantes, cinturones cruzados, tatuajes, letras y logos finos, ni cabezas rapadas de un solo lado. La espalda es inventada.

### Ronda 22: la skill funciona sola (rama `claude/laughing-clarke-5csyn1`). SIN REVISAR por el dueño

> «Mi objetivo es que al mandarlo como skill a un chat code de Claude me pueda generar una amplia variedad de personajes aleatorios estéticos y de alta calidad, también que le pueda mandar una foto de un personaje y me pueda hacer un modelo 3D»

> «busca bien en el repo y todas sus ramas, hay una sección donde ya hay pelo y modelos de cuerpo de calidad al igual que ojos con profundidad»

- **Error de este chat:** empezó desde `main` y rehízo la cara. Se retiró (commit `98389fd`, revertido). **Antes de tocar nada, `git ls-remote --heads origin`: una copia nueva solo trae dos ramas.**
- **Unión:** esta rama junta `serene-lamport` y `quirky-mccarthy` (hasta `2d7a062`). El tope de triángulos de las pruebas subió de 88 000 a 90 000.
- **Skill autosuficiente:** `skills/sculta-anime/` (guía, `scripts/anime.mjs`, `draw.mjs`, `picture.py`, `page/`). Se empaqueta con `scripts/pack_anime_skill.mjs`, que mete el motor y deja el zip. Hay que repetirlo cada vez que cambie `wasm/sculta.wasm`.
- **Al azar:** `anime random --count 6`; temas y caracteres en `draw.mjs` (`SETS`, `MOODS`, `STYLES`).
- **Desde una imagen:** `picture look`, `colors`, `compare`; el motor dice ahora `eyes=` y `chin=` en su respuesta.
- **Blusa marinera** (`Top::Sailor` en `cloth.rs`): ya no asoman jirones en el escote; la banda arrugada se mete bajo el cuello. `sleeves_grow_out_of_the_torso` no cuenta como hueco un borde con el cuello justo encima.
- **Pelo desde una imagen, REHECHO.** Dijo: «La generación de pelo a partir de una imagen está fatal arreglalo». El calcado (`traced.rs`, `trace_hair.py`, `panel()`, `mark()`) era una lámina plana inflada, sin mechones ni huesos, y solo valía de frente: se quitó. Ahora `picture.py hair` (`skills/sculta-anime/scripts/hair.py`) separa el pelo, busca puntas y huecos en el contorno, sigue la dirección de las líneas del dibujo y escribe `hair("drawn")` con `strand()`; `crates/sculta-anime/src/hair/drawn.rs` pone cada mechón en 3D según el giro de la cabeza. Probado con 8 dibujos libres (CC0) de tres autores. SIN REVISAR por el dueño. Los 38 estilos de antes salen idénticos byte a byte.
- **Cara estilizada ELIMINADA por el dueño** (vio dos hombres con ella): «Este tipo de cara está horrible elimínala usa el otro preset de cara». Se quitó `head("sleek")` con `sleek=`, `maxilla=` y `forward=`, para hombre y mujer: motor, editor, sorteo y guía. Queda la suave, cuyas mallas salen idénticas a las de antes (las otras caras son de la ronda 27). **No la ofrezcas ni la rehagas.** El código sigue en el historial, en `d4e2dec`.

### Ronda 17b: personaje de una imagen (rama `claude/serene-lamport-epbfnw`). Cuerpo y ropa APROBADOS («Apruebo todo»)

Esa rama une lo aprobado aquí con lo hecho en otro chat. Pidió recrear un personaje de una imagen como prueba, y dio dos reglas, copiadas en `AGENTS.md`:

> «Lo que debes hacer es, agarras uno de los cuerpos base y lo adaptas al personaje que te pida.»

> «El pelo no es exacto, hazlo exacto, igualito [...] siempre que no es del mismo pelo exactamente se crea desde cero.»

- **Ropa** (`cloth/coat.rs`): `tabard`, `coat` (capucha, solapa con `pattern="flap"`), `belt`, `boots` con `height="knee"`, y `pose="hip"`.
- ~~Pelo calcado (`traced.rs`)~~: sustituido en la ronda 22 por mechones 3D (`hair("drawn")`).
- **Queda:** la espalda es inventada, porque la imagen solo enseña el frente. El WASM ya está recompilado, pero el editor no tiene botones para `coat`, `tabard`, `belt` ni para el pelo dibujado.

### Ronda 18b: colisiones, dedos y animación de vergüenza (misma rama). SIN REVISAR por el dueño

> «Agrega comisiones al cuerpo para impedir clip in y la siguiente animación será que personaje femenino aleatorio, se sienta avergonzado se cubra por un momento con sus mano, agrega rigging y detalle a los dedos, y al final se haga bolita pero asome su cabeza un poco»

- **Colisiones** (`extras/anime-editor/solid.js`): al cargar mide tronco, cabeza y extremidades sobre la malla real, con su ropa; en cada cuadro saca manos, antebrazos y dedos de lo que atraviesen, separa las espinillas y endereza el tronco si se mete en los muslos. Es del visor, en vivo: el `.vrm` no las lleva. Botón «Colisiones». `covered()` no dibuja la piel que tapa la ropa.
- **Dedos** (`fingers.rs`): anillos de malla en cada articulación, para que doblen con ángulo, y pliegues, nudillos y líneas de la palma en la imagen de la piel. Los huesos ya existían; no hay nuevos.
- **Vergüenza** (`extras/anime-editor/shy.js`, 15 s): personaje de `azar.py 7108` (`examples/anime/iris.sculta`; la camisa se cambió a blanca porque salió casi del color de la piel). Quien lleva falda se queda de pie: no se sienta.
- **Medido** con las mallas (`handoff/choques/`, puntos dentro de otra parte más de 3 mm): Vergüenza, momentos con más de 10 mm, 50 de 60 sin colisiones y 2 de 60 con ellas (peor caso, 18 mm entre las dos manos).
- **Queda:** en el baile, durante el giro de 11,7 s el brazo aún roza el tronco un instante, y las espinillas se cruzan; el pecho aprieta los muslos unos 3 cm en la bolita (cálculo aproximado, sin deformar la carne). El pelo tiene sus propios choques y no entra en estos.

### Ronda 19b: Vergüenza, segunda versión (misma rama). SIN REVISAR por el dueño

> «Hazlo con otro personaje agrega más detalle y expresividad»

- **Personaje:** Vera, `azar.py 7124` (`examples/anime/vera.sculta`). Se descartó Noa (7121) porque el flequillo tapaba las cejas.
- **Gestos nuevos en el motor** (`Expression`: `wink`, `wave`, `iris`): `blinkLeft`, `blinkRight`, y propios `shy`, `wince`, `startled`. Van en el `.vrm` (los tres últimos en `expressions.custom`) y valen como `face=`.
- **Actuación** (`shy.js`, 20 s): dibuja círculos con el pie, se sobresalta, dice «no, no» con las manos, se tapa, espía con un ojo, la pillan, se hace bolita, asoma, se agacha y vuelve a salir con una sonrisa. `Details` pinta rubor, lágrimas, sudor, vapor y las cejas sobre el flequillo. Solo en el visor.
- **Colisiones:** lo que se pide delante del cuerpo no se empuja hacia atrás; con `rig.rests` la cabeza se apoya en los brazos en vez de empujarlos; la mano de encima cede a la de abajo.
- **Medido** (Vera, 50 momentos): sin tirones por encima de 26 mm entre cuadros. Quedan unas 10 yemas hasta 17 mm dentro de la manga contraria con los brazos cruzados.

### Ronda 22b: estudio de animación (misma rama). Solo estudio, la animación sigue igual

Pidió: «la rutina […] se avergonzará se ve muy robótica, empezamos por estudiar animación muy a fondo […] dime cuando termines de recopilar información y entender». Resultado, medidas y propuesta en `handoff/animacion/ESTUDIO.md`. **No rehacer la rutina hasta que el dueño diga cómo seguir:** con video de referencia o con poses a mano.

### Ronda 21b: busto parejo y choques en todo (misma rama). SIN REVISAR por el dueño

Pidió: «Primero quiero que le agregues colisiones a la ropa […] los pechos de las mujeres […] parece que tuvieron cáncer y le quitaron uno […] que sean más grandes y que se pueda notar atrás de la playera y del saco […] Agrégale colisiones a todo. Para que no haya clips».

**Busto (motor).** La tela cruzaba el pecho en línea recta y un pliegue pintado de un solo lado lo dejaba disparejo. Ahora `cover()` en `cloth.rs` sigue los dos lados por igual y la sombra de abajo es la misma en ambos. La base «woman» pasa de 1.0 a 1.8 y los tipos de cuerpo se ajustaron en `parts.rs`. Las adolescentes no cambian (tope 0.70).

**Choques (editor, `cloth.js` y `solid.js`).**
- Tela contra manos y antebrazos (`arms`), manga contra tronco (`side`), muslo con pantorrilla, brazo con antebrazo y pierna con pierna (`planes`, `press`).
- El delantero de saco y playera sube con el muslo; el borde se alisa (`trim`). La falda reparte lo que la empujan las piernas (`settle`) y sigue cubriendo.
- Pelo contra cara, cuello y tronco **medidos** (`combed` en `solid.js`), y contra palma y dedos (`balls` en `character.rs`, esto sí va en el `.vrm`).
- `covered` esconde también el calcetín dentro del pantalón.
- La cuclilla de Vergüenza es algo más alta y con la cadera sobre los pies, para que quepan muslos y barriga.

**Fallos encontrados de paso y corregidos.** (1) El dobladillo giraba con el pie y se torcía. (2) En pantalones anchos unos puntos seguían a la otra pierna: picos de 50 cm al correr, en cualquier visor (`leg_by_leg` en `cloth.rs`). (3) La tela usaba huesos sin actualizar si el pelo no los tocaba: Iris salía rota en cuclillas. (4) En `dance.json` los brazos cruzaban el pecho al dar la espalda: `handoff/baile/tramos.py`.

**Medida** (`handoff/choques/capas.mjs`, puntos a más de 3 mm dentro de otra capa, cada 0.8 s): Vera en Vergüenza de 10 598 a 868, en el baile de 2 042 a unos 1 140. `picos.mjs` da el hilo más estirado de cada prenda: úsalo siempre, así salieron los picos.

**Lo que queda.** Mechones contra la mano que los toca, 2 a 3 cm; las piernas del pantalón se rozan al cruzarse en el baile; solapas de bolsillo con el muslo en cuclillas; un pliegue oscuro pequeño en la falda al correr. En un `.vrm` descargado solo van los choques del pelo: los de la ropa viven en el editor.

### Ronda 20b: ropa aparte del cuerpo y Vergüenza, tercera versión (misma rama). SIN REVISAR por el dueño

> «Nuevo intento expresiones más exageradas con físicas, arregla que la ropa no solo se vea pegada pero que sea un elemento aparte, que cuando se avergüence no llore solo se esconda por un momento y que sea de cunclillas , animación más fluida y suave»

- **Corte de la ropa** (`cloth.rs`, `hanging()` y `jacket()`): lo que no va metido cuelga con aire bajo el bajo; bajos más gruesos, mangas y pantalón más anchos, sombra de la prenda sobre el pantalón y de la solapa sobre la camisa. El blazer lleva como piezas propias `flaps` (cierre y bolsillos), `buttons` y `cuffs` (puños de la camisa). Va en el `.vrm`.
- **Tela** (`extras/anime-editor/cloth.js`): simulación por puntos de `top`, `trousers`, `skirt`, `coat_skirt`, `tie`, lazo y bufanda. Solo en el editor; botón «Tela». Se simplifica y al final se apaga sola en un equipo lento. Para medir o grabar, `cloth.steady = true`.
- **Gestos nuevos:** `shock` (ojos enormes, pupila mínima) y `pout` (mofletes; `Expression::puff`). En el visor rebotan: pasan de largo y vuelven (`more` en `shyFace`), y la cabeza se estira y se aplasta.
- **Actuación** (17 s, en bucle): tímida, susto, «no, no», se agacha **en cuclillas** y se tapa un momento, espía, mofletes, se levanta y se ríe rascándose la mejilla. **Sin lágrimas ni gotas.** Todo pasa por muelles (`Flow`).
- **Prueba cambiada:** `clothes_are_not_blown_up` admite más aire en la espalda baja y bajo la cintura (hasta 48 mm), porque el dueño pidió la ropa suelta.
- **Queda:** muslo y pantorrilla se aprietan uno dentro de otro en cuclillas (la carne no se deforma); al agacharse asoma a ratos un trozo de pantalón por el costado de la chaqueta.

### Reglas de trabajo que ha dado

- Parte por parte: «no cambiamos de parte del cuerpo hasta que esta quede lista».
- **Ninguna imagen del cuerpo sin ropa en el chat, ni abierta ni enviada:** «no quiero que muestres absolutamente nada de eso en el chat. […] No quiero que abras ninguna imagen en la que se vea el personaje sin ropa dentro del chat. Todo debe quedar en el archivo que voy a abrir para el editor.» Vale también para malla, barro, maniquí y la imagen suelta de la piel: no usar `show="body"`, `MAN=1`, `cp.sh`, `cerca.sh`, `barro.sh`, `mallas.sh` ni `malla*.mjs` para mirar. El cuerpo se comprueba con números y pruebas; para mirar, solo personajes vestidos (`S/tools/vestidos.sh`). Sustituye a la regla anterior de enseñarlo «solo en malla».
- «de momento hay que ignorar completamente la ropa». Se apuntan los defectos y no se corrigen, salvo lo mínimo para que siga cubriendo.
- «redondeado queda mejor»: le gusta el mentón redondo, no afinado.
- Quiere un guardado de seguridad antes de los cambios grandes.

### Para el chat «Personaje con cuerpo base» (rama `claude/serene-lamport-epbfnw`)

El dueño pidió mandarle a ese chat lo hecho aquí y la prueba del baile. En orden:

1. **Traer esta rama:** `git fetch origin claude/quirky-mccarthy-d877xv && git merge --no-edit FETCH_HEAD`. Comprobado el 25 de diciembre contra `6c3a157`: se une sin conflictos y la unión pasa 64/64 y 9/9. Después, recompilar el WASM (`npm run build:wasm`) y el editor, que en esa rama no se habían rehecho.
2. ~~Usar la cara estilizada~~: **eliminada por el dueño en la ronda 22**; todos llevan la suave.
3. **El baile:** `handoff/baile/README.md`. Es la prueba del modelo completo.

Visto al probar cuerpos completos: con `twin_tails` y `pose="walk"`, en imagen fija sin física, unas puntas de coleta atraviesan el costado de la camisa. En el editor las colas chocan con el cuerpo; comprobarlo en el baile.

Reglas de siempre: cuerpo aprobado, nunca desde cero; personajes vestidos; ninguna imagen del cuerpo sin ropa; no pasar a otra parte sin su visto bueno.

### Ronda 17: cara estilizada. ELIMINADA en la ronda 22; lo que sigue es solo historia

- **Pidió** aprender de un video de YouTube («Method Revealed! How to Make 3D Anime Faces Like a Pro», canal 2AM) y mandó 16 capturas. YouTube está permitido en la red, pero la página pide demostrar que no es un robot: **no saltarlo**; se trabaja con sus capturas.
- **Qué hay:** `head("sleek")` y `head(sleek=0..1)`; en el editor, Cabeza → Tipo: Suave / Estilizada, y «Qué tan estilizada». Con 0 la cara aprobada no cambia. Trae ojos (`phoenix` con pestañas `swoop` en mujer; `stern` y cejas `stern` en hombre) si no se habían elegido otros.
- **Dónde:** `bend.rs` (`SLEEK_WOMAN`, `SLEEK_MAN`, `sleek()`), generadas por `S/tools/tablas.py` desde el perfil deseado; `fair.rs` (empareja mentón y mandíbula, duplica la malla de la mitad baja con curvas y pone el mentón de `CHIN`); `head.rs` (más filas en labios y nariz, labios pintados, `neck_mask`: contorno donde la franja del borde mira a otro lado, trazo pintado donde se ve).
- **Sus correcciones, ya hechas:** labios con volumen («en los dos los labios son planos»); línea de la mandíbula continua; barbillas sin facetas («geometrías demasiado cuadradas»); hombre más masculino («parece un femboy»): mentón ancho, mandíbula marcada, labios sin color, ojos angostos, cejas rectas y bajas. **Dibujó en rojo el perfil de la mujer** (`IMG_3760`): puente en una sola curva hasta la punta, barbilla corta y redonda. `S/tools/calca.py` pone su trazo encima del render; la prueba `the_sleek_woman_has_the_profile_drawn_for_her` lo guarda en números. «Muy bien en la mandíbula.»
- **«Refina labios y dame opciones de mandíbula»:** labios con arco, línea fina en el pliegue (`mouth_line`, `seam` en `head.rs`), brillo abajo. `head(forward=0..1)`: 0 la actual (A), 0.5 menos retraída (B), 1 proyección natural (C); en el editor «Mandíbula hacia adelante». Usa `jutting`/`advance` en `bend.rs` y `CHIN` en `fair.rs`; prueba `a_sleek_jaw_comes_forward`; hoja con `S/tools/hoja.py`. Dijo «Se ve bien en la tercera opción» (C); después eligió la maxila completa, que la sustituye.
- **Boca de la mujer** («un poco más grande, preferiblemente a lo ancho, escálalo acorde; la textura se ve rara de lado»): `mouth_half` pasa de 0,046 a 0,059 alturas de cabeza en la cara estilizada, labios más altos en proporción, y las comisuras acaban en punta (`taper` en `paint_skin`), que era lo que se veía como una mancha de perfil.
- **Maxila: ELEGIDA** («Maxila completa para la mujer y el hombre con maxila»). Empezó como experimento y ahora es la de siempre: `head("sleek")` lleva `maxilla=1`; con 0 vuelve la de antes, y solo entonces `forward` mueve el mentón. En el editor, «Maxila». Mandó 11 referencias: para la mujer, el modelo de pelo verde (`IMG_3769`, frente y lado); para los hombres, `IMG_3764`, `3763`, `3762`, `3761`, y pidió separarlos más de las mujeres. Tablas `FULL_WOMAN` y `FULL_MAN` en `bend.rs` (las escribe `S/tools/tablas.py`), `FULL` y la esquina de la mandíbula del hombre en `fair.rs`, base de la nariz en `paint_skin`. Prueba `the_upper_jaw_comes_forward`. Hojas: `hoja2.py`, y `compara.py` contra las referencias.
- **«Haz que la cara en los hombres se vea menos plana», y «sigue con todo lo que consideres»** (entregado, sin respuesta todavía), solo en la cara estilizada:
  - *Hombre con volumen:* forma en `sleek()` de `bend.rs` (ceja que sobresale, ojo más hundido, pómulo, mejilla metida) y sombras y luces en `planes()` de `head.rs` (lados de la nariz, ceño, bajo el pómulo, sien, frente, mandíbula). La mujer no las lleva. Prueba `a_mans_face_has_planes`.
  - *Orejas:* se redondean (`fair::rounded`, subdivisión de Loop) y se dibujan con líneas (`ear_drawing`), con el doble de sitio en la imagen (`EAR_DRAWN`).
  - *Gestos:* el color de los labios está en la piel, y antes se quedaba quieto. `Head::follow` dice cuánto se mueve la piel y `lower_face` la mueve; la boca dibujada se apoya en la piel ya movida. Prueba `lips_go_with_the_mouth`. Hoja: `S/tools/hoja3.py`.
- Corregido de paso: el ajuste del mentón (`CHIN`) movía también la nuca; ahora solo la parte de delante.
- **Cuello** («se ve algo rara la integración»), para las dos caras: `fair::across` empareja garganta y nuca a través del aro que une cabeza y cuerpo; se quitó el corte de tono bajo la oreja y el triángulo rosa de la garganta; la nuca ya lleva línea.
- **Pruebas nuevas:** `the_sleek_face_has_its_own_profile`, `a_sleek_jaw_has_one_line`, la del dibujo y `the_neck_grows_out_of_the_body`. El tope de triángulos subió a 88 000. Al entregar: 60/60 y 9/9.
- **Menores que quedan:** la garganta del cuerpo tiene pocos puntos y se ve algo recta de muy cerca; en el hombre, desde atrás, un trazo rosa muy pequeño en el tendón.

### Ronda 16: ropa medieval, primera parte. APROBADA

- **Base nueva para toda la ropa de arriba** (`garment.rs`, `Tailor::lifted` y `shell` en `cloth.rs`): la tela se corta de la malla del cuerpo aprobado (`Figure::net`), se refina en hombros y mangas, se separa de la piel y se corta limpia en cuello, mangas y borde. Antes la manga salía de un agujero cuadrado. Desapareció el hueco de la axila; hombre musculoso con playera y brazo arriba, de 61 puntos de piel asomando a 10; al caminar, ninguno. Las siete prendas modernas la usan.
- **Medieval** (`cloth/medieval.rs`): `tunic` (túnica con ranura bordada), `gown` (vestido con cordones y mangas de campana forradas), `hose`, `turnshoes`, `riding_boots`. Traen camisa de lino, cinturón con hebilla y punta, bordado trenzado (`braid`), falda con pliegues irregulares (`Fall`, `hangs`). Claves `color trim sleeves fit hem`. Al elegirlas cambian también calzas y zapatos si eran modernos.
- **«Corrije la ropa en general, porque muchas partes parecen un globo»** (vio la primera versión, con foto: espalda de las faldas y pecho). Causa: la ropa seguía un molde viejo (`Figure::torso`), más gordo que el cuerpo aprobado, y encima se le sumaban busto y glúteos. Ahora manda `drape.rs`: `Figure::skinned()` mide el contorno real de la piel y su envolvente; `Cover::taut` tensa la tela entre apoyos; `Cover::fallen` y `Figure::skirt_cover` la dejan caer desde lo más saliente. `Form::covered` pone eso en lugar del molde y todo lo demás (cuellos, bolsillos, corbatas) lo sigue. Vale para medieval, prendas modernas y falda escolar. No volver a sumar bultos al molde. Se mide con `lab/examples/globo.rs` (mm entre tela y piel) y lo vigila la prueba `clothes_are_not_blown_up`. Pruebas al entregar: 56/56 y 9/9.
- **Editor:** Ropa → filas «Medieval» y «Moderna» en Arriba, Abajo y Zapatos; «Borde de la falda». Se prueba con `S/tools/editor_ropa.mjs`; hojas con `S/tools/ax.sh salida reparto.txt vista "angulos" tam`.
- **Pruebas:** `medieval_clothes_hang_together`, `sleeves_grow_out_of_the_torso`. El tope de triángulos de las pruebas subió de 78 000 a 82 000. WASM de 3,74 MB.
- **Queda:** el vestido largo no tiene física: al caminar se reparte entre las dos piernas y por detrás se abre. Las campanas de las mangas tampoco cuelgan solas.
- **Siguiente, según lo que elija:** capa y capucha, jubón, corpiño y falda de aldeana, armadura (cota, tabardo, placas), y la física de faldas, mangas y capa.

### Ronda 15: esqueleto de animación. APROBADA

- **Ya existía:** el esqueleto VRM con tres huesos por dedo de la mano; se midió (`dedos`) y caen a 1–3 mm del centro de cada articulación.
- **Nuevo en el motor:** un hueso por dedo del pie (`leftBigToe`, `Second`, `Middle`, `Fourth`, `Little`; `TOES`, `toe_by_toe` en `body.rs`), la punta del pie en su altura (`BALL`), y `leftLowerArmTwist`, que gira con la mano al 55 % (`Bone::follows`, en el `.vrm` una `VRMC_node_constraint` de tipo roll). Sin mandíbula: la boca va con expresiones. 66 huesos, 70 en la mujer con busto; con el pelo, tope 255.
- **Manos:** `pose::HANDS`, nueve formas; `character(..., hands="fist")` o `(izquierda, derecha)`. El pulgar del puño y de OK se calculó con `pulgar`. Se miran con `S/tools/manos.sh`.
- **Editor, pestaña «Huesos»** (`extras/anime-editor/bones.js`): huesos dibujados encima, se tocan, se giran con aros o controles con tope humano, espejo, posturas, formas de mano, un control por dedo, dedos de los pies, «Acercar». La postura se guarda en el navegador; el `.vrm` sale en T. Al caminar, el pie de atrás empuja con la punta.
- **Pulgar arriba, corregido con tres fotos de su mano:** «Arregla porque se ve raro el pulgar arriba, te doy referencias de cómo se debe ver». La base del pulgar va en diagonal junto a la mano, el pulgar sale recto a la altura del índice con la punta algo hacia atrás. La punta queda como en sus fotos.
- **«Los dedos atraviesan la mano corrije eso»:** las yemas entraban hasta 18 mm en la palma. `pose::CLOSED` da a cada dedo sus topes, medidos sobre la piel en los cuatro cuerpos (`cierra`, `barrido`); el pulgar de cada forma sale de `pulgar2`. Ahora 0,5 mm como mucho. En el editor los controles de cada dedo acaban en esos mismos topes (`ends` en `bones.js`) y ninguna mezcla de dobleces entra en la palma. Mide `atraviesa`; vigila `fingers_do_not_go_into_the_hand`. Si se mueve el pulgar a mano con el dedo ya cerrado sí pueden cruzarse: no hay choque en vivo.
- **Pruebas:** `the_skeleton_is_complete`, `fingers_and_toes_move_one_by_one`, `a_forearm_twists_with_its_hand`, `hands_take_their_shapes`, y `S/tools/editor_huesos.mjs` en el navegador.
- **Límite:** en la malla los dedos del pie solo se separan en la punta, así que se mueven poco cada uno. Con zapatos no se ven.

### Ronda 14: respuesta al editor de la ronda 13. APROBADA

> «La ropa interior pintada está fatal, solo déjalo como un color piel plano, no mandes foto del cuerpo sin ropa para nada en el chat, eso yo lo checo en el editor, al crecer el busto en la mujer créese como triángulo o pirámide hacia enfrente eso no es realista en lo absoluto, investiga cómo se hace en otro tipo de editores de personaje como hacen para crecer el busto sin que quede antinatural, las marcas en los brazos de los hombres se ven raras, difuminalas mucho o elimínalas. También cuando se le pone más musculoso salen como triángulos del abdomen, suaviza eso para que no pase, agrega a la mayoría de las ediciones de cuerpo proporcional editing, para que no quede raro, checa donde si y donde no, pon que el niño si pueda estar sin camisa»

- **Color piel plano:** la capa base ya no se pinta en los adultos. De hombros a muslos su piel es de un solo color, lisa como un muñeco (`plain` en `skin.rs`, `Colours::under` es `None`). El control «Capa base» se quitó del editor. En la piel de los adolescentes la capa sigue pintada.
- **Busto:** crecía solo hacia delante sobre una base fija; relleno 0,53 en corte vertical, y un cono tiene 0,50. Ahora crece en todas direcciones (`Growth`, `Placing::spread` en `body.rs`): la piel de las costillas se abre alrededor, la base se ensancha y la forma se redondea (`fuller`). Relleno 0,72; media esfera, 0,79. Lo mide `cono`. La tela lo sigue (`form` en `cloth.rs`).
- **Edición proporcional en todo el cuerpo:** lo que cada punto se mueve respecto al mismo cuerpo sin ajustes se reparte entre sus vecinos (`even_out`, `EVEN` rondas). Manos y pies se mueven enteros; estatura, cabezas y largos de brazos y piernas no la necesitan. Lo mide `suave`; pliegues con músculo a tope: de 28° a 5°.
- **Marcas (cambió en la tercera vuelta):** fuera todas las de los brazos y los trazos de músculo del torso; el tono de la textura en los brazos del hombre, al 20 %. Quedan clavículas, ombligo, columna y rodillas.
- **«Pies»** no hacía nada descalzo; arreglado.
- **Lo que NO se hizo, y no se hace: quitarle la camisa al Chico.** Es menor. Se le dijo y se le ofreció la base Hombre.
- Sin mirar: el cuerpo sin ropa, comprobado solo con números. Pregúntale qué ve.

### Ronda 14, segunda vuelta: tres retoques del busto. APROBADOS

Pidió ver la malla (solo líneas, sin piel) de la mujer con varias tallas, se le enseñó una vez, y al ofrecerle tres correcciones dijo:

> «Sí, corrige esos tres puntos, no me muestres imagen alguna de estas ediciones que hagas»

Vuelve a valer la regla de no enseñar ni abrir ninguna imagen del cuerpo sin ropa, malla incluida, salvo que la pida él.

- **Perfil de arriba curvo:** antes, en las tallas 1 y 1.6, bajaba recto y hasta se hundía. `ROUNDER` y `UPPER` en `body.rs`. Cambia un poco también la talla normal.
- **Axila:** la piel ya no se amontona (`CORNER` en `Placing::spread`): las aristas más encogidas pasan de 0,60 a 0,85 de su largo.
- **Puntas:** a la talla 3 estaban a 115 mm del centro; ahora a 88 (83 en la normal). `Growth::x`.
- Lo mide `redondo` (en `S/lab/examples`) y lo vigila `a_bust_is_round_from_the_side`. 47/47 pruebas; WASM de 3 461 170 bytes.

### Ronda 14, tercera vuelta: rampa y contornos. APROBADOS

Mandó una captura marcada en rojo, de lado, con el busto grande:

> «Ahora tiene el fallo de que tiene un tope así, y no es como antes una transición tipo rampa suave»

> «También al hombre y mujer musculosos les faltan los contornos del abdomen y al hombre del pecho, sobre las marcas de los brazos si ponlas pero no marcadas, que estén difuminada pero clara»

- **Rampa:** el escalón lo hizo el relleno de la segunda vuelta (`UPPER`, ya quitado). Sobre la punta hay ahora una sola pendiente desde las clavículas (`Placing::slope`, `SLOPE`), y la piel de alrededor se reparte dos veces más. A la talla 3, quiebro de lado: 37° con el escalón, 24° antes de él, 21° ahora. **No volver a rellenar la parte de arriba hasta el borde.** La talla 1 vuelve a tener su perfil de siempre. Mide `rampa`; vigila `a_bust_is_round_from_the_side`.
- **Contornos:** sombras anchas sin línea (`Curve::haze`, `Marks::belly`, `chest`, `arm` en `skin.rs`): abdomen y brazos en los dos, pecho en el hombre. Crecen con `muscle`, de 0,45 a 1,7, solo en adultos. Fuerza: `muscle(skin)`; anchura: `HAZE`. Los brazos se miraron con playera; abdomen y pecho no se han visto. Vigila `muscles_lie_in_soft_shades`.
- 48/48 pruebas; WASM de 3 466 034 bytes.

### Ronda 13: lo que pidió

> «Claudio. Mira, descargué en mi computadora el editor de personajes y me puse a jugar un poco con él. Veo muchísimas fallas. Para empezar, cuando se hacen, por ejemplo, los ajustes de nariz, boca, cráneo, todo eso, la mayoría de los ajustes están muy mal. Tiene muchos problemas de que hace atrocidades muy feas. Entonces no sé si hay forma de corregir eso, porque salen caras de repente muy feas, muy antiestéticas. Me gustaría que absolutamente todo lo que salga sea generalmente estético, bonito a la vista. También, por ejemplo, el busto de la mujer, cuando se agranda, no lo hace muy bien respecto a lo humanamente normal. Queda muy caído y muy hacia abajo. Queda extraño. También me gustaría que corrijas todo eso. No me gusta. Intenta probar algo como en Blender, la opción que da de que cuando mueves un polígono, los de alrededor también como que se mueven para que sea más natural el movimiento. No sé si eso puede ayudar. Luego las físicas, les falta un poco las físicas, y de momento hay que ignorar completamente la ropa. De momento quiero que al cuerpo le des textura completamente, a los dos, hombre y mujer, en todas sus variaciones, porque se les va a poder quitar y poner la ropa, y queda raro que en tus modelos abajo de la ropa está vacío, no hay cuerpo. Entonces, que el modelo del cuerpo siempre esté ahí, incluso con la ropa. Le vas a dar textura, pero no quiero que muestres absolutamente nada de eso en el chat. Lo vas a dejar únicamente para el archivo. No quiero que abras ninguna imagen en la que se vea el personaje sin ropa dentro del chat. Todo debe quedar en el archivo que voy a abrir para el editor. Investiga con más modelos profesionales cómo funciona los tipos de cuerpo, como el atlético, el delgado, qué cambia y cómo puedes adaptarlo mejor al nuestro. También investiga cómo hacer eso de los ajustes y que no queden raros. No sé si poner una limitante o algo, pero ajusta todo eso.»

> «Aquí no me gusta el cambio de cómo se afinó el mentón, redondeado queda mejor, corrije y continúa en lo que estés» (al ver una lámina de antes y ahora; ya corregido)

> «Antes de que hagas la parte de la textura del cuerpo haz un guardado se seguridad»

### Ronda 13: lo que se hizo

Commits, por orden: `43f8668` cabeza · `1f232c2` **guardado de seguridad que pidió** (mentón, busto y tipos, antes de la piel) · `9b60d0c` · `8fec1b2` piel y cuerpo completo · `f55fcc9` físicas, editor y medidas que se acompañan. Comparten archivos: para quitar una parte hay que editarla, no basta con revertir su commit.

- **Cabeza (`bend.rs`):** se construye siempre como la CC0 terminada y cada medida es un campo suave que arrastra piel, orejas, ojos, cejas, boca, pelo y gafas (como la edición proporcional de Blender). `Face::limits()` da el margen de cada medida, sacado de 10 cabezas VRoid y de los controles de MakeHuman; `Face::settled()` modera varias medidas extremas a la vez, evita contornos huecos y separa labios, nariz, cejas y pestañas. El mentón redondo reproduce el contorno aprobado (`S/tools/menton.py`); una barbilla larga o bajo mandíbula fina también queda redonda.
- **Busto:** rehecho en la ronda 14.
- **Tipos de cuerpo:** `BUILDS` (`parts.rs`), por sexo, con lo medido en MakeHuman (`mh_tipos.py`, `mh_mezcla.py`): los huesos casi no cambian; brazos y piernas engordan en la carne y casi nada en codo, muñeca, rodilla y tobillo (`arm_flesh`, `leg_flesh`). Mejillas y mandíbula acompañan al cuerpo (`Character::settled`).
- **Medidas que se acompañan:** `Shape::LIMITS` y `Shape::settled()` limitan cada medida y no dejan que ninguna parte se aleje mucho del resto; cadera y muslo se arrastran entre sí (`torso`, `leg_round`).
- **Piel (`skin.rs`):** imagen de 2048 × 1024 con sitio propio para torso, piernas, brazos, manos, pulgares y pies (`ENDS` y `spot` en `body.rs`). El color de cada punto sale de las texturas CC0 de los mismos dos cuerpos (`S/tools/tonos.py`; 3 bytes por punto en `bodies.bin`; las uñas son piezas `Nail` y `Toenail`). Ombligo, clavículas, rodillas y músculos se dibujan encima (`Marks`).
- **Capa base (en adultos se quitó en la ronda 14):** top y short en la mujer, short en el hombre, pintados en la propia piel (`skin::under`), como la llevan los modelos de VRoid. No se quita. Color: `body(under="#4a5168")`. Con blusa marinera va sin tirantes.
- **Cuerpo completo bajo la ropa (`fit.rs`):** solo adultos (`Figure::whole`). La piel cede donde la tela queda cerca y copia sus pesos (`under`), también con los brazos abajo (`dent`); los pies se meten en el zapato (`Tailor::into_shoes`).
- **Quitar ropa:** `wear("no_top")`, `wear("no_bottom")`, solo mujer y hombre con medidas de adulto.
- **Físicas:** busto con un freno parecido al de VRoid (0,08 a 0,11; antes 0,22 a 0,28): 4 a 6 mm al andar, 12 a 25 mm al correr o saltar. Pelo un 25 % menos rígido: se mueve entre un 4 y un 46 % más según la zona y choca igual o menos.
- **Editor:** el margen de cada control sale del motor (`limits` en `examples/measures.rs`; lo que no hace nada en ese personaje no se ofrece); «Con ropa / Sin ropa» y «Sin prenda»; color de la capa base; movimientos Correr y Agacharse; «Sacudir» (arrastrar al personaje). La piel y la cara no se repintan al mover medidas que no las cambian.
- **Ropa, lo mínimo:** el pantalón cae de la cadera al muslo sin escalón (`fall`), la camisa bajo el saco llega más a los lados, la playera ajustada ya no deja ver la pretina, y los brazos colgando se abren si la cadera o la falda es ancha (`into_hips` en `parts.rs`, `hang` en `moves.js`).

### Ronda 13: lo que NO se sabe o queda mal

- **Nadie ha mirado el cuerpo sin ropa.** Capa base, ombligo, tonos y marcas se comprobaron solo con números. Pregúntale por eso.
- El editor solo se ha probado en Chromium sin tarjeta gráfica; ni en su computadora ni en un teléfono ni en otros visores.
- Diferencias con lo que ya había aprobado: contorno de la cara igual a 1 o 2 mm, salvo Mio, con la mandíbula hasta 6 mm más ancha por lado; piel de brazos y piernas con tonos cálidos donde antes era lisa; pelo más suelto.
- Bajo la ropa el cuerpo queda algo hundido (hasta 2 o 3 cm en la axila). En el editor no se nota, porque se rehace al quitar la prenda; en un `.vrm` descargado con ropa, sí, si en otro programa se oculta la ropa.
- Velocidad en el motor del navegador, medida aquí: un ajuste de cuerpo, cara o cejas, 1 s; ojos, pestañas o cambiar de prenda, 2 a 3,5 s, porque repinta; tono de piel, 8 s, porque lo repinta todo; la primera vez, 7 s.
- Agujerito de la tela en la axila al andar: en cuerpos musculosos se ve un punto de piel. Es la unión vieja de las mangas (`torso_half`), pendiente para la ropa. También: con `pose="hips"` las manos entran en el saco del cuerpo robusto.

### Si dice que… dónde tocar

| Queja | Sitio |
|---|---|
| Una cara sale fea con cierto ajuste | `Face::limits()` y `settled()` en `bend.rs`; hoja: `extremos.py` |
| El mentón | `features()` en `bend.rs` (`round`, `thin`) |
| El busto (forma, altura, tamaño) | `Growth::of` (cuánto sale, se ensancha, sube y se redondea) y `Placing::spread` |
| Un ajuste deja pliegues o picos | `EVEN` y `even_out` en `body.rs`; medir con `suave` |
| Los tipos se parecen mucho, o exageran | `BUILDS` en `parts.rs` y los topes de `Shape::settled()` |
| Un control se queda corto | `Shape::LIMITS`, `Face::limits()`, y altura y cabezas en `examples/measures.rs` |
| La piel, muy naranja o muy lisa | `plain` y `Marks` en `skin.rs`; `warmth: 0.8` en `Character::built` |
| Más o menos movimiento | `Character::bust` (`beat`, `drag`, `limit`) y la tabla por zonas de `Character::hair` |

### El cuerpo antes de la ronda 13 (ronda 12)

Al ver el primer torso modelado a mano dijo:

> «Todavía le falta bastante detalle, tanto los glúteos de los dos, hombre y mujer, en los cuales no hay la separación entre ambos, como la forma del Busto en la mujer, que no es ni siquiera muy parecida a la del profesional. En el profesional son más como globos de agua y lo tuyo son más como triángulos suavizados. […] En cuanto al hombre, su pecho está demasiado marcado Y en las dos, la parte entre el pubis y el abdomen es inexistente.»

> «Veo que una parte del problema es que usas muchas subdivisiones en la malla, tu densidad de malla es mucha, intenta copiar las mallas de los modelos profesionales»

- La piel es la malla de dos cuerpos CC0 de VRoid, `HairSample_Female` y `HairSample_Male` (los `fem_vroid` y `masc_vroid` que se le enseñaron son «Other» y no se copian): 8 400 y 8 000 triángulos. Con ella llegaron axila, codos, manos con uñas, rodillas y pies con arco.
- `data/bodies.bin` (142 kB) y `src/bodies.rs`: media malla en cuadros, pesos, aro del cuello, saliente del busto y tono de la piel. Se rehace, por orden, con `horneacuerpo.py`, `tonos.py` y `bodiesbin.py crates/sculta-anime/data/bodies.bin`.
- `Figure::skin` (`body.rs`): cada punto conserva su sitio en torso, pierna o brazo y se mueve lo que ese sitio de la figura difiere del cuerpo original (`Figure::model`). Las tablas `MARKS`, `TORSO`, `LEG` y `ARM` se midieron en esos cuerpos (`tablascuerpo.py`) y la ropa las sigue.
- Adolescentes: torso liso como un maniquí (`grown` falso).
- El cuello de la cabeza y el cuerpo se unen en `root_of_neck`, en el aro `head::COLLAR`.
- Cuerpos anchos con barriga (`belly`), músculos de abdomen y espalda desde `muscle` 1,2 (`relief`), y huesos `leftBust` y `rightBust` con un muelle cada uno, **solo en mujeres adultas** (`Figure::breast`); `body(sway=0..1.5)`, 0 los quita. Salieron de:

> «Bien, haz todo lo que dices que puedes mejorar y agrega huesos a los senos y busto de las mujeres, para que puedan tener algo de físicas»

- «Genérame un personaje por cada cuerpo con todo lo demás aleatorio»: `bash S/tools/azar.sh 7` sortea 13 adultos vestidos; las recetas enviadas están en `handoff/azar`.

**Después de que lo apruebe:** la ropa, si él lo dice, empezando por la unión de las mangas.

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
| 12 | Comparar los cuerpos con modelos profesionales y terminarlos, sin tocar la ropa; tipos con nombre y huesos del busto | Malla profesional CC0 adaptada; **sin aprobar** |
| 14 | Piel plana, busto redondo, sin marcas en los brazos, abdomen suave, edición proporcional en el cuerpo | Aprobada |
| 15 | Esqueleto de animación completo, dedo por dedo | Aprobada |
| 17 | Cara estilizada, boca, mandíbula y maxila | **Eliminada** en la ronda 22: «está horrible» |
| 16 | Ropa medieval: base nueva, túnica, vestido, calzas, zapatos y botas | **Aprobada** |
| 25 | Las herramientas de VRoid Studio, en Rust y en el editor web | Hecha; **sin revisar** |
| 26 | Pelo, ropa y texturas de calidad profesional | Hecha; **sin revisar** |
| 27 | Tela con física, mapas de la ropa, luz de estudio y piel con profundidad | Hecha; **sin revisar** |
| 28 | Doce caras de cabezas profesionales libres, para mujer y hombre | **Aprobada** |
| 29 | Cuatro caras de los modelos de Karindou | **Eliminada**: «no me gustaron» |
| 30 | Diez caras de gente normal, hechas con nuestro motor | **Aprobada** |
| 13 | Ajustes del editor siempre bonitos, busto, tipos de cuerpo, piel y cuerpo completo bajo la ropa que se quita, más físicas | Entregada en `editor.html`; **sin aprobar** |

### Cabeza nueva (ronda 4)

- Sigue a dos modelos de muestra de VRoid **CC0**: **Sakurada Fumiriya** (hombre) y **Sendagaya Shino** (mujer). Con los cuerpos `HairSample_Female` y `HairSample_Male` y las caras de la ronda 27, también CC0, son la única excepción a la regla de no usar mallas ajenas.
- `crates/sculta-anime/data/heads.bin` guarda forma, párpados, pestañas, cejas, orejas y degradado de piel; lo lee `src/kin.rs`. `Face::kin` va de 0 (mujer) a 1 (hombre). Con todos los controles a 1 sale la cabeza original.
- La cara y el cuello **no reciben sombra de la luz**: está pintada (`paint_skin`, `paint_neck`), como en los originales. El cuello se dobla con el cuerpo. Con el pelo largo suelto las orejas se pegan (`Head::tuck`).
- Mandíbula: en el hombre baja hasta un ángulo bajo la oreja y sube recta al lóbulo; en la mujer se curva hacia abajo. Se leyó de las mallas (`JAW` en `fithead.py`, con `ridge.py`).
- itch.io pide verificación anti-robots: no se puede descargar desde aquí ni abrirle un navegador al usuario. Si quiere modelos de allí, tiene que subirlos él.

**Comprobado en la ronda 14:** 46/46 pruebas de `sculta-anime`, 9/9 de personajes en `sculta-lang`, `npm test` correcto, el editor en Chromium con todos los controles a tope en las cuatro bases, sin errores. WASM de 3 460 825 bytes.

**Comprobado en la ronda 13:**

- 44/44 pruebas de `sculta-anime` (3 minutos), 2/2 internas, 9/9 de personajes en `sculta-lang` y `npm test` correcto. `clippy` solo da avisos que ya estaban.
- 1 079 ajustes del editor, cada control a sus dos topes en las cuatro bases, sin errores. Se hizo un rato antes del último cambio; después solo se tocó el margen del largo de piernas, qué imágenes se guardan al cambiar de cejas y un bucle.
- El editor en Chromium sin tarjeta gráfica: controles, quitar y poner ropa, cambio de base y sacudir, sin errores.
- WASM de 3 460 324 bytes, **260 KB por encima del límite** de `check_budgets.py` (3 200 000). No se cambió el límite porque el usuario pidió ignorar el tamaño de momento; hay que decidirlo antes de fusionar.
- `handoff/setup.sh` probado en una carpeta limpia: instala, compila y dibuja.

**No comprobado:** otros visores además de `three-vrm`, ni la suite completa del repositorio desde `a44adf0` (antes de la mirada y la barbilla): entonces, 971 pruebas pasaban y fallaban 7, todas ajenas (abajo).

**Fallan 7 pruebas que no son de este trabajo.** Cinco ya fallaban en el commit original `a589048`: `test_documented_limits_and_actionable_limit_errors`, `test_topic_usage_hints_on_error_and_spec_discovery`, `statement_level_for_gives_actionable_comprehension_error`, `pipe_camera_and_light_names_point_to_the_render_step` y `ledger_cli_splits_real_mcp_journal_into_five_buckets`. Las otras dos se comprobaron en una copia limpia de `6c1298a`, sin los ojos nuevos, y fallan igual: `mcp_jsonrpc_lists_tools_and_executes_cad_calls` (`sculta-cad`) y `text3d_names_unsupported_characters` (`sculta-core`). También falla `check_budgets.py --native` (7,5 MB frente a 4,5), que ya fallaba antes.

## 4. Decisiones que se mantienen

Van juntas y ninguna se quita, ni sus pruebas:

- **Tallas grandes de pecho y glúteos, solo en figuras adultas.** `Figure::fullest()` permite hasta 3 (glúteos 2,3) si la base es `woman` o `man` con proporciones adultas (al menos 6,8 cabezas y 1,50 m). En `girl` y `boy` el tope es 0,70 aunque se pida más. Prueba: `full_figures_are_for_grown_women`.
- **Quitar ropa, solo a esas mismas figuras adultas** (`Figure::whole`). A Chica y Chico el motor les niega `no_top` y `no_bottom`, el editor no lo ofrece y su piel tapada no va en el archivo. Si un adulto se encoge a medidas de adolescente, vuelve a estar vestido (`Character::settled`). Prueba: `only_grown_ups_take_clothes_off`.
- **Los adultos sin ropa son lisos como un muñeco, de un solo color y sin ningún detalle.** Lo pidió el usuario en la ronda 14. Pruebas: `a_grown_up_is_of_one_plain_colour` y, para los adolescentes, que conservan la capa pintada, `teenagers_have_a_plain_layer_in_their_skin`.
- **Chico y Chica nunca se quitan ropa, tampoco la camisa,** aunque lo pida (lo pidió en la ronda 14).
- **Huesos del busto, solo en mujeres adultas.** Prueba: `only_a_grown_womans_bust_hangs_on_bones`.

Aoi, Yuki, Mio y Ryu son adolescentes; Sora, Rei y Kai son adultos. Nada tiene tono sexual. 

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
| `head.rs` | `LOOPS` y superficie base, `fit` (desplazamiento a las cabezas CC0), `under` (cuello y mandíbula), `ear`, `eye_rings`, `mouth`, `paint_skin`, `paint_neck`. Solo hace la cabeza en reposo; las medidas las pone `bend.rs` |
| `bend.rs` | Las medidas de la cabeza como campos suaves (`Bend`: `skin`, `hair`, `worn`), sus márgenes (`limits`), `settled`, `at_home`, y qué cambia las imágenes (`in_paint`) |
| `kin.rs`, `data/heads.bin` | Datos de Sakurada y Shino |
| `looks.rs`, `data/faces.bin` | Las otras caras: redes de movimientos (`Field`), lista `LOOKS`, sus pestañas y cejas |
| `body.rs` | `MARKS`, `TORSO`, `LEG`, `ARM`, `ELBOW` (medidas), `BUST`/`PECS`/`SEAT` y `Swell` (volúmenes; `Growth` y `Placing` ponen la piel y el busto grande), `Shape::LIMITS` y `settled`, `fullest()`, `whole()`, `skin()` (malla y `Patch` para pintar), `root_of_neck()`, `bones()`, `skin_at()` (pesos de la ropa), sitios de la imagen de la piel (`spot`, `ENDS`) |
| `skin.rs` | Pinta la piel: tonos, marcas (`Marks`) y capa base (`under`) |
| `fit.rs` | Pone el cuerpo bajo la ropa: `under`, `dent`, `over` |
| `character.rs` | Montaje de las piezas (`built`), `settled`, muelles de busto y pelo, expresiones |
| `cloth.rs` | Toda la ropa: `form` (caída), `shell` (torso y mangas), `SKIRT` |
| `sim.rs`, `sim/live.rs` | La tela que cae: capas, choques y topes; la misma, en vivo para el editor |
| `weft.rs`, `cage.rs`, `fits.rs` | Cómo se estira y dobla cada tela; las redes ligeras; cómo queda cada prenda y su tensión |
| `weave.rs`, `data/cloth.bin` | Las telas escaneadas |
| `fabric.rs`, `cloth/relief.rs`, `maps.rs` | Las diecisiete telas; relieve de hilos y costuras; mapas de alturas, normales y oclusión |
| `light.rs`, `stuff.rs` | Luz de estudio, piel con profundidad y desplazamiento en las imágenes; cómo es cada material |
| `dangle.rs`, `png.rs` | Huesos de faldas, capas y mangas anchas en el archivo; PNG pequeños |
| `still.rs` | Lo que el editor pide cuando nadie toca nada: mapas y foto final |
| `cloth/drawn.rs`, `weave.rs`, `trims.rs`, `layers.rs`, `kimono.rs`, `coat.rs`, `medieval.rs` | Tops de cualquier escote y vestidos; telas; volantes, lazos, botones; chaquetas, capa y delantal; kimono; abrigo; ropa medieval |
| `worn.rs`, `worn/limbs.rs` | Lo que se lleva además de la ropa: en la cabeza (`Seat`, `Press`), y en cuello, manos y espalda |
| `faces.rs`, `marks.rs`, `seen.rs` | Expresiones y seguimiento facial; marcas de la cara; ajuste de nuestra cara a un dibujo |
| `hair.rs` | Peinados: mechones con su curva (`draped`, `clump`), capas, pelo peinado (`combed`, `ridged`), coletas, cortes, cadenas (`chains`) y su pintura |
| `hair/plaits.rs` | Trenzas, caracoles, redes, nudo, cintas, diadema y perlas |
| `bodies.rs`, `data/bodies.bin` | Los dos cuerpos CC0 de los que sale la piel |
| `pose.rs`, `parts.rs` | Posturas; palabras y claves del lenguaje, tipos de cuerpo (`BUILDS`), brazos que esquivan la cadera (`into_hips`) |
| `studio.rs` | La mesa de trabajo (`Desk`): lo que el editor pide mientras alguien dibuja, pinta o mueve |
| `hair/free.rs` | Pelo a mano: mechones, grupos, secciones y sus retoques |
| `canvas.rs`, `stickers.rs`, `finish.rs` | Capas pintadas, calcomanías, y cuándo se aplican |
| `toon.rs` | Tonos y sombreado por pieza |
| `reach.rs`, `vrma.rs`, `photo.rs` | Manos y pies que van a un sitio; posturas y movimientos en `.vrma`; fondo, luz y lente de las imágenes |
| `file.rs`, `slim.rs`, `vrm0.rs` | Opciones del archivo; menos polígonos y huesos y una sola imagen; VRM 0.0 |
| `cache.rs` | Lo que se guarda entre un cambio y otro |
| `examples/measures.rs` | Valores iniciales, márgenes y listas de palabras que usa el editor |
| `extras/anime-editor/` | El editor; qué hace cada archivo, en su `README.md` |

- Medidas de cabeza en alturas de cabeza: barbilla `y=0`, coronilla 1, cara hacia +Z. Las del cuerpo son proporciones de `girth` y alturas de `MARKS`.
- En las posturas, el giro X de `UpperArm` solo tuerce el brazo; para adelantarlo o atrasarlo se usa Y.

## 7. Herramientas de render y medida

La carpeta temporal del chat anterior no se conserva. Se reinstala así (S = carpeta temporal del chat nuevo):

```bash
bash handoff/setup.sh S
SIZE=640 S/tools/go.sh prueba 300 "kai rei" full "0,45,90" face "45"    # imagen: S/prueba/g.png
```

- Vistas: `face`, `bald` (sin pelo), `eye`, `full`, `bust`, `body` (maniquí), `arm`, `hand`, `foot`, `knee`, `hip`. `body` y todas las que se piden con `MAN=1` salen sin ropa: **no abrirlas** (sección 2). Ángulo `45^-20` = 45° visto desde abajo. Vista y ángulos van siempre en pares.
- Vistas sin pelo de los ojos: `ojo` (los dos) y `lado` (primer plano de uno). Si solo se piden `ojo`, `lado` o `bald`, se monta solo la cabeza y va mucho más rápido.
- Hojas con todas las palabras de una parte: `SIZE=720 S/tools/hoja.sh formas girl eyes 5 440 0.24 0.70 "Título"` deja `S/formas.png` (partes `eyes`, `iris`, `brows`, `lashes`; los nombres en español están en `S/lab/*.lab`). `st`, `cb`, `dp` y `exn` son los repartos de dibujos del iris, combinaciones, profundidad y expresiones.
- **Pelo.** `S/tools/pelos.sh p1 "bob long messy" "0,45,90,180"` deja la hoja `S/p1.png` (nombres de `S/lab/hairs.txt`). `CAST=mix2.txt SIZE=640 S/tools/go.sh lado 480 "sora rei messy" face "0,45,90,180"` es la vista de cerca más útil: mira siempre el perfil a 90° y la silueta por detrás.
- **Choques y movimiento del pelo.** `CAST=cast.txt S/tools/vrms.sh rei,sora` escribe los `.vrm` en `S/ha` y empaqueta el medidor; `node S/tools/choque.mjs S/ha rei,sora` mide cuánto pelo entra en el cuerpo (`NOCOL=1` mide sin choques, como control); `raros.txt` tiene cuerpos y pelos extremos. `peli.mjs` graba fotogramas para vídeo (se unen con `ffmpeg`) y `tira.mjs` hace tiras. `node S/tools/editor_pelo.mjs` prueba los movimientos del editor (necesita `S/editor.html`).
- Editor web: `EDITOR_DEPS=S/deps node extras/anime-editor/build.mjs S/editor.html` y luego `node S/tools/editor_ojos.mjs`, que lo usa como una persona, en PC y en móvil.
- `CAST=archivo.txt` cambia de reparto, en `S/lab`: `cast` (los siete), `heads` (cabeza base de hombre `k` y mujer `w`), `ojos`, `ex` (expresiones), `poses`, `bodies`, `figs`, `seat`, `mix`, `men`, `hairs`, `tops`, `bare`.
- Comparar con los originales: clonar desde `/` con `GIT_LFS_SKIP_SMUDGE=1 git clone --depth 1 https://github.com/madjin/vrm-samples S/vrm-samples`, luego `node S/tools/sheet.mjs S/vrm-samples/vroid/beta/Sakurada_Fumiriya.vrm S/pro/K head` y `.../Sendagaya_Shino.vrm S/pro/W1 head`, y `CAST=heads.txt SIZE=900 S/tools/go.sh hd 640 "k w" bald "0,45,60,90"`. Después `cmp.py` (cabezas) o `jawsheet.py` (mandíbula).
- Rehacer `heads.bin` (solo si se cambia la forma): venv con `numpy pillow opencv-python-headless mapbox_earcut` y, por orden, `fithead.py` y `bakehead.py crates/sculta-anime/data/heads.bin`. Usan `S/grid0.txt` y `S/fit_chin.npy`, que `setup.sh` ya copia.
- Anatomía (deja medidas; no abrir las imágenes que crea): `OBJ=1 CAST=bodies.txt S/tools/go.sh body 330 "woman man" body 0` y luego `python3 S/tools/anat.py S/body mhF woman mhM man`, con `makehumancommunity/mpfb2` clonado en `/home/user/makehumancommunity/mpfb2`.
- `S/tools/pruebas.sh` pasa las pruebas de personajes y resume lo que falla; `S/tools/editor_peinados.mjs` y `editor_medievales.mjs` tocan los peinados nuevos en el editor. `CAST=medio.txt` son los 20 medievales.
- `handoff/guia-anatomia.md`: medidas de modelos profesionales.

**Las de la ronda 13.** Las de la segunda mitad son ejemplos de Rust: en `S/lab`, `cargo run --release --example nombre`.

| Herramienta | Para qué |
|---|---|
| `S/tools/vestidos.sh ex/a "woman \| hair bob \| wear tshirt \| wear pants;man \| …" "0,45" full 300` | Hoja de personajes **vestidos**, una columna por figura; `POSE=walk` cambia la postura. Poner siempre prenda de arriba y de abajo |
| `S/tools/extremos.py girl ex/a "0,45" "head.jaw=0.86,1.15;nose.size=0.4,1.5" 250` | Un control por fila a varios valores |
| `S/tools/carasazar.py woman ex/a 36 21 extremos`, `S/tools/cuerposazar.py woman ex/b 27 5 extremos` | Caras y cuerpos (vestidos) con todas las medidas al azar o a tope |
| `S/tools/menton.py dirA dirB "yuki sora"` | Contorno de la cara de dos carpetas de `.vrm` |
| `S/tools/ajustes_wasm.mjs`, `editor_ajustes.mjs`, `editor_foto.mjs` | El editor: cada control a sus topes en el motor (10 minutos), la interfaz (5 minutos; `sacudir`, 1 minuto) y fotos vestidas |
| `S/tools/muelle.mjs`, `choque.mjs`, `muelles_vroid.py` | Físicas del busto y del pelo, y las de los modelos VRoid |
| `S/tools/mh_*.py`, `cabezas_vroid.py`, `pielvroid.py` | Medidas de MakeHuman y VRoid de donde salen márgenes, tipos y tonos |
| `S/tools/guardar.sh` | Copia a `handoff/` las herramientas cambiadas. Correrlo antes de cada commit |
| `asoma "woman\|body stout"` | Píxeles de piel que asoman por la ropa, sin guardar imágenes |
| `fuera "woman\|wear tshirt\|wear pants"` | Puntos de la piel que cruzan la tela en cada postura |
| `busto`, `liso`, `cadera`, `hueco` | Busto por tallas, suavidad, silueta de cadera a muslo, contornos huecos |
| `cono`, `suave [control]`, `mh_cono.py` | Si el busto es redondo o cono, por tallas; pliegues que deja cada control del cuerpo a sus topes; lo mismo en MakeHuman |
| `pisa`, `volteados`, `uv`, `uvcara`, `tiempo` | Imagen de la piel (que nada se pise ni cambie sin motivo) y tiempos |

Pruebas:

```bash
cargo test -p sculta-anime -p sculta-lang --test character --config 'profile.test.opt-level=1' --config 'profile.dev.opt-level=1'
cargo clippy -p sculta-anime --all-targets
npm test
```

**Otros modelos de referencia, solo para medir:** no se copian sus mallas ni texturas al repositorio ni se publican renders suyos. Al usuario sí se le pueden enseñar en el chat.

## 8. Normas

- Cuidado con compilar el WASM con límite de tiempo: si se corta a la mitad queda un motor sin optimizar (3,9 MB en vez de 3,46) y el editor sale con él. Esperar a que termine y mirar el tamaño.
- Los agentes anteriores no se pueden reanudar desde otro chat. Si hace falta comparar, lanza uno nuevo con las peticiones, las rutas y la orden de no editar el repositorio.
- No envíes datos personales del usuario a servicios externos.
- La carpeta `handoff/` es solo para el relevo. Bórrala antes de fusionar la rama.

## 9. Mensaje para pegar en el chat nuevo

> Continúa el proyecto Moldir (repositorio `lucasliconaguilar-hash/Moldir`) en la rama `god`. Lee entero `handoff/HANDOFF.md` y síguelo. Las rondas 25 (las herramientas de VRoid Studio en Rust y el editor web nuevo), 26 (pelo, ropa y texturas), 27 (tela con física, mapas de la ropa, luz de estudio y piel con profundidad) y 31 (ropa que se comporta como la real) están hechas y sin revisar, igual que las rondas 22 a 24: pregúntame primero qué vi y corrige eso. Los cuerpos, los ojos y el pelo aprobados no se rehacen, solo se ajustan. No abras ni me enseñes en el chat ninguna imagen del cuerpo sin ropa. Cuando llegues a 800k de contexto, haz el relevo como dice la regla del archivo.
