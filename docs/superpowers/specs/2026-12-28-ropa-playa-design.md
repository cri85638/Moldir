# Ropa de playa

El dueño pidió «todo tipo de vestimenta de playa común», vio los figurines antes («antes de desarrollarla me debes mostrar lo que vas a agregar») y lo aprobó todo, con «muchos más diseño de bikini» y «el bikini de hilo». Los figurines salen de `handoff/tools/playa/hojas.mjs` y `hojas2.mjs`: lo que se haga tiene que parecerse a ellos.

## Reglas

- Trajes de baño, licras, neoprenos, pareo de vestido y vestido tejido: solo `"woman"` y `"man"` con medidas de adulto. A Chica y Chico el motor se los niega; ellos llevan la ropa suelta, el calzado y los accesorios.
- Todo corte cubre busto, entrepierna y asiento. Sin tangas.
- Los cuerpos aprobados no cambian. En el chat, solo personajes vestidos, en poses de catálogo.

## Cómo se hace

Se pensaron tres maneras. **Modelar cada prenda aparte** da más libertad, pero son 60 piezas que habría que ajustar a cada cuerpo a mano. **Pintarlas en la piel** es rápido, pero no tienen grosor, no se quitan y no hay mapa de tensión. **Cortarlas de la propia piel**, como ya se hacía con el traje de baño, sirve para todo lo ajustado y se adapta solo a cualquier cuerpo: es la elegida. Lo suelto usa las prendas que ya caen con física.

1. **Trajes cortados de la piel** (`cloth/suit.rs`): cada corte es un dibujo del frente y otro de la espalda. El patrón se extiende en paneles planos, como en costura, para que un estampado mida lo mismo en todo el cuerpo. La piel de debajo se quita, así nunca se asoma.
2. **Lo que va cosido:** cordones, moños, argollas, botones, cierres, hebillas, flecos, volantes.
3. **Lo suelto:** faldas, pareos, camisa hawaiana, lino, caftán, bata, vestido largo, tejido, poncho.
4. **Calzado, cabeza y accesorios.**
5. **Estampados y telas:** hawaiano, palmeras, hojas, olas, frutas, teñido, fresas, limones, margaritas, sakura, escamas, leopardo, bandana, atardecer, arcoíris, sandía; neopreno, toalla, tejido calado.
6. **Editor, skill, conjuntos listos, pruebas, guías y relevo.**

## Nombres en el motor

| Parte | Valores |
|---|---|
| `wear("swimsuit", kind=)` | `deep` (el de antes), `sport`, `halter`, `strapless`, `one_shoulder`, `skirted` |
| `wear("bikini_top", kind=)` | `triangle`, `string`, `wrap`, `bandeau`, `sport`, `flounce`, `tankini`, `high_neck`, `one_shoulder`, `cup`, `tie`, `cross_back`, `square`, `short_sleeve`, `long_sleeve`, `zip`, `off_shoulder`, `frill_straps`, `two_tier`, `peplum`, `gathered`, `big_bow`, `ring`, `fringe`, `sailor`, `buttons`, `one_frill`, `crochet` |
| `wear("bikini_bottom", kind=)` | `classic`, `string`, `high`, `shorty`, `side_tie`, `skirt`, `bike`, `frill`, `wrap`, `rings`, `belt`, `ruched`, `drawstring`, `bow`, `fringe`, `tiers`, `pleated`, `sarong`, `runner` |
| `wear("trunks", kind=)` | `swim`, `board`, `retro`, `brief`, `boxer`, `jammer` |
| `wear("rash_guard")`, `wear("wetsuit", kind=)`, `wear("burkini")`, `wear("life_vest")` | mangas `long` o `short`; `long` o `short` |
| Ropa | `wear("camp_shirt")`, `wear("beach_shirt")` (lino, abierta), `wear("tank")`, `wear("pareo", kind="skirt\|dress")`, `wear("kaftan")`, `wear("beach_robe")`, `wear("maxi_dress")`, `wear("crochet_dress")`, `wear("shorts", kind="cutoff")`, `wear("pants", kind="linen")`, `wear("towel_poncho")` |
| Calzado | `flip_flops`, `slides`, `strap_sandals`, `huaraches`, `espadrilles`, `water_shoes` |
| Cabeza | `wear("hat", kind=)`: `sun`, `bucket`, `panama`, `visor`, `swim_cap`, `bandana` |
| Accesorios | `wear("sunglasses", kind="classic\|round\|heart\|cat")`, `goggles`, `snorkel`, `necklace kind="lei\|shells"`, `bracelets`, `anklet`, `beach_bag`, `towel`, `waist_bag` |
