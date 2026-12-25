#!/bin/bash
# pruebas_partes.sh [filtros...]   compila una vez y pasa las pruebas de personajes (todas, o las que contengan un filtro); solo dice lo que falla
cd __REPO__; cargo test --no-run -p sculta-anime --test character --config 'profile.test.opt-level=2' --config 'profile.dev.opt-level=2' 2>&1 | grep -E "^error|^warning: unused" -A6
T=$(ls -t target/debug/deps/character-* | grep -v '\.d$' | head -1); $T "$@" 2>&1 | grep -E "panicked|FAILED|test result" -A1
