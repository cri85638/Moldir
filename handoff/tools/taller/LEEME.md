# Pruebas del editor de la ronda 25

`bash handoff/setup.sh S` las deja en `S/tools/taller`, con las rutas puestas. Todas escriben en `S/e`.

1. `pagina.sh` compila el motor deprisa y monta la página de prueba (`S/e/editor.html`). `pagina.sh solo` la monta sin compilar.
`todas.sh` pasa las principales sobre la página que haya.

2. Las pruebas usan esa página como una persona, en Chromium:

| Prueba | Qué toca |
|---|---|
| `node pages.mjs` | abre las 35 páginas de las nueve áreas y saca una captura de cada una |
| `node pelo.mjs` | dibuja, retoca, arrastra puntos y deshace mechones |
| `node pinta.mjs` | pincel, calcomanía, borrador y vista plana sobre la ropa |
| `node foto.mjs` | postura con agarres, estudio, viento, foto, `.vrma`, `.vrm`, clóset y proyecto |
| `node plano.mjs` | la pieza extendida con dos dedos, y cada cambio de capas contra la receta |
| `node archivos.mjs` | baja seis clases de archivo y los abre en una página aparte con three-vrm |
| `node mal.mjs` | archivos rotos, proyectos ajenos, un motor que se detiene |
| `node antes.mjs` | lo que ya hacía el editor anterior: huesos, dedos, tela, colisiones, quitar y poner ropa (en números), sacudir |
| `node fino.mjs` | el acabado «Pelo fino» |
| `node movil.mjs` | lo mismo con los dedos, en un teléfono |
| `node todo.mjs` | un personaje con algo de todo; deja la receta (`S/e/todo.sculta`) y el `.vrm` |
| `node resto.mjs` | video, abrir un movimiento, un proyecto del editor viejo, ropa del clóset en otra base, gestos |
| `node asoma.mjs woman 0,3` | piel que se ve a través de la ropa, en cada vista de la página. Solo números, sin imágenes |
| `node playa.mjs` | las piezas que vinieron con Caro: a quién se ofrecen, qué hacen, y que Chica y Chico siguen vestidos. Solo números |
| `node traje.mjs`, `node huecos.mjs [ropa]` | piel que asoma por el traje de baño en movimiento; piel que falta en los bordes. Solo números |
| `python compara.py a.vrm b.vrm` | si dos archivos llevan las mismas imágenes y los mismos números (salvo redondeo) |
| `python comp.py` | hojas de antes y ahora, con las fotos de `e/cal/antes` y `e/cal/ahora` |
| `node mirar.mjs salida.png` | una foto de la página real con un personaje vestido |
| `node borrador.mjs` | al arrastrar un control la ropa se pinta a media resolución y al soltar, entera |
| `z.sh hoja columnas "personaje vista"…`, `pelo.sh hoja personajes…` | hojas de primeros planos de personajes vestidos |
| `node ver.mjs prefijo a.vrm…`, `python tex.py a.vrm…` (en `ref_vrm/`) | un `.vrm` en three-vrm desde cinco lados; las texturas que lleva dentro |
| `node empuje.mjs` | pantalón y prenda de arriba en movimiento: cuál tapa a cuál |
| `node moves.mjs` | todos los movimientos en las cuatro bases, y el rubor de «Vergüenza» |
| `node mono.mjs cara girl` | toca cada control de cada página de un área y avisa si el motor se queja |
| `node nada.mjs cara girl` | mueve cada control y dice cuáles no cambian nada del personaje |
| `node cerca.mjs`, `node fotos.mjs` | primeros planos de pintura sobre mangas y tablones; capturas del editor para enseñar |
| `node separado.mjs` | un peinado separado en mechones se ve como antes de separarlo (en % de la imagen) |
| `node grosor.mjs` | grosor, raíz y punta de los mechones sacados de un peinado |
| `node caras.mjs` | las doce caras: a quién se ofrece cada una, que todas cambian la cara, y proyectos viejos |
| `node nova.mjs` | el ejemplo Nova en el editor, su receta y la imagen que da en la línea de comandos |
| `node tiempo.mjs` | cuánto tarda un cambio, del control a la pantalla |
| `node final.mjs [bust\|falda\|cara]` | la página con su luz nueva y la «Foto final» del motor, con un personaje vestido, y cuánto tarda |
| `node paso.mjs pagina.html salida.png caminar` | la ropa de la página en movimiento a 60 cuadros por segundo de verdad (reloj propio), en una tira de seis. Úsala siempre en vez de mirar la página en marcha: sin tarjeta gráfica el navegador de pruebas va a saltos y la tela parece rota |
| `node borde.mjs`, `node falda.mjs pagina.html salida.png` | primer plano de la cintura; una página contra otra |
| `node visor.mjs archivo.html salida.png [2] [x,y,ancho,alto]` | la página que hace la skill con `anime page`, con un personaje vestido |
| `node ventana.mjs fotos camara salida.png` | una captura del editor en el área y la página que se pidan |
| `node anda.mjs salida.png a.vrm…` | un `.vrm` caminando en three-vrm y cuántos puntos de la pierna asoman por la falda |

3. Del motor:

| Prueba | Para qué |
|---|---|
| `iguales.sh vrm COMMIT`, `iguales.sh png COMMIT` | 25 personajes: ¿salen idénticos a los de otro commit? |
| `una.sh crate archivo nombre…` | unas pocas pruebas de Rust, deprisa |
| `node donde.mjs S/e/engine.wasm` | en qué punto de la imagen de cada prenda caen pecho, espalda, manga y falda |
| `python3 dif.py a.vrm b.vrm`, `python3 formas.py a.vrm b.vrm …` | en qué se distinguen dos archivos; qué gestos cambian |
| `node sirven.mjs S/e/engine.wasm lashes girl` | qué medidas de una pieza no hacen nada, estilo por estilo |
| `python3 guia.py` | corre cada llamada escrita en las guías |
| `node desk.mjs S/e/engine.wasm`, `node perfil.mjs S/e/engine.wasm ojos` | tiempos del motor en WebAssembly (con `--cpu-prof` y `perfil.py`, en qué se van) |
| `bash pagina.sh [solo]` | el motor para el navegador compilado deprisa y la página de prueba en `S/e/editor.html` |
| `node viva.mjs S/e/editor.html carpeta` | la tela del motor en la página: respuestas por segundo, movimiento, trama y tensión |
| `node ritmo.mjs S/e/engine.wasm` | milisegundos por instante de tela en vivo |
| `node reloj.mjs S/e/engine.wasm receta.sculta figura\|cara\|cuatro\|archivo` | segundos de cada cosa que hace la skill; con `--cpu-prof` y `S/tools/prof.mjs` o `incl.mjs`, en qué función se van |
| `bash S/tools/entrega.sh carpeta`, `capa.sh`, `kimono.sh`, `pretina.sh` | hojas de personajes vestidos para revisar telas, faldas, capas con forro de otro color, mangas anchas y camisas por dentro |

`guardar.sh` devuelve los cambios de esta carpeta al repositorio.

Los archivos de la página y de la línea de comandos se distinguen en los últimos dígitos (hasta 1e-15): la aritmética de WebAssembly no es la del procesador. Las imágenes salen iguales.
