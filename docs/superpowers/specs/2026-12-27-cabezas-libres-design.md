# Más caras, sacadas de cabezas profesionales de uso libre

Pedido del dueño: «Quiero que reúnas muchas cabezas de modelos profesionales tipo anime de hombre y mujer de uso libre para copiar y adaptar a nuestros modelos, agregando más variedad».

## Qué se quiere y qué no

- Muchas caras distintas, de mujer y de hombre, que se puedan elegir en la receta, en el editor y en el sorteo.
- Copiadas de modelos terminados cuya licencia lo permita sin condiciones (CC0), con el origen de cada una escrito.
- Las dos cabezas aprobadas no cambian: sin elegir otra, todo sale idéntico.
- Pelo, sombreros, gafas, gestos, mirada, marcas y las medidas de siempre valen para cualquier cara.
- No vuelve la cara estilizada, que el dueño mandó quitar.
- La cara de una niña pequeña no se pone en los cuerpos de adulto.

## Caminos

1. **Guardar cada cabeza entera**, como las dos de `heads.bin`. Fiel, pero cada una tendría la boca, la nariz y los ojos en otro sitio, y lo pintado y lo que se apoya en la cara habría que ajustarlo cabeza por cabeza.
2. **Guardar solo cuánto se mueve cada punto de la nuestra** (elegido). Las cabezas de VRoid comparten malla, así que la correspondencia es exacta; todo lo que va sobre la cabeza pasa por el mismo movimiento, las aprobadas no se tocan y las caras se pueden sumar, restar y poner a medias.
3. **Imitarlas con las medidas que ya había.** Barato, pero no son esas cabezas: las medidas mueven ocho sitios y no la forma de los párpados ni del perfil.

## Cómo queda

- `handoff/tools/campos.py` lee los `.vrm` CC0 y escribe `crates/sculta-anime/data/faces.bin`: doce redes de movimientos (seis para la cabeza de mujer y seis para la de hombre), el tamaño del iris de cada una, y las pestañas y cejas de seis cabezas. Lo que distingue a una cabeza de la corriente de su sexo se lleva también al otro, por el sitio que ocupa en la imagen de la piel.
- `src/looks.rs` lee el archivo y tiene la lista `LOOKS`. Una cara es una red, o la suma de varias. `src/bend.rs` la aplica junto con las medidas.
- `head("doll", much=0.8)`: doce palabras para las cuatro bases; `much` de 0 a 1.2. `little` solo en `girl` y `boy`.
- El iris se recoloca para que quede derecho y del tamaño de la cabeza original, y los ojos elegidos aparte no pasan del tamaño que admite una cara.

## Lo que se descartó

- Las muestras de la versión estable de VRoid (AvatarSample A a Z): no son CC0.
- Seed-san: permite cambiarlo, pero obliga a dar crédito, y ese crédito pasaría a cada personaje.
- Cabezas CC0 de aficionados en OpenGameArt y los avatares de Polygonal Mind, sencillos y para videojuegos: por debajo de la calidad que se busca, o de otro estilo.
- «式神 COLLECTION» de Karindou (CC0): itch.io pide demostrar que no se es un robot. Si el dueño la descarga y la sube, se prueba: `campos.py` lee los archivos que llevan la misma malla que estos.
