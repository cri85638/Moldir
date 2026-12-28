# Comparación con anime-body

[`aigamedev916/anime-body`](https://github.com/aigamedev916/anime-body) 0.1.0 genera en Rust el cuerpo y la cara de una mujer anime a partir de medidas. Pedido del dueño: «Compara lo que llevamos con este repo», y después hacerlo completo desde su computadora.

Aquí se midió **sin ejecutar su programa**: `medir.py` lee su `body_gen.bin` como datos. Falta lo que solo se sabe ejecutándolo (abajo).

## Herramientas

```bash
node preparar.mjs CARPETA                    # baja y verifica sus archivos, hace nuestros .vrm (Node 20+)
python medir.py CARPETA todo                 # todas las medidas, solo números (Python con numpy)
python medir.py CARPETA cintas uno.glb       # contornos de archivos .glb guardados con anime-body
node caras.mjs DEPS SALIDA.png [--gestos] suyo.vrm nuestro.vrm
```

`CARPETA` va fuera del repositorio. Lo que necesita `DEPS` está al principio de `caras.mjs`. `caras.mjs` solo dibuja la cabeza: el cuerpo no está en su lista y no sale nunca.

El lector de `.glb` de `medir.py` se probó con un archivo hecho a mano con el mismo formato, y `caras.mjs` solo con archivos nuestros. Ninguno se ha probado con un archivo guardado por anime-body.

## Resultados

| | anime-body | Nosotros |
|---|---|---|
| Bases | 1 mujer | chica, chico, mujer, hombre |
| Pelo, ropa, muelles | no | sí |
| Expresiones | 14 | 23 y 52 de seguimiento facial |
| Triángulos: cabeza / cuerpo | 14 678 / 53 504 (malla de 70k) | 3 642 / 9 100 |
| Huesos de torsión por brazo | 18 | 1 |
| Grosor que queda al torcer 90° la mano | 88 % | 83 % |
| … el antebrazo 80° | 99 % | 79 % |
| … el brazo 90° (hombro) | **90 %** | **58 %** |
| Piel del hombro aplastada en nuestro baile: media / peor | 2,4 % / 5,0 % | 6,9 % / 21,3 % |
| Codos y rodillas | parecidos | parecidos |

- En `dance.json` el brazo se tuerce más de 45° en el 49 % (izquierdo) y el 41 % (derecho) de los cuadros.
- **Arreglo probado solo en memoria:** 3 huesos por brazo que deshacen el giro (`arreglo`). El hombro pasa de 58 % a 86 % de grosor, y lo aplastado, de 21,3 % a 10,8 % en el peor momento. Más huesos casi no mejoran. En reposo el cuerpo no cambia. **No está hecho: el esqueleto está aprobado y falta el sí del dueño.**
- **Medidas:** `waist=0.92` da un 5,7 % menos de cintura, no un 8 %. `hips` mueve también el muslo. Ellos ajustan hasta dar el centímetro exacto (`body_gen/src/solve.rs`).
- **Contorno:** en orejas, cráneo y mandíbula se nos notan esquinas de cerca. La cabeza está aprobada: solo si el dueño lo pide.

Visto de paso, en lo nuestro: `hair("bare")` deja ver piel a través del casquete por los lados y por detrás; las imágenes de los suéteres de Aoi y Rei pesan 12 MB cada una y sus `.vrm`, casi 20.

## Licencias

- Su código es Apache 2.0 y se puede reutilizar aquí con su aviso.
- `body_gen.bin` y los modelos que salen de él, no: sus condiciones prohíben repartirlos o venderlos como modelo 3D, también con pelo y ropa añadidos. **Nada de eso entra en el repositorio.**
- Una imagen publicada de su modelo lleva `3D model: anime-body (Model Data Terms 1.0)` y su dirección.

## Falta: hay que ejecutar su programa

No hace falta Rust. `body_convert.wasm` ya viene compilado, y `web/library.js` se puede importar desde Node: `open(bytes del wasm)`, `load(bytes de body_gen.bin)` y `save(valores, 70000, null, true)` para `.glb`, o `save(valores, 70000, {name, author}, true)` para `.vrm`.

1. **Centímetros.** Un `.glb` por valor y `medir.py CARPETA cintas`. Sin tocar nada más valen: `height_cm` 150 y 175, `waist_cm` 46 y 56, `hip_cm` 74 y 86, `thigh_cm` 42 y 49, `bust_cm` 62 y 76, `calf_cm` 27 y 32. Mirar también si se mueven las que no se pidieron.
2. **Caras.** `caras.mjs` con su `.vrm` estándar y los nuestros, en reposo y con `--gestos`; y sus medidas de la cara a los dos topes.
3. **Página.** Su `web/` frente a nuestro editor (`extras/anime-editor`): qué controles tiene cada una, cuánto tarda en abrir y en responder, y cuadros por segundo con una tarjeta gráfica de verdad.
4. **Archivos.** Tamaño, tiempo, validador oficial de glTF y si abren en Blender, Unity u otro programa que ya esté instalado. Los nuestros nunca se han probado fuera de `three-vrm`.
5. **Posturas.** Caminar, sentarse y cuclillas, en números.
