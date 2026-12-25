# Medir choques y tirones

`page2.js` es la página de prueba; `__S__` es la carpeta de trabajo y `__R__` la del repositorio. Se empaqueta con esbuild como en `prueba.sh`.

- `ACT=shy|dance node mide.mjs figura.vrm 0.25`: cuánto entra cada parte en otra, con y sin colisiones.
- `ACT=… SOLID=0|1 node jump.mjs`: el cambio de velocidad más brusco de manos, codos y pies entre dos cuadros, en mm.
- `node shoot2.mjs figura.vrm carpeta desde hasta fps ancho alto escala lado altura`: fotos seguidas. Solo figuras vestidas.
