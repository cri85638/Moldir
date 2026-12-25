#!/bin/bash
# cerca.sh "nombres" alto tam "angulos" [brazo] [salida]  primeros planos grandes en ya/cerca.png (sin compilar)
S=__S__; cd $S; c=(); for n in $1; do node tools/cerca.mjs ya/${n}_man.vrm ya/$n $2 $3 "$4" ${5:-60} & c+=("$n=ya/$n"); done; wait
a=$(for x in ${4//,/ }; do u=0; [[ $x == *^* ]] && u=${x#*^}; echo -n "$x:z_${x%^*}_$u,"; done); python3 -I tools/pares.py ${6:-ya/cerca.png} "" ${ALTO:-520} "${a%,}" "${c[@]}"
