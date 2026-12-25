#!/bin/bash
# cp.sh vista "woman man" [salida]   compila, saca los maniquies y los pone junto a los profesionales: todo torso cadera pierna mano pie
S=__S__; cd $S/lab; cargo build --release 2>&1 | grep -E "^(error|warning)" -A9 | head -40; [ ${PIPESTATUS[0]} -eq 0 ] || exit 1
o=${3:-ya}; MAN=1 MANVRM=1 ONLY=${2// /,} ./target/release/lab ${CAST:-bodies.txt} ../$o || exit 1; cd $S
for n in $2; do (SOLO=$1 node tools/cuerpo.mjs $o/${n}_man.vrm $o/$n
case $n in man|boy) r=masc;; *) r=fem;; esac
A="frente:$1_0,45°:$1_45,perfil:$1_90,espalda 45°:$1_135,espalda:$1_180"; [ $1 = mano ] && A="brazo:brazo_frente,brazo desde arriba:brazo_arriba,dorso:mano_dorso,palma:mano_palma,canto:mano_canto,oblicua:mano_oblicua"; [ $1 = pie ] && A="frente:pie_0,45°:pie_45,perfil:pie_90,espalda:pie_180"
python3 -I tools/pares.py $o/${n}_$1.png "$1 $n" ${ALTO:-380} "$A" "NUESTRO=$o/$n" "PROFESIONAL=cp/$r") & done; wait
