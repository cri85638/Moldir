# Las herramientas de VRoid Studio, en Rust — diseño

Encargo del 2026-12-27: «Crea una nueva rama y copia todas las herramientas de Vroid en rust».

- **Interfaz elegida por el dueño:** el editor web, con todo el cálculo en Rust compilado a WebAssembly.
- **Base:** `claude/laughing-clarke-5csyn1` (`92379ea`), la rama más avanzada. Trabajo en `claude/zen-darwin-hyude6`.
- **Tamaño del motor:** «Ignora el tamaño de momento».

## Qué tiene VRoid y qué falta aquí

Inventario sacado de la ayuda oficial y las notas de versión (hasta la 2.16), a través del buscador: la red de
esta sesión no deja abrir `vroid.pixiv.help` ni `vroid.com`.

| Área | Ya está en esta rama | Falta: es lo que se construye |
|---|---|---|
| Cara | 41 formas de ojos, 40 iris, 18 pestañas, 29 cejas, labios, marcas, un iris por lado | Botones en el editor para marcas, labios y orejas de elfo |
| Pelo | 38 peinados, mechones desde un dibujo, tintes, física con choques | **Editor de pelo**: pincel sobre la cabeza, retocar, puntos de control, suavizar, voltear, duplicar, grupos procedurales, sección, torsión, color por mechón, pasar un peinado a mechones editables, rebote por zona |
| Cuerpo | 19 medidas, tipos, esqueleto dedo por dedo | Nada: está aprobado y no se toca |
| Ropa | 20 prendas, capas, telas, adornos | Botones en el editor para todas; máscara de piel |
| Accesorios | 15 clases, 43 tipos | Mover, girar, escalar y elegir hueso; cargar un `.glb` propio |
| Look | Valores fijos | **Look**: contorno, sombra, suavidad, luz de borde, brillo propio, calibración de color |
| Texturas | Nada editable a mano | **Editor de texturas**: capas, pincel, borrador, bote, difuminar, stickers, espejo, bloqueo de alfa, modos de fusión, guía UV, pintar en 3D o en plano, importar y exportar |
| Expresiones | 23 con nombre y 52 de seguimiento | **Editor de expresiones**: cambiar cada una y crear propias |
| Fotos | 9 posturas, 9 formas de mano, giro de huesos | **Estudio**: arrastrar manos y pies, mezclar expresiones, mirada, luz, fondo, viento, resplandor, foto, vídeo, posturas guardadas, `.vrma` |
| Exportar | VRM 1.0 | VRM 0.0, reducir polígonos, materiales y huesos, tamaño de textura, autoría y licencia, miniatura, cuentas del modelo |
| Archivo | Guardado automático | Deshacer y rehacer, proyecto, piezas sueltas y clóset, atajos |

## Fuera de alcance

- Modelos, texturas, preajustes y código de VRoid: son de pixiv. Las herramientas son equivalentes, con diseños propios.
- Formatos cerrados (`.vroid`, `.vroidcustomitem`, XWear, XAvatar), subir a VRoid Hub, tienda BOOTH.
- Seguimiento con cámara: es de VRoid Hub, no de VRoid Studio. El `.vrm` ya lleva las 52 expresiones que usa.

## Restricciones

- Reglas del dueño: cuerpos, cabezas, ojos y pelo aprobados no cambian; una sola cara; Chica y Chico siempre
  vestidos; ninguna imagen del cuerpo sin ropa en el chat.
- Quien no use las herramientas nuevas obtiene el mismo archivo de antes, byte a byte. Hay una excepción a propósito: el párpado de abajo, que estaba declarado y nunca se movía, sube ahora en `smile`, `laugh`, `grin`, `smug` y en cuatro gestos del seguimiento facial.
- Rust sin dependencias nuevas; 4 herramientas MCP.
- Todo cambio hecho con el ratón queda escrito en la receta, así que la IA y la línea de comandos hacen lo mismo.

## Enfoques

| Enfoque | A favor | En contra |
|---|---|---|
| **Receta más mesa de trabajo en Rust (elegido)** | Un solo origen de la verdad; la IA hereda todo; deshacer es trivial | Hay que rehacer el modelo tras cada cambio: se guarda en memoria lo que no cambió |
| Estado propio en Rust con su formato | Más rápido al editar | Dos formatos que mantener; la IA no lo aprovecha |
| Herramientas en JavaScript sobre three.js | Rápido de escribir | No es Rust; no sirve fuera de la página |

**Mesa de trabajo** (`studio.rs`): mientras el ratón se mueve, la página manda el rayo del puntero y Rust contesta con
el punto tocado, el mechón nuevo, la zona de textura repintada o los giros de los huesos. Al soltar, devuelve el
texto de la pieza para la receta. La misma función pinta en vivo y al rehacer, para que el resultado sea idéntico.

## Piezas nuevas del lenguaje

| Pieza | Para qué |
|---|---|
| `strand("free", points="x,y,z,ancho x,y,z …", section=, twist=, taper=, color=…)` | Un mechón dibujado a mano, en alturas de cabeza |
| `strands("fringe\|side\|back\|crown", count=, from=, to=, length=, uneven=, twist=, curl=…)` | Grupo procedural |
| `hair("bare")`, `hair(own=false)` | Solo el pelo base, para dibujar encima |
| `swing("all\|fringe\|sides\|back\|tails\|spikes\|strays\|still", stiff=, drag=, gravity=, limit=, bones=, fixed=, room=)` | Rebote |
| `layer("top", blend=, opacity=, locked=, hidden=)` y, después, `brush`, `erase`, `bucket`, `blur`, `sticker` | Capas de textura; los puntos van en UV, así siguen a la prenda si cambia el cuerpo |
| `tone("hair", hue=, sat=, light=, contrast=)` | Calibración de color |
| `toon("all\|skin\|hair\|clothes\|eyes", line=, ink=, shade=, soft=, rim=, glow=…)` | Look |
| `expression("happy", eyes=, mouth=, brow=…)` | Editar o crear una expresión |
| `joint("leftUpperArm", x=, y=, z=)`, `reach("hand_l", at=)` | Postura a mano |
| `photo(background=, light=, light_color=, strength=, fill=, bloom=, lens=…)` | Imagen; no cambia el archivo. El viento, solo en la página |
| `file(version=, title=, author=, license=, hair=, atlas=, bones=…)` | Exportación |
| `move=`, `turn=`, `bone=` en los accesorios; `prop(hueso, malla, at=, turn=, size=)` | Colocación |

## Editor

Nueve áreas: Cara, Pelo, Cuerpo, Ropa, Accesorios, Look, Texturas, Fotos y Archivo, con subpestañas. Lo que ya
existe (huesos, movimientos, pelo fino, tela, choques) se conserva en su área. Sirve con ratón, lápiz y dedo.

## Cómo se comprueba

- Pruebas en Rust por herramienta, y la suite actual entera sin cambios.
- Un archivo sin herramientas nuevas, idéntico al de la base.
- VRM 0.0 y 1.0 abiertos con `three-vrm`, sin errores.
- El editor usado en Chromium como lo haría una persona: dibujar un mechón, pintar una prenda, posar, exportar.
- Imágenes siempre de personajes vestidos.
