#!/bin/bash
# medir.sh  -> reescribe los .vrm, mide todos los peinados y saca tiras de S/m.png de $1 ("long,bob")
S=__S__; cd /; $S/tools/vrms.sh || exit 1
for g in ${G:-"bob,short,long,hime" "wavy,spiky,messy" "ponytail,twin,lowtwin,buns"}; do node $S/tools/choque.mjs $S/ha $g ${ACTOS:-girar,cabeza,asentir,caminar,saltar,brazos,agacharse}; done
T=${TIRAS:-"girar:0.1:0.14,cabeza:0.6:0.15,saltar:0.3:0.12,asentir:0.2:0.3"}; node $S/tools/tira.mjs $S/ha $1 "$T" 7 ${ANG:-20}; L=(); for n in ${1//,/ }; do for x in ${T//,/ }; do k=${x%%:*}; for i in 0 1 2 3 4 5 6; do L+=("$n $k:$S/tira/${n}_${k}_$i.png"); done; L+=(/); done; done; python3 -I $S/tools/grid.py $S/m.png ${CELL:-300} "${L[@]}"
