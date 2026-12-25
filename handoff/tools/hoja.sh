#!/bin/bash
# hoja.sh salida base parte cols celda y0 y1 "titulo"   (VIEW=ojo:0  EXTRA= PRE= SIZE=)
S=__S__; o=$1; base=$2; part=$3; shift 3
SIZE=${SIZE:-640} $S/tools/hojas.sh $base $part ${VIEW:-ojo:0} && python3 -I $S/tools/hoja.py $S/$o.png $S/h_${part}_$base ${CELL:-ojo_0_0} "$@" $(cat $S/lab/$part.lab)
