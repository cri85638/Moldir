# Modelado orgánico y Opus 5.6 — diseño

Aprobado en conversación el 2026-12-23.

## Para qué

Que Claude Opus 5.6 pueda crear personas y animales con Sculta, no solo piezas mecánicas.
El uso final (imprimir, juegos, ilustración) no está decidido, así que el resultado tiene que
servir para todos: malla cerrada, dedos separados, cara legible y colores por zona.

## Qué falla hoy

- `smooth_add` funde de dos en dos y vuelve a mallar la figura entera en cada paso: los
  brazos se erosionan y los lados dejan de ser iguales.
- La rejilla está limitada a 96 celdas en el eje mayor (unos 19 mm en una persona de 1,80 m)
  y `voxel_size` se recorta sin avisar.
- La guía que recibe el modelo solo enseña piezas mecánicas.
- El arnés de pruebas envía `temperature`, que Opus 5.6 rechaza, y 4096 tokens de salida, poco
  para un modelo que siempre razona.

## Objetivos

1. **Esculpir de una vez.** El cuerpo se describe con volúmenes (masas, extremidades con grosor
   variable, bloques), más tallado y pintura. Todo se funde en una sola pasada.
2. **Detalle donde hace falta.** La malla se afina sola en dedos, cara y orejas y se queda
   gruesa en el tronco. Si se recorta el detalle, se avisa.
3. **Simetría exacta** en las figuras sin pose.
4. **Bases ajustables**: persona, cuadrúpedo (perro, gato, caballo, oso), ave y pez, con
   proporciones y pose. Se les pueden sumar volúmenes propios.
5. **Acabado**: ojos, nariz, boca, orejas; pelo y ropa como volúmenes; color por zona.
6. **Opus 5.6**: guía por etapas (proporciones, formas, detalle, acabado) con revisión visual,
   primeros planos para mirar cara y manos, y pruebas al día con tareas orgánicas.

## Fuera de alcance

Fotorrealismo, poros, pelo hebra a hebra, esqueleto para animar, parecido con personas reales.
Las personas salen siempre vestidas (ropa o mono liso).

## Restricciones

- Lo mecánico sigue igual: ninguna prueba existente que hoy pasa puede fallar.
- Reglas del repo: Rust puro sin dependencias nuevas, 4 herramientas MCP, esquema MCP
  ≤ 4.200 B, WASM ≤ 3,2 MB, malla cerrada en modo estricto, 200.000 caras por pieza.
- Las figuras miran hacia -Y, con Z hacia arriba (convención de Blender y glTF).

## Enfoques

| Enfoque | A favor | En contra |
|---|---|---|
| **Campo implícito único + malla adaptativa (elegido)** | Uniones limpias, simetría, detalle local, vale para cualquier animal | Código nuevo en el núcleo |
| Subir el tope de las uniones suaves actuales | Poco código | Sigue erosionando; lento; no arregla manos ni cara |
| Partir de cuerpos escaneados | Más realista en personas | Limita los animales, licencias, engorda el programa |

## Decisiones a cargo de quien construye

Nombres de operaciones, valores anatómicos de cada base, formato de la guía y estructura interna.
