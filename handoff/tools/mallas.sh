#!/bin/bash
# mallas.sh "nombres" alto tam "angulos" salida.png [ALTO]   solo malla, nuestros (ya/N_man.vrm) y ref (fem|masc)
S=__S__; cd $S; c=(); for n in $1; do case $n in fem|masc) f=vrm-samples/vroid/${n}_vroid.vrm;; *) f=ya/${n}_man.vrm;; esac; node tools/malla.mjs $f ml/$n $2 $3 "$4" 60 1400 & c+=("$n=ml/$n"); done; wait
a=$(for x in ${4//,/ }; do u=0; [[ $x == *^* ]] && u=${x#*^}; echo -n "$x:m_${x%^*}_$u,"; done); python3 -I tools/pares.py $5 "" ${ALTO:-620} "${a%,}" "${c[@]}"
