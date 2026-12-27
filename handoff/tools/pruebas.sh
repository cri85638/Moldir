#!/usr/bin/env bash
# Corre las pruebas de Rust repartidas entre los procesadores, un proceso por prueba en los
# archivos lentos y uno por archivo en los demás, y dice cuáles fallan.
#   pruebas.sh [crate …]          (sin nada: todas)
#   LENTAS="character tools"      archivos que se reparten prueba a prueba
set -u
cd "$(dirname "$0")/../.."
OUT=${OUT:-$(mktemp -d)}; mkdir -p "$OUT"
LENTAS=${LENTAS:-"character tools sculta_anime"}
N=${N:-$(nproc)}
if [ $# -eq 0 ]; then WHICH=(--workspace); else WHICH=(); for c in "$@"; do WHICH+=(-p "$c"); done; fi
cargo test --profile ci "${WHICH[@]}" --no-run --message-format=json 2>"$OUT/build.txt" |
  python3 -c '
import json,sys
for l in sys.stdin:
    try: m=json.loads(l)
    except ValueError: continue
    if m.get("reason")=="compiler-artifact" and m.get("executable") and m["profile"]["test"]:
        print(m["target"]["name"], m["executable"], m["manifest_path"].rsplit("/",1)[0])
' | sort -u > "$OUT/list.txt"
if ! [ -s "$OUT/list.txt" ]; then tail -40 "$OUT/build.txt"; exit 1; fi
while read -r name exe dir; do
  case " $LENTAS " in
    *" $name "*) (cd "$dir" && "$exe" --list 2>/dev/null | sed -n 's/: test$//p') | while read -r t; do echo "$name|$exe|$dir|$t"; done ;;
    *) echo "$name|$exe|$dir|" ;;
  esac
done < "$OUT/list.txt" > "$OUT/jobs.txt"
one() {
  IFS='|' read -r name exe dir t <<<"$1"
  log="$OUT/$(echo "$(basename "$dir")-$name-$t" | tr -c 'A-Za-z0-9_\n-' '_').log"
  cd "$dir" || exit 1
  start=$(date +%s.%N)
  if [ -n "$t" ]; then CARGO_MANIFEST_DIR="$dir" "$exe" --exact "$t" --test-threads 1 >"$log" 2>&1; else CARGO_MANIFEST_DIR="$dir" "$exe" --test-threads 2 >"$log" 2>&1; fi
  code=$?
  printf '%s %6.1f %s %s\n' "$([ $code = 0 ] && echo ok || echo FALLA)" "$(echo "$(date +%s.%N) - $start" | bc)" "$(basename "$dir")/$name" "$t"
}
export -f one; export OUT
xargs -a "$OUT/jobs.txt" -d '\n' -P "$N" -I{} bash -c 'one "$1"' _ {} > "$OUT/result.txt"
grep -c '^ok' "$OUT/result.txt" | sed 's/$/ grupos bien/'
sort -k2 -rn "$OUT/result.txt" | head -5 | sed 's/^/  lento: /'
grep '^FALLA' "$OUT/result.txt"
grep -hE '^test .* FAILED$' "$OUT"/*.log | sort -u
echo "registros en $OUT"
! grep -q '^FALLA' "$OUT/result.txt"
