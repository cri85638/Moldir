# Estudio de animación, y por qué «Vergüenza» se ve robótica

El dueño: «la rutina que te puse en donde se avergonzará se ve muy robótica, empezamos por estudiar animación muy a fondo y todos sus subtemas […] dime cuando termines de recopilar información y entender». **Todavía no se cambió la animación.**

De dónde sale cada cosa: **[F]** lo dice una fuente de la lista del final; **[O]** oficio general, sin fuente leída aquí; **[M]** medido en nuestra rutina. La red de la sesión no deja abrir las páginas: de las fuentes se leyeron extractos por el buscador, no los textos completos. Los números de cuadros son reglas de blogs y escuelas, puntos de partida y no leyes. Cuadros a 24 por segundo.

## 1. Lo que hay que saber

**Actuación (va primero).** El pensamiento empieza en los ojos y baja al cuerpo; una acción dura hasta que algo la cambia; la actuación se parte en golpes, uno por pensamiento [F: Hooks, AnimSchool]. Una idea a la vez, y tiempo para leerla [O].

**Poses.** Sentido, silueta, línea de acción y contrapposto (hombros contra cadera). La espalda invierte su curva de una pose principal a la siguiente [F: Animation Mentor]. Nunca los dos lados iguales. De 4 a 8 poses clave por plano [F].

**Proceso.** Referencia en video, poses clave sin movimiento entre ellas, poses de paso, curvas y pulido. La mayor parte de las decisiones se toma en las poses; quien bloquea poco y pule mucho acaba con un cuerpo que «nada» [F: anim.works, Bouncing Ball]. Entre dos poses: salida, paso y llegada; la de paso define el camino [F].

**Tiempo y espaciado.** El tiempo es cuánto dura; el espaciado, cómo se reparte. Espaciado parejo se lee flotante [F]. En anime: 後詰め, sale rápido y llega lento; 先詰め, al revés; 両詰め, lento en los dos extremos. El contraste exagerado (タメツメ) es rasgo del anime [F]. Usar siempre la misma curva es robótico aunque sea suave [O].

**Anticipación, pasarse y asentar.** Anticipar de 2 a 6 cuadros en contra; pasarse un 5 a 8 %; asentar en 4 a 8 cuadros [F, varía]. Un giro de cabeza se lee bien en 10 a 14 [F].

**Traslape.** Cadera, torso, hombro, codo, muñeca, dedos: cada uno sale 1 a 3 cuadros después del anterior y también llega después [F: Lemay, Rebusfarm]. Los animadores de MMD lo dicen igual: movimiento relajado desde el ombligo, movimiento con propósito desde los ojos, y la punta siempre atrasada [F].

**Arcos.** Las trayectorias son curvas. Un alcance humano directo es casi recto, con velocidad en campana; se curva si hay un punto de paso [F: Flash y Hogan].

**Peso.** La cadera manda. Para bajar: la cadera va atrás y el tronco adelante, contacto, compresión y asiento [F: Animation Mentor]. Para subir: primero se inclina el tronco, 36 % del tiempo (0.8 s), luego se extiende, 64 % (1.4 s); unos 2 s en total [F: jóvenes sanos, desde silla y no desde cuclillas]. La masa siempre sobre los pies.

**Pausas vivas.** Quieto del todo parece muerto; demasiado movimiento, flotante. Una pausa lleva lo que queda del impulso, respiración, saltos de ojos y cabeza que se sostiene [F: AnimSchool, Animation Mentor]. Nada en vaivén constante: irregular y con pausas dentro [F para reposo; O].

**Ojos.** Van primero y la cabeza sigue (en los modelos, hasta 0.1 s) [F: Andrist, Pejsa]. Saltan en 1 o 2 cuadros, no se deslizan. El párpado cierra rápido (cerca de 0.1 s) y abre lento (cerca de 0.2 s), cerrando del todo; con curva simétrica se ve falso [F: Trutoiu y otra].

**Manos.** Preparación, golpe, pausa y retirada [F: Kendon]. Medio, anular y meñique juntos y el índice un poco suelto; no abiertos por igual [F: AnimSchool]. Una mano manda y la otra acompaña [O].

**Anime en 3D.** Guilty Gear Xrd trata cada cuadro como pose propia y evita el movimiento interpolado, que se ve «3D» [F]. En estudios de personajes lindos: cuerpo en diagonal, curvas en cada parte, cabeza ladeada y mentón recogido para una chica tranquila [F: CEDEC].

**Cómo es la vergüenza de verdad.** Primero baja la mirada, a los 0.7 s, de golpe. Luego aprieta la boca para contener la sonrisa, se le escapa una sonrisa chica, y gira la cabeza hacia abajo y a un lado (más a la izquierda). A veces se toca la cara. Todo dura unos 5 s. La mirada abajo fue lo primero en el 81 % de los casos [F: Keltner 1995]. Baja el contacto visual y aumenta el movimiento del cuerpo [F]. Encogerse y tocarse son señales de apaciguar [F]. **El susto es otra cosa:** párpados primero, luego boca, cabeza y cuello, y el tronco al final [F: Landis y Hunt].

## 2. Qué tiene mal la nuestra [M]

Comparada con el baile, que es movimiento humano capturado (`huella.mjs`, `huella.py`; Vera, después de los choques).

| Medida | Vergüenza | Baile capturado |
|---|---|---|
| Parecido de velocidad entre las dos manos (1 = iguales) | 0.89, siempre con 0.07 s de retraso | 0.18 |
| Manos a menos de 3 cm de ser espejo | 35 % del tiempo | 1 % |
| Codos a menos de 3 cm de ser espejo | 39 % | 0 % |
| Reparto de los picos entre cadera, pecho, cabeza y manos | 0.075 s | 0.163 s |

1. **Todo a la vez.** Al agacharse, pico de cadera 4.68 s, cabeza 4.73, manos 4.72 y 4.72. Al levantarse, 11.60, 11.58, 11.60 y 11.60.
2. **Espejo.** Los dos lados salen de la misma fórmula con el signo cambiado.
3. **Espalda de tabla.** Columna y pecho giran de media 4 a 6 grados por segundo: actúan cabeza y brazos sobre un bloque.
4. **Sin peso.** Entre 9.5 y 11.4 s la masa (estimada) queda 85 a 93 mm detrás del tobillo: se caería. Al subir no inclina antes el tronco.
5. **Un solo tipo de curva.** Todo pasa por la misma curva (`key`) y el mismo resorte (`Flow`).
6. **Vaivenes de reloj.** Senos fijos de 0.33, 0.36, 0.8, 1.7, 2.3 y 3.1 Hz para respirar, mecerse, negar, rascarse y reír.
7. **Salto en el susto.** Cada mano gira de 110 a 170 grados en un solo cuadro, cerca de 2.1 s.
8. **Demasiadas ideas.** Ocho en 17 s, casi del mismo largo; ninguna respira.
9. **No es vergüenza, es susto.** Empieza con un salto y manos arriba. No baja primero la mirada ni contiene la sonrisa.

Límite de la comparación: un baile no se detiene y es más enérgico, así que no sirve para juzgar pausas ni velocidad total. Sus datos traen además algunos saltos de giro propios.

## 3. Cómo se debería rehacer (propuesta, falta el visto bueno del dueño)

1. Referencia humana en video, capturada como el baile (`handoff/baile`), o poses hechas a mano si no hay video.
2. Cinco golpes en vez de ocho: la miran; baja la mirada y contiene la sonrisa; se gira y una mano va a la cara; se hace chiquita en cuclillas y asoma un ojo; se levanta, con el cuerpo aún de lado.
3. Enseñar primero **las poses quietas** y no moverlas hasta que se aprueben.
4. Después tiempos, con contraste: bajadas rápidas y pausas largas, distintas entre sí.
5. Después traslape desde la cadera, arcos, dedos, ojos y pelo.
6. Metas medibles: parecido entre manos menor de 0.5; espejo menos del 10 %; picos repartidos 0.12 s o más; masa sobre los pies; ningún giro de más de 40 grados por cuadro.

Sigue vigente lo que ya pidió: sin llanto, esconderse solo un momento, cuclillas, movimiento suave y fluido, expresiones exageradas. Las adolescentes, siempre vestidas y con falda no se agachan.

## 4. Fuentes

- Keltner 1995: https://greatergood.berkeley.edu/dacherkeltner/docs/keltner.embarrassment.jpsp.1995.pdf · Harris: https://www.americanscientist.org/article/embarrassment-a-form-of-social-pain
- Mirada: https://graphics.cs.wisc.edu/Papers/2012/APMG12a/APMG12a.pdf · https://pages.cs.wisc.edu/~bilge/pubs/2013/EG13-Pejsa.pdf · Parpadeo: https://la.disneyresearch.com/wp-content/uploads/Modeling-and-Animating-Eye-Blinks-Paper.pdf
- Pausas: https://blog.animschool.edu/tag/moving-holds/ · Ojos: https://www.animationmentor.com/blog/tutorial-animate-blinks-eye-movement/ · Sentarse: https://www.animationmentor.com/blog/tutorial-animate-characters-sitting-down/ · Poses: https://www.animationmentor.com/?p=96066 · https://animationmentor.com/blog/solid-drawing-the-12-basic-principles-of-animation
- Traslape: https://www.brianlemay.com/Pages/animationschool/animation/1stsemesteranimation/successivebreaking.html · https://rebusfarm.net/blog/follow-through-and-overlapping-action-the-animation-principle-that-prevents-stiff-motion · Manos: https://blog.animschool.edu/?p=1069
- Proceso: https://anim.works/blocking-spline-polish-animation-passes/ · https://www.bouncingball.fr/en/blog/blocking-to-spline/ · Actuación: https://www.thinkinganimation.com/acting-for-animators/ · https://deborahfoy.wordpress.com/2021/03/08/notes-from-ed-hooks-acting-for-animators/
- Levantarse: https://pubmed.ncbi.nlm.nih.gov/34087893/ · Alcance: https://pmc.ncbi.nlm.nih.gov/articles/PMC6565116 · Susto: https://en.wikipedia.org/wiki/Startle_response · Gestos: https://arxiv.org/pdf/1312.4640
- Anime: https://ja.wikipedia.org/wiki/原画_(アニメ制作) · https://www.ggxrd.com/Motomura_Junya_GuiltyGearXrd.pdf · https://game.watch.impress.co.jp/docs/news/1346141.html · https://koohii0530.hateblo.jp/entry/ar1887646 · https://pip-mmd.hatenablog.com/entry/2016/11/28/194620
