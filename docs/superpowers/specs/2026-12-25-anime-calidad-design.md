# Skill de personajes anime que funciona sola: diagnóstico y diseño

Encargo del 2026-12-25: investigar a fondo qué mejorar y mejorarlo, para que al mandar la skill a un
chat de Claude Code (1) genere muchos personajes al azar, estéticos y distintos, y (2) convierta la
imagen de un personaje en un modelo 3D con la misma calidad.

## Corrección importante

La primera versión de este documento partía de `main` y proponía rehacer cara, ojos, pelo y cuerpo. Era
un error: ese trabajo ya estaba hecho y aprobado en `claude/quirky-mccarthy-d877xv` y
`claude/serene-lamport-epbfnw`. **Nada de eso se rehace.** Este documento cuenta lo que faltaba de verdad.

## Qué faltaba

| Hallazgo | Cómo se comprobó | Qué se hizo |
|---|---|---|
| **La skill no funcionaba en un chat nuevo**: era solo texto, y el paquete público de npm (`sculta-3d` 0.5.1) no conoce `character()` | Instalado y ejecutado: `unknown function 'character'` | La skill lleva su motor (WASM) y un comando de Node |
| El trabajo aprobado estaba repartido en dos ramas | `git log` de ambas | Unidas; 66 + 9 pruebas |
| El sorteo de personajes era una herramienta interna, y sus colores y prendas chocaban | Lámina de las 13 recetas de `handoff/azar` | `draw.mjs`: carácter, paleta pensada y conjunto coherente |
| El paso de imagen a modelo dependía de medir a ojo | No había medidas ni comparación | `picture.py`: regla, colores exactos y comparación superpuesta |
| Sin un programa 3D no se podía ver el modelo | Un `.vrm` no se abre en un teléfono | `anime page`: una página que gira, camina y gesticula sin internet |
| En la blusa marinera asomaban jirones junto al cuello | Igual en las dos ramas | La blusa se mete debajo del cuello, sin abrir la tela |

## Enfoques considerados para la entrega

| Enfoque | A favor | En contra |
|---|---|---|
| **Motor dentro de la skill (elegido)** | Sin red, claves ni instalación; 1,9 MB en zip | Hay que volver a empaquetar al cambiar el motor |
| Publicar en npm y descargar | Siempre al día | El repositorio es privado; en un chat puede no haber red |
| Servicio de imagen a 3D | Parecido directo | Pago, clave y red; sin partes ni esqueleto limpio |

## Decisiones

- El cuerpo sale siempre de una base aprobada; el pelo que no exista se calca. Son las reglas de `AGENTS.md`.
- Un personaje al azar se decide en orden: tema, persona, carácter, colores, peinado, ropa y pose. Con la
  misma semilla sale siempre lo mismo.
- En pieles oscuras de hombre la cara estilizada se rebaja a 0,35: sus luces están pensadas para piel clara y
  salen como manchas blancas. Es un apaño del sorteo; el motor no se ha tocado.
- Las figuras de una lámina comparten escala, así que se comparan las estaturas.

## Límites conocidos

- El pelo calcado necesita la cabeza de frente y no se balancea.
- No hay corte rapado muy corto, kimono, armadura ni alas: van como objetos o no van.
- `playera` tiene cuello cerrado; no hay cuello en V sin camisa debajo.
