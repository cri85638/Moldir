#!/usr/bin/env bash
# todas.sh  -> pasa todas las pruebas de uso sobre la página que esté en __S__/e/editor.html, tres a la vez, y dice cómo acaba cada una
cd __S__/tools/taller; mkdir -p ../../e/todas
printf '%s\n' "pages" "postura" "pelo" "pinta" "foto" "movil" "todo" "resto" "plano" "archivos" "playa" "mar girl" "mar boy" "mar woman" "mar man" "borrador" "traje woman" "traje man" "huecos" "grosor" "separado" "nova" "mal" "moves" "antes" "fino" "asoma woman 0,3,7" "nada cara girl" "nada pelo girl" "nada ropa,accesorios woman" "nada cuerpo,look boy" | xargs -P 3 -I{} bash -c 'n=$(echo "$1" | tr -c "a-z\n" _); set -- $1; m=$1; shift; timeout 900 node $m.mjs "$@" > ../../e/todas/$n.txt 2>&1; echo "$? $n: $(tail -1 ../../e/todas/$n.txt | cut -c1-150)"' _ {}
grep -l "CONSOLA\|ERROR\|DISTINTO\|VISOR\|MAL \|FALLA" ../../e/todas/*.txt
