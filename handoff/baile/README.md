# Prueba del modelo completo: el baile de Chika

Instrucción del dueño, para el chat «Personaje con cuerpo base»: que un personaje completo (cuerpo aprobado, ropa, pelo y cara nueva) haga el baile de un video que grabó de YouTube, «Loli God Requiem x Chika Dance Ver.», de Yaorenmao. Sirve para probar a la vez esqueleto, ropa, pelo y cara.

El video no está en el repositorio: es la grabación de su pantalla y sale una persona real. Aquí está solo el movimiento, sacado con un detector de postura. Si hace falta verlo, pídele que lo adjunte.

## Archivos

| Archivo | Qué es |
|---|---|
| `baile.json` | 435 cuadros a 30 por segundo (14,5 s). `articulaciones` da el orden de los 21 puntos; `milimetros[cuadro]` es una lista plana x, y, z de cada uno. X hacia la izquierda del personaje, Y arriba, Z hacia delante, suelo en 0: los ejes del modelo VRM |
| `monigotes.png` | Una postura cada 0,4 s. Rojo, lado izquierdo; azul, lado derecho; vista de frente |
| `captura.py`, `limpia.py` | Cómo se sacó, por si hay que repetirlo con otro video |

## Qué pasa, por tiempos

| Segundos | Movimiento |
|---|---|
| 0,0 – 0,4 | Manos en la cintura, pies separados, mirando al frente |
| 0,4 – 1,8 | Piernas abiertas; los brazos se abren y se cruzan a un lado y al otro, y acaban arriba |
| 1,8 – 3,2 | Pasos anchos a los lados con la rodilla doblada: un brazo estirado hacia el lado, el otro doblado junto al pecho |
| 3,2 – 3,5 | Salto con la mano derecha arriba |
| 3,5 – 4,7 | Puños junto a la cara, saltitos en un pie: se levanta un talón y luego el otro |
| 4,7 – 6,0 | Manos en la cintura, medio giro hacia un lado con patada atrás |
| 6,0 – 8,4 | Balanceo del torso con las rodillas dobladas; los brazos ruedan delante del pecho |
| 8,4 – 10,2 | Pasos cortos, manos junto a la cara, brazos abiertos en diagonal |
| 10,2 – 11,1 | Paso ancho con los brazos abiertos; luego un pie atrás y un brazo señalando |
| 11,1 – 12,3 | Una vuelta completa, 360 grados, que sale con los brazos abiertos |
| 12,3 – 14,5 | Final quieto: piernas cruzadas, manos a los lados de la cabeza, sonrisa |

## Cómo hacerlo

1. Convertir los puntos en giros de hueso (dirección hombro→codo→muñeca, cadera→rodilla→tobillo→punta; cadera y pecho por la línea entre los dos lados). **Usar direcciones, no posiciones:** las medidas de la persona y del personaje son distintas.
2. Mover la cadera con el recorrido de los puntos, escalado al largo de las piernas del personaje, y fijar al suelo el pie que apoya para que no patine.
3. Ponerlo como movimiento «Bailar» en `extras/anime-editor/moves.js` (`ACTS`, `act`) y en la lista `MOVES` de `app.js`, con los muelles del pelo encendidos. Hay `S/tools/editor_huesos.mjs` y `editor_ropa.mjs` como modelo para probarlo en el navegador.
4. Sonrisa (`happy`) o boca `aa` en los momentos fuertes; `happy` en el final.

## Cuidado con

- La profundidad (Z) es una estimación desde una sola cámara: es lo menos fiable, sobre todo en la vuelta (11,1 a 12,0 s) y cuando una mano tapa el cuerpo. Corregir a mano lo que se vea torcido, sin suavizar todo.
- Codos y rodillas no deben doblarse al revés, ni las manos entrar en el pecho o la cabeza. Los topes por hueso están en `bones.js` y los dedos tienen su límite (`fingers_do_not_go_into_the_hand`).
- Un vestido largo todavía no tiene física. Para esta prueba conviene `wear("tunic")`, que trae calzas debajo de su falda, o pantalón. Hay patadas y una vuelta: si se usa la falda escolar, las bases adultas no llevan short debajo, así que hay que ponérselo. **Personaje siempre vestido.**
- Con piernas cruzadas y pasos anchos, mirar que las piernas no atraviesen la falda.

## Está bien cuando

- Las posturas coinciden con `monigotes.png` en los mismos tiempos.
- Los pies no patinan ni se hunden, y nada atraviesa nada a simple vista, de frente y de lado.
- Pelo y falda acompañan la vuelta y se calman al final.
- El dueño lo ve en el editor y lo aprueba.

## Hecho (25 de diciembre), SIN APROBAR

El dueño pidió: «continúa pero sin la cara solo prueba el baile en un avatar femenino». Se hizo con Rei, sin la cara nueva.

- `giros.py baile.json reposo.json ../../extras/anime-editor/dance.json` convierte los puntos en giros: endereza la inclinación fija de la cámara, dobla codos y rodillas solo hacia su lado, saca las manos del tronco y la cabeza, y ancla los pies que pisan. `reposo.json` son los huesos de Rei.
- `extras/anime-editor/dance.js` lo pone en cualquier figura (el recorrido va en largos de pierna); en el editor, movimiento «Bailar». Prueba: `handoff/tools/editor_baile.mjs`.
- Medido: pies que pisan, 0 mm/s de mediana; el 10 % peor, hasta 237 mm/s, al entrar y salir del paso.
- `behind()` dibuja la piel y la camisa un poco por detrás de lo que llevan encima: en patadas la tela se dobla más de lo que el motor prevé. Es solo del visor; en otro programa puede asomar algún punto.
- Queda: los dedos no se mueven (el detector no los da); en giros rápidos el pelo tapa la cara un momento; falta comparar con el video original, que no está en el repositorio.
