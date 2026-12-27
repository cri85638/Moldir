#!/usr/bin/env bash
# guardar.sh  -> copia estas pruebas a handoff/tools/taller con las rutas cambiadas por sus marcas
S=__S__; R=__REPO__; u=__; cd "$S/tools/taller" && for f in *.* ref/*; do sed "s#$S#${u}S${u}#g; s#$R#${u}REPO${u}#g" "$f" > "$R/handoff/tools/taller/$f"; done; chmod +x "$R"/handoff/tools/taller/*.sh
