#!/bin/bash
# hojas.sh base part view  -> renders every word of a part (eyes|iris|brows|lashes) and prints name=label pairs.   EXTRA="| iris sky"
S=__S__; base=$1; part=$2; shift 2
words=$(python3 -I - "$part" <<'P'
import re,sys
r='__REPO__/crates/sculta-anime/src/'
e=open(r+'eyes.rs').read(); l=open(r+'lashes.rs').read()
f={'eyes':lambda:re.findall(r'^    (?:shape|inked)\("(\w+)"',e,re.M),'lashes':lambda:['natural']+re.findall(r'Ink \{ name: "(\w+)"',l),
 'iris':lambda:re.findall(r'^    \("(\w+)", 0x',e,re.M),'brows':lambda:re.findall(r'^    \("(\w+)", \[',e,re.M)}
print(*f[sys.argv[1]]())
P
)
out=h_${part}_$base; mkdir -p $S/$out; : > $S/lab/$out.txt
for w in $words; do echo "$w $base | ${PRE:-nose} | $part $w ${EXTRA}" >> $S/lab/$out.txt; done
cd $S/lab && cargo build --release 2>&1 | grep -E "^(warning|error)" -A6 | head -30
./target/release/lab $out.txt ../$out "$@" || exit 1
for w in $words; do printf "%s=%s " $w $w; done > $S/$out/names
