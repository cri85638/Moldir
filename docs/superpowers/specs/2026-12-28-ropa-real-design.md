# Ropa que se comporta como la real — diseño

Encargo del 2026-12-28, con sus palabras:

> «Agrégala, arregla todo lo que dices que falta y ajusta la ropa, que la ropa simule la real con sus diferentes materiales y su interacción con el cuerpo y entre sí. Detecta el tipo de material de la ropa y la tencion en ella con el cuerpo. Lo principal ahorita es la ropa, también busca una biblioteca de textura open source que puedas usar para mejores texturas de ropa»

Y a mitad del trabajo:

> «También checa con la ropa especialmente en las falta que la caída sea realista y no con las puntas hacia afuera»

Sigue al [diseño de tela, luz y piel](2026-12-27-tela-luz-piel-design.md). Las decisiones de abajo son mías y las puede corregir.

## Qué se construyó

1. **Caída.** El corte de las faldas abría solo en los últimos centímetros, como trompeta. Ahora baja en línea recta desde lo más ancho de la cadera, y lo que sobra de tela va en ondas, tantas como pide el peso y la rigidez de cada tela (`cloth/drawn.rs`, `smooth_folds`). Las tablas de la plisada cuelgan rectas.
2. **Materiales medidos (`weft.rs`, `fabric.rs`).** La tela ya no son resortes entre puntos: cada triángulo mide cuánto se estira a lo ancho, a lo largo y al sesgo, en newtons por metro, y la flexión es la de una placa. Los números de ocho telas vienen de Wang, O'Brien y Ramamoorthi (2011), por los archivos de materiales de ARCSim; las marcadas con estrella en `fabric.rs` son estimadas por su peso y las telas vecinas. Su coeficiente de flexión usa otra fórmula y se divide entre seis; así el algodón queda en 5 µN·m, dentro de lo que dan los laboratorios (4 a 10).
3. **Dos mallas (`cage.rs`).** Una red ligera (un punto cada 26 mm) cae todo lo que tarda en asentarse y encuentra los pliegues grandes; la prenda la sigue como la piel a los huesos, y la malla fina solo añade los pliegues pequeños. La fina sola se estiraba 5 cm por su propio peso.
4. **Capas y mangas anchas.** La capa se corta por encima de la falda que haya (`Cover::clears`) y empieza recogida por fuera de ella; donde se apoya en un borde se separa toda la zona (`spread`), no un punto. La bolsa de la manga de kimono son cuatro paños que se cruzaban: ahora cae una sola hoja por su mitad y las caras y el forro van a sus lados (`cage::bags`).
5. **Capas en los dos sentidos.** Lo de encima choca con lo de abajo y también lo aplasta, según pesa cada uno. Lo cosido (bolsillos, solapas, cuellos) va a la prenda que toca y gira con ella.
6. **Tensión (`fits.rs`).** El tirón de cada trozo de tela se pinta de azul a rojo con `photo(look="tension")`, y el resumen del personaje dice de qué es cada prenda, cuánto pesa, dónde tira y cuánto se separa de la piel.
7. **Telas escaneadas (`weave.rs`, `data/cloth.bin`).** Diecisiete de Poly Haven (CC0) en 0.8 MB: alturas en milímetros y tono de cada hilo. Se dibujan en metros de tela, nítidas de cerca. Cada prenda se extiende primero como un patrón (`cut_to`), así el punto mide lo mismo en el hombro que en la espalda.
8. **Material de una foto (`cloth.py`).** Compara la textura con un muestrario de 74 escaneos (Poly Haven y ambientCG, CC0) y con lo que suele ser cada prenda.
9. **Editor.** La tela en vivo es la del motor (`sim/live.rs`). La página manda dónde están los huesos y recibe cómo yacería cada prenda en reposo, así que un retraso solo se nota como vuelo. También dibuja la trama escaneada y tiene la página Ropa → Ajuste.
10. **`.vrm`.** Las faldas largas cuelgan de dos huesos que giran con los muslos y las mangas de kimono llevan cadenas. Los pliegues van también en la malla, para visores que no leen los mapas.

## Lo que se midió

- Pierna que asoma por la falda al caminar con pasos de 30°, en three-vrm, puntos fuera antes y después: vestido medieval 471 → 11 en el paso medio y 1240 → 543 en el más abierto; kimono 1190 → 390 en el más abierto; vestido largo 198 → 124.
- `cloth.py` con telas que no ha visto y sin decirle la prenda: 56 % exacto entre 17 y 75 % entre las tres primeras. Acierta en cuero (88 %) y mezclilla (72 %); en algodón fino, polar y felpa casi nunca.
- Un instante de tela en vivo: 12 a 16 ms en WebAssembly, con un solo hilo.
- Con pocas respuestas por segundo la tela da pasos más cortos (`LOOKS`, `BLINK`): a 5 por segundo la seda se estira 29 % en lo peor (antes 44 %) y una plisada, lo mismo que a 60.
- La skill con un personaje medieval, en la misma máquina: 32 s antes, 19 s ahora.

## Límites

- En un kimono con pasos muy abiertos la pantorrilla de atrás todavía asoma.
- El archivo `.vrm` no lleva física de tela: son huesos que se mecen. Un visor sin huesos de muelle enseña la prenda como está cortada, con sus pliegues.
- La tensión sale de la red ligera: dice dónde y cuánto tira, no la marca de cada costura.
- El material de un dibujo no se ve en sus hilos; ahí decide la prenda.
