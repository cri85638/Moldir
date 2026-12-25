# Personajes anime de calidad: diagnóstico y diseño

Encargo del 2026-12-25: investigar a fondo qué mejorar y cómo, y después mejorarlo. La persona
pidió hacerlo seguido, sin ronda de aprobación intermedia.

## Para qué

Que la carpeta de la skill, mandada a un chat de Claude Code, baste para:

1. generar muchos personajes al azar, distintos entre sí, estéticos y bien acabados;
2. recibir la imagen de un personaje y devolver su modelo 3D con la misma calidad.

## Qué falla hoy

Ordenado por cuánto pesa en el objetivo.

| # | Hallazgo | Cómo se comprobó |
|---|---|---|
| 1 | **La skill no funciona en un chat nuevo.** Es solo un `SKILL.md`; el motor que necesita no viaja con ella y el paquete público de npm (`sculta-3d` 0.5.1) no conoce `character()` | Instalado el paquete y ejecutado: `unknown function 'character'` |
| 2 | **No hay forma de pasar de una foto a un modelo**: ni guía, ni medidas, ni toma de color, ni comparación | No existe en el código ni en la guía |
| 3 | **No hay generador al azar**: el agente inventa claves sueltas y los personajes salen parecidos | 11 peinados, 6 prendas de arriba, 3 de abajo, 3 calzados, 7 poses |
| 4 | **Cara de muñeco**: ojos pequeños con mucho blanco, iris plano, pestaña fina, mandíbula en rombo con esquina bajo la oreja, perfil sin mentón, cráneo caído hacia atrás | Vistas `show="bald"` de frente, 3/4 y perfil |
| 5 | **Pelo de casco**: tiras radiales iguales pegadas a un elipsoide, una línea negra por tira, sin mechones grandes ni curva en S ni capas | Primeros planos de los seis ejemplos |
| 6 | **Sombra plana**: ni el pelo da sombra en la cara ni la cabeza en el cuello; sin luz de borde ni color en la sombra | Comparado con modelos profesionales |
| 7 | **Siluetas poligonales y cuerpo rígido**: pocos segmentos, brazos en percha, muslos anchos, pies juntos | Maniquí de frente y perfil |
| 8 | **Archivo pobre para usarlo**: sin huesos de ojos ni `lookAt`, sin guiños ni `ee`/`ou`, faldas y pelo suelto sin física, muelles sin colisión, sin miniatura | Leído `vrm.rs` y la norma VRM 1.0 |

## Qué hacen los buenos

- **La cara manda.** Iris que llena la abertura y queda cortado por el párpado, pestaña gruesa con
  punta fuera, degradado de oscuro a claro dentro del iris, brillo aparte. Mejillas llenas y mentón
  pequeño y redondo; la nariz apenas se dibuja.
- **El pelo son pocas masas grandes**, con capas, curva en S y puntas afiladas; los mechones finos son
  acento. La silueta se aparta del cráneo. La línea interior es del color del pelo, no negra.
- **La sombra se controla, no se calcula sin más**: normales guiadas por formas simples, umbral por zona
  (en MToon, `shadingShiftTexture`), color de sombra saturado, sombra 2D del flequillo sobre la cara y
  luz de borde de ancho constante.
- **El diseño se lee en negro**: una silueta propia, un color dominante, uno de apoyo y un acento
  repetido. La variedad sale de capas y accesorios más que de cambiar colores.
- **De imagen a 3D**: los métodos por redes (StdGEN, CharacterGen) separan cuerpo, ropa y pelo, pero
  piden GPU y pesos de varios GB. En un chat lo que hay es un modelo que ve: conviene analizar por
  síntesis, es decir, medir la imagen, proponer partes, dibujar lo mismo y comparar.
- **Skills**: carpeta con `SKILL.md` corto, referencias a un nivel, guiones que resuelven, zip con la
  carpeta en la raíz, 30 MB como mucho. En la nube valen las de la cuenta o las de `.claude/skills/`.

## Enfoques

| Enfoque | A favor | En contra |
|---|---|---|
| **Mejorar el motor por partes (elegido)** | Con esqueleto, editable, pesa poco, sin red ni claves, casa con una foto | Hay que esculpir con fórmulas |
| Mezclar avatares ya hechos | Calidad inmediata | Licencias, tamaño, todos se parecen, no sigue una foto |
| Llamar a un servicio de imagen a 3D | Parecido directo | Pago, clave y red; sin partes ni esqueleto limpio |

## Diseño

### Cara y cuerpo
Cabeza nueva por cortes horizontales: el contorno de frente y el perfil son curvas directas, así que se
ajustan a mano o desde una foto. Más formas de ojo, pupila, ceja y boca; brillo e iris con segundo
color; heterocromía; marcas (lunar, pecas, cicatriz, tatuaje, tirita); orejas de elfo. Cuerpo con
curvas suaves y textura propia: rubor en rodillas, codos y dedos, uñas, sombra de la cabeza.

### Pelo
Mechones grandes con sección en cuña, curva en S y volumen propio; capas de fondo, masa y acento.
Peinados como recetas de grupos de mechones, y encima flequillo, laterales, espalda, recogidos, trenzas
y mechones sueltos, cada uno con sus medidas. Color de puntas, interior, mechas y brillo.

### Ropa y accesorios
Una prenda es un corte (largo, cuello, abertura, manga, vuelo) más un dibujo. Capa interior, capa
exterior, falda o pantalón, medias, calzado, cuello, cabeza, cara, espalda y manos. Lo que una capa
tapa se quita para que nada atraviese.

### Dibujo
Sombra proyectada, sombra del pelo en la cara, luz de borde, banda saturada en el límite de la sombra,
ojos y cejas visibles a través del flequillo, suelo y fondo acordes. Todo lo que cabe en MToon viaja
también en el archivo.

### Al azar
`character("random", seed=, theme=)` elige un arquetipo con su paleta, peinado, ropa, accesorios, pose
y gesto, con reglas que evitan choques, y devuelve la receta completa para retocarla.

### Desde una foto
Herramientas para que el modelo mida en vez de adivinar: recorte con cuadrícula, colores exactos por
punto, medidas a claves (`fit`), comparación lado a lado y superpuesta, y estampados tomados de la
imagen. La guía ordena el trabajo: silueta, cabeza, cara, pelo, ropa, color, detalles.

### Entrega
Una carpeta que se basta sola: `SKILL.md`, referencias, catálogo ilustrado y el motor en WASM con un
guion de Node. Sale también como `.zip`. Un visor HTML autónomo permite girar el modelo.

## Restricciones

- Lo mecánico y lo orgánico no cambian; sus pruebas siguen en verde.
- Las claves actuales de `character()` siguen valiendo.
- Personajes siempre vestidos y sin sexualizar.
- Nada de red ni claves en la skill. Dependencias nuevas solo para leer JPEG y WebP.

## Cómo se sabrá que está bien

1. En una carpeta vacía, solo con el zip, un comando da imagen y `.vrm`.
2. Una lámina de personajes al azar en la que cada uno se distingue y ninguno tiene fallos visibles.
3. Varias imágenes recreadas y comparadas lado a lado.
4. El `.vrm` se abre y se ve igual en un visor ajeno (three-vrm en Chromium).
5. Pruebas en verde, también las de antes.
