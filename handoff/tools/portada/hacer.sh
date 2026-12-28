#!/usr/bin/env bash
# bash handoff/tools/portada/hacer.sh CARPETA   Rehace las imágenes de la portada del repo (assets/moldir) con el motor actual.
# Hace falta: cargo build --profile ci -p sculta-cli, Python con pillow, y el editor montado en CARPETA/editor.html:
#   EDITOR_DEPS=... node extras/anime-editor/build.mjs CARPETA/editor.html
# El texto de las láminas va en inglés, como todo lo que se ve al entrar al repo. Tarda unos 6 minutos.
# Los personajes: los ejemplos del repo y las recetas de elenco/, que salieron al azar un día y se guardaron.
set -e
here=$(cd "$(dirname "$0")" && pwd); R=$(cd "$here/../../.." && pwd); mkdir -p "$1/p"; S=$(cd "$1" && pwd); export R S
cp "$here"/*.html "$here"/base.css "$here"/fotos.mjs "$S/"
[ -d "$S/deps/node_modules/@fontsource" ] || npm i --silent --prefix "$S/deps" @fontsource/dela-gothic-one @fontsource/m-plus-1
node "$R/skills/sculta-anime/scripts/anime.mjs" random --count 6 --seed comet --out "$S/az_comet" >/dev/null
ej="$R/examples/anime"
# Los demás del reparto, guardados: el sorteo cambia cada vez que hay piezas nuevas y dejaba huecos en la portada.
el="$here/elenco"
# entero NOMBRE RECETA DESTINO GIRO: de pie, 220 cm de alto en la imagen, con el centro a 100 cm del suelo
entero() { { cat "$2"; echo; echo "$1 = character($1, [photo(background=\"clear\")], rot=$4)"; } > "$S/p/$3.sculta"; dibuja "$3" "${5:-front@0,0,1.0,2.2}" "${6:-1760}"; }
# cara NOMBRE RECETA DESTINO GESTO GIRO: de cerca, colocada por los ojos
cara() { { cat "$2"; echo; echo "$1 = character($1, [photo(background=\"clear\")], pose=\"relaxed\", face=\"$4\", rot=$5)"; } > "$S/p/$3.sculta"
  local x y z; IFS=, read -r x y z <<<"$("$R/target/ci/sculta" eval --strict "$S/p/$3.sculta" | grep -oE 'eyes=\([-0-9.,]+\)' | tr -d 'eys=()')"; dibuja "$3" "front@$x,$y,$(python3 -c "print($z+0.018)"),0.36" 640; }
dibuja() { "$R/target/ci/sculta" eval --strict --size "$3" --view "$2" --render "$S/p/$1.png" "$S/p/$1.sculta" | grep -E 'ERR|WARN' || true; }
export -f entero cara dibuja
{ echo "entero aoi $ej/aoi.sculta h_aoi 16"; echo "entero mio $el/comet_mio.sculta h_lazo 16"; echo "entero elara $el/comet_elara.sculta h_gata -16"
  echo "entero yuki $ej/yuki.sculta h_yuki 14"; echo "entero iris $el/tres_iris.sculta h_azul 12"; echo "entero ryu $ej/ryu.sculta h_ryu 18"
  echo "entero mio $el/dos_mio.sculta h_bruja -12"; echo "entero haru $el/comet_haru.sculta h_gorro -12"; echo "entero kai $ej/kai.sculta h_kai -14"; echo "entero kenji $el/cuatro_kenji.sculta h_caballero -16"
  for r in 0 40 90 180; do echo "entero aoi $ej/aoi.sculta g_$r $r front@0,0,0.78,1.7 1360"; done
  echo "cara yuki $ej/yuki.sculta f_yuki smile 6"; echo "cara aoi $ej/aoi.sculta f_aoi laugh -8"; echo "cara ryu $ej/ryu.sculta f_ryu angry 8"; echo "cara mio $el/uno_mio.sculta f_cascos wink -8"
  echo "cara greta $el/dos_greta.sculta f_greta happy 8"; echo "cara noa $el/tres_noa.sculta f_zorro surprised -6"; echo "cara ren $el/dos_ren.sculta f_ren grin 8"; echo "cara vega $el/dos_vega.sculta f_kimono shy -8"
} | xargs -P4 -d '\n' -I{} bash -c '{}'
# La ropa: el mismo vestido en cinco telas y un mapa de tensión.
tela() { local t=$1; echo "t = character(\"woman\", [hair(\"long\", color=\"#3a2c34\"), eyes(\"gentle\"), wear(\"dress\", color=\"#7d3448\", hem=0.30, neckline=\"scoop\", sleeves=\"short\", fabric=\"$t\"), photo(background=\"#e9edf4\")], pose=\"relaxed\", rot=20)" > "$S/p/r_$t.sculta"; dibuja "r_$t" "front@0,0,0.86,1.86" 1100; }
export -f tela
echo 't = character("woman", [hair("long", color="#3a2c34"), eyes("gentle"), wear("shirt"), wear("pants"), photo(look="tension", background="#e9edf4")], pose="hips", rot=10)' > "$S/p/r_tension.sculta"
{ for t in silk cotton wool denim leather; do echo "tela $t"; done; echo "dibuja r_tension front@0,0,0.86,1.86 1100"; } | xargs -P4 -d '\n' -I{} bash -c '{}'
(cd "$S" && node fotos.mjs)
python3 - "$S" "$R/assets/moldir" <<'P'
import os, sys; from PIL import Image
S, out = sys.argv[1:]; os.makedirs(out, exist_ok=True)
t = [Image.open(f'{S}/p/r_{n}.png').convert('RGB') for n in ('silk', 'cotton', 'wool', 'denim', 'leather', 'tension')]
t = [i.crop((int(i.width * 0.25), 0, int(i.width * 0.75), i.height)) for i in t]
o = Image.new('RGB', (sum(i.width for i in t), t[0].height)); x = 0
for i in t: o.paste(i, (x, 0)); x += i.width
o.resize((o.width * 2 // 3, o.height * 2 // 3), 1).save(f'{S}/o_ropa.png')
for a, b in (('o_portada', 'cover'), ('o_hoja', 'sheet'), ('o_caras', 'expressions'), ('o_editor', 'editor'), ('o_ropa', 'clothes'), ('az_comet/sheet', 'random')):
    Image.open(f'{S}/{a}.png').convert('RGB').save(f'{out}/{b}.webp', quality=92, method=6); print(b, os.path.getsize(f'{out}/{b}.webp') // 1000, 'kB')
P
