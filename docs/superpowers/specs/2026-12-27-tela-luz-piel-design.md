# Tela con física, luz de estudio y piel con profundidad — diseño

Encargo del 2026-12-27, con sus palabras:

> «Quiero que te pongas a trabajar sobre la ropa de este repo, que tenga mecánicas y texturas bien hechas, que tenga colisiones con el personaje y todo, investiga por sistemas para ropa ya hecho open source o cómo hacer el tuyo propio, también quiero que mejores los renders finales y la iluminación para que se vea mejor, investiga por posibilidad de darle profundidad a la piel para que con la luz y shaders se pueda ver mejor»

Y a mitad del trabajo:

> «Agrega ambient oclucion, normal map, bump map y displacement map para la ropa, elimina las arrugas prehechas de la textura»

Pidió ponerse a trabajar y dejó el cómo en mis manos. Las decisiones de abajo son mías y las puede corregir.

## Cómo está hoy

- La ropa sigue a los huesos. La única física vive en el editor (`cloth.js`): puntos con un tope de distancia y choques contra cápsulas. No llega a las imágenes de la línea de comandos ni al `.vrm`.
- En un `.vrm` la falda no tiene huesos: al caminar en otro visor se abre o atraviesa los muslos.
- Las imágenes finales usan dos tonos con borde duro. No hay sombras de una parte sobre otra, ni oclusión, ni brillo de tela, y la piel tiene el mismo tratamiento que un botón.

## Sistemas libres que se miraron

| Sistema | Licencia | Por qué no se usa tal cual |
|---|---|---|
| PositionBasedDynamics (C++) | MIT | C++; no entra en el editor ni en el binario sin dependencias. Es la referencia del método |
| Codim-IPC (C++) | Apache 2.0 | Sin atravesados garantizados, pero minutos por cuadro |
| GarmentCode (Python, sobre Warp) | MIT | Hace patrones; para que caigan necesita una tarjeta NVIDIA |
| `rapier-cloth-core` 0.4 (Rust) | MIT | Sin cuerpo con huesos ni capas; el choque de la tela consigo misma es experimental |
| `ferromotion-cloth`, `nedo-cpu`, `bevy_silk` (Rust) | MIT / Apache | Un cuadrado de tela, sin personaje, o atados a un motor de juegos |

## Enfoques

| Enfoque | A favor | En contra |
|---|---|---|
| Traer una de esas cajas | Menos código propio | Falta lo difícil (cuerpo con huesos, capas, costuras, topes); rompe la regla de «sin dependencias nuevas» |
| **Solucionador propio en Rust, método XPBD con pasos pequeños (elegido)** | El mismo código da la imagen, el editor y las pruebas; determinista; sin tarjeta gráfica | Hay que escribirlo y afinarlo |
| Seguir en JavaScript | Ya funciona en el editor | No sirve fuera de la página |

## Qué se construye

1. **Tela (`sim.rs`)**
   - Hilos, diagonales y doblez como restricciones XPBD. Rigidez, peso y freno según la tela.
   - Choque contra la malla real del cuerpo en su postura (triángulo más cercano), no contra cápsulas. Rozamiento.
   - Capas: cada prenda choca con la de debajo. Y la tela consigo misma.
   - Cada punto tiene un tope: lo que ciñe (pretina, cuello, puño) queda en su sitio, lo que cuelga es libre.
   - Botones, solapas y bolsillos van cosidos a la prenda que tienen debajo.
   - Para una imagen, la figura va de la postura de reposo a la pedida y la tela se asienta. `drape(...)` lo ajusta o lo apaga.
2. **Telas (`fabric=`)**: algodón, lino, mezclilla, lana, punto, seda, satén, terciopelo, cuero, felpa, gabardina y pana. Cada una cambia el tejido dibujado, el relieve, cómo brilla y cómo cae.
   **Mapas en vez de arrugas pintadas (`maps.rs`)**: la imagen de color de cada prenda queda limpia. Aparte se pinta su relieve (hilos, costuras, dobladillos) y se le suman los pliegues que hace la tela al caer con la figura en reposo. De ahí salen el mapa de alturas (bump y desplazamiento), el de normales y el de oclusión.
3. **Luz de estudio (`light.rs`)**: sombras arrojadas con penumbra, oclusión, luz de relleno y de contorno, brillo por material, sombra en el suelo. `photo(light="…")` con ambientes con nombre; `photo(look="flat")` deja la imagen de antes.
4. **Piel con profundidad**: la luz se reparte bajo la piel (difusión por color: el rojo llega más lejos), se enrojece donde pasa a sombra, atraviesa orejas y dedos a contraluz, y tiene un brillo suave. El relieve sale de lo ya pintado (nudillos, clavículas, rodillas). No cambia ninguna textura ni malla aprobada.
5. **`.vrm`**: huesos en faldas por encima de la rodilla, faldones, capas y delantales, con choques de piernas y caderas, para que se muevan en cualquier visor. Los mapas van en el archivo.
6. **Editor**: los mapas, sombras proyectadas y piel con profundidad en vivo, y «Foto final» hecha por el motor en un segundo proceso.

## Lo que cambió al hacerlo

- **La tela del motor no va en vivo en la página.** Cuesta unos 25 ms por cuadro con cuatro procesadores y el navegador le da uno. En vivo sigue la tela propia de la página, ya sin la copia quieta que se dibujaba encima; el motor hace los pliegues de los mapas y la foto final.
- **Las faldas largas no llevan huesos en el `.vrm`**: con cadenas atravesaban más las piernas que sin ellas (medido al caminar en three-vrm). Las mangas del kimono tampoco.
- **Topes nuevos de la tela**, salidos de las pruebas: el borde de una falda no sube más de un tercio de lo que cubre su corte ni se mete entre las piernas, y lo que cuelga de los hombros baja como mucho un centímetro.

## Límites que no se tocan

- Cuerpos, cabezas, ojos, pelo y esqueleto aprobados: ni malla ni textura.
- Chica y Chico, siempre vestidos. El cuerpo que usa la tela para chocar es solo un cálculo: no se escribe en el archivo ni se dibuja.
- Ninguna imagen del cuerpo sin ropa. Se mira con personajes vestidos y se mide con números.
- La física no puede descubrir a nadie: los topes de cada prenda lo impiden, y una prueba lo vigila.
- Sin dependencias nuevas de Rust. Cuatro herramientas MCP.

## Cómo se comprueba

- Puntos de tela dentro del cuerpo o de otra capa, por prenda y postura, antes y ahora.
- Hilos estirados: ninguno más de lo que da la tela.
- Dos veces lo mismo da la misma imagen.
- Tiempo por imagen y por cuadro del editor.
- Las pruebas que ya había, enteras.
