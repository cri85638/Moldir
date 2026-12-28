<p align="center">
  <img src="assets/moldir/portada.webp" alt="Moldir. Diez personajes anime en 3D de pie, ordenados por estatura frente a líneas de 50, 100, 150 y 200 centímetros" width="100%" />
</p>

# Moldir

Moldir crea personajes anime en 3D por piezas. Eliges cuerpo, ojos, pelo, ropa, postura y gesto, y sale una figura completa con esqueleto, expresiones y dibujo de anime, en un archivo `.vrm` o `.glb`.

Hay tres maneras de usarlo: un editor web en español, una receta de texto o una IA que escribe la receta por ti.

> [!NOTE]
> El proyecto está en desarrollo. Las imágenes de esta página son provisionales: son renders reales del motor de hoy y se cambiarán conforme mejore.

## Qué puedes hacer

| Quieres | Cómo |
| --- | --- |
| Hacer un personaje a mano | [El editor web](#el-editor), con el ratón, los dedos o un lápiz |
| Describirlo con palabras | [Una receta](#de-la-receta-al-personaje): una lista de piezas con sus medidas y colores |
| Partir de una foto o un dibujo | Las herramientas que miden cara, pelo y ropa en la imagen: [guía](skills/sculta-anime/references/from-picture.md) |
| Que te sorprenda | [Personajes al azar](#personajes-al-azar), con 16 temas para elegir |
| Pedírselo a una IA | La [skill de personajes](skills/sculta-anime/SKILL.md) o el servidor MCP, explicado en [`AGENTS.md`](AGENTS.md) |

## De la receta al personaje

Cada palabra con paréntesis es una pieza, y dentro van sus medidas y colores. Lo que no se nombra queda con las proporciones de la base (`"girl"`, `"boy"`, `"woman"` o `"man"`).

```python
_aoi = [
  body("petite"), head(width=1.03, chin=0.88, point=0.3, cheeks=1.05, blush=0.5), nose(size=0.8), mouth(width=1.25, y=0.3),
  eyes("idol"), iris("aqua", light="double"),
  hair("twin_tails", color="#eec05a", tips="#f29a86", ahoge=true), brows("ribbon", tilt=4, y=0.8),
  wear("sweater"), wear("skirt", color="#7a3b4a", pattern="plaid"),
  wear("socks", height="tights", color="#ffffff"), wear("hair_bow"),
]
aoi = character("girl", _aoi, pose="peace", face="happy")
```

<p align="center">
  <img src="assets/moldir/hoja.webp" alt="Aoi, el personaje de la receta, de frente, en tres cuartos, de perfil y de espaldas" width="100%" />
</p>

Está en [`examples/anime/aoi.sculta`](examples/anime/aoi.sculta), junto a [los demás ejemplos](examples/anime/README.md). Todas las piezas se explican en [`parts.md`](skills/sculta-anime/references/parts.md).

## El editor

<p align="center">
  <img src="assets/moldir/editor.webp" alt="El editor en una computadora, con la lista de peinados abierta, y en un teléfono, con las medidas de la cara" width="100%" />
</p>

Es una sola página que funciona sin servidor y sin internet. Tiene nueve áreas: cara, pelo, cuerpo, ropa, accesorios, look, texturas, fotos y archivo. Se pueden dibujar mechones a mano, pintar sobre la ropa por capas, mover cada hueso y preparar la luz de una foto. Todo se puede deshacer y todo termina escrito en la receta.

Más detalles en [la guía del editor](extras/anime-editor/README.md).

## La ropa

<p align="center">
  <img src="assets/moldir/ropa.webp" alt="El mismo vestido en seda, algodón, lana, mezclilla y cuero, cada uno con su caída, y al lado un personaje con un mapa de colores que va del azul de la tela suelta al rojo de la que aprieta" width="100%" />
</p>

La ropa cae de verdad sobre el cuerpo en la postura que le pongas. Hay diecisiete telas con su peso, su rigidez y su trama, hecha con escaneos libres de [Poly Haven](https://polyhaven.com/textures/fabric): la seda cae en muchas ondas pequeñas y el cuero casi no se dobla. Una prenda choca con la que lleva debajo, y un mapa de colores dice dónde queda floja y dónde aprieta.

## Caras y gestos

<p align="center">
  <img src="assets/moldir/gestos.webp" alt="Ocho caras con distintos ojos, peinados y tonos de piel: sonrisa, risa, enojo, guiño, alegría, sorpresa, sonrisa con dientes y timidez" width="100%" />
</p>

Cada personaje guarda 23 expresiones, con las cinco vocales para hablar, y los 52 movimientos que usan los programas de seguimiento facial. También puedes crear gestos propios.

## Personajes al azar

```bash
node skills/sculta-anime/scripts/anime.mjs random --count 6 --seed dos --out elenco
```

<p align="center">
  <img src="assets/moldir/azar.webp" alt="Seis personajes al azar de cuerpo entero y de cerca: un hada, una mujer con chaleco y falda, una chica en kimono, un chico con chaleco y corbata, una bruja y una mujer con vestido gótico" width="100%" />
</p>

Este es el resultado de ese comando. La misma semilla da siempre el mismo grupo; sin `--seed` sale uno nuevo cada vez. Con `--theme` eliges el tema: `medieval`, `kimono`, `witch`, `angel`, `street`…

## Empezar

Necesitas Rust 1.82 o posterior. Para el editor y los personajes al azar, también Node 18 o posterior.

```bash
git clone https://github.com/lucasliconaguilar-hash/Moldir.git
cd Moldir
cargo build --release
```

**Hacer un personaje:** escribe la imagen y el modelo con esqueleto.

```bash
./target/release/sculta eval --strict --size 700 --render aoi.png --out aoi.vrm examples/anime/aoi.sculta
```

**Montar el editor:** crea `editor.html`, que se abre con doble clic.

```bash
rustup target add wasm32-unknown-unknown
npm install --prefix /tmp/editor-deps three@0.170 @pixiv/three-vrm@3 esbuild
EDITOR_DEPS=/tmp/editor-deps node extras/anime-editor/build.mjs editor.html
```

**Pasar las pruebas de personajes:**

```bash
cargo test -p sculta-anime --config 'profile.test.opt-level=1'
npm test
```

## Archivos que salen

| Archivo | Para qué |
| --- | --- |
| `.vrm` 1.0 y 0.0 | El personaje completo: esqueleto con dedos, gestos, dibujo de anime y pelo que se mueve |
| `.glb` | La misma figura para cualquier visor de glTF, sin el dibujo de anime |
| `.vrma` | Una postura o un movimiento, para usarlo en otra figura VRM |
| `.png` | Imágenes, con fondo transparente si quieres |

## Qué hay en el repositorio

| Carpeta | Contenido |
| --- | --- |
| [`crates/sculta-anime`](crates/sculta-anime) | El generador de personajes |
| [`extras/anime-editor`](extras/anime-editor) | El editor web |
| [`skills/sculta-anime`](skills/sculta-anime) | La skill para IA, con los personajes al azar y la lectura de imágenes |
| [`examples/anime`](examples/anime) | Personajes de ejemplo |
| [`docs`](docs/README.md) | Documentación técnica del motor |
| [`handoff`](handoff/HANDOFF.md) | Estado del trabajo y decisiones, para retomarlo en otro chat |

Debajo de todo está **Sculta**, el motor de modelado 3D. Por eso los comandos y paquetes se llaman `sculta`. También modela [animales y formas suaves](examples/organic/README.md) y [piezas mecánicas](docs/tutorials/first-part.md); su presentación completa está en [`docs/sculta-engine.md`](docs/sculta-engine.md).

## Estado

- **Aprobado:** cuerpos, cabezas, ojos, pelo base y esqueleto.
- **En revisión:** pelo, pliegues y texturas de la última ronda, y el editor nuevo.
- **Probado:** el editor en Chromium, en tamaño de computadora y de teléfono; los archivos `.vrm`, con `three-vrm`.
- **Falta probar:** teléfonos y tabletas reales, Safari, Firefox, Unity, Blender, VRoid Hub y VRChat.

## Créditos y licencia

Licencia [GPL-3.0 o posterior](LICENSE). Moldir está construido sobre [Sculta](https://github.com/wrong-nebula/sculta), de wrong-nebula, con la misma licencia. Las cabezas y los cuerpos base parten de modelos de muestra de VRoid Studio, de pixiv, publicados como CC0 ([detalle](crates/sculta-anime/data/README.md)). La letra del editor es M PLUS 1, con licencia SIL Open Font.
