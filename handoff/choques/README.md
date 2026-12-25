# Medir choques y tirones

`page2.js` es la página de prueba; `__S__` es la carpeta de trabajo y `__R__` la del repositorio. Se empaqueta con esbuild como en `prueba.sh`.

- `ACT=shy|dance node mide.mjs figura.vrm 0.25`: cuánto entra cada parte en otra, con y sin colisiones.
- `ACT=… SOLID=0|1 node jump.mjs`: el cambio de velocidad más brusco de manos, codos y pies entre dos cuadros, en mm.
- `node shoot2.mjs figura.vrm carpeta desde hasta fps ancho alto escala lado altura`: fotos seguidas. Solo figuras vestidas.
- `node lupa.mjs t hueso lado arriba alto "js|js"`: un momento de cerca, una foto por variante. `cuatro.sh` hace varias a la vez (una línea `t hueso lado arriba alto` por foto).
- `ropa.sh salida.png figura.sculta ...`: las prendas de frente, medio perfil y espalda, con el motor solo.

- `capas.mjs`: `TOP=8 node capas.mjs figura.vrm "shy dance correr" 0.8` cuenta los puntos de cada capa que están dentro de otra, por movimiento.
- `picos.mjs`: `node picos.mjs "vera shy 15;g5 correr 3"` da el hilo que más se estira en cada prenda. Más de 10 cm es un pico a la vista.
- `donde.mjs`: `node donde.mjs figura.vrm shy "9.5 top skin"` dice en qué parte de la prenda pasa.
- `mix.sh`: ocho acercamientos de varias figuras y movimientos en una hoja.
