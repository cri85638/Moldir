"""guia.py: runs every call written in the anime guides, one character each, and names those the engine refuses."""
import re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
R = '__REPO__/'; KINDS = 'body head nose mouth eyes lashes iris brows mark hair bangs sidelocks hairback tails braids dye lock strand strands swing wear print layer brush erase blur bucket sticker tone toon expression joint reach photo file'.split()
def calls(t):
    out = []
    for m in re.finditer(r'(?<![\w.])(' + '|'.join(KINDS) + r')\(', t):
        i, deep, text = m.end(), 1, False
        while i < len(t) and deep: c = t[i]; text ^= c == '"'; deep += 0 if text else (c == '(') - (c == ')'); i += 1
        out.append(t[m.start():i])
    return out
seen, bad = [], 0
for f in ['skills/sculta-anime/references/parts.md', 'skills/sculta-anime/SKILL.md', 'AGENTS.md', 'README.md', 'docs/sculta-engine.md']:
    for c in calls(open(R + f).read()):
        # An outline of a call, such as `body(...)` or `wear("x", size=)`, is no example.
        if '...' in c or re.search(r'=\s*[,)]|\|', c) or c.endswith('()') or '\n' in c or (f, c) in seen: continue
        seen.append((f, c))
def run(fc):
    f, c = fc; k = c.split('(')[0]; first = 'layer("top"), ' if k in ('brush', 'erase', 'blur', 'bucket', 'sticker') else 'expression("nova", smile=1), ' if 'face="nova"' in c else ''
    who = 'man' if 'muscle' in c or 'strong' in c else 'woman'; r = subprocess.run([R + 'target/ci/sculta', 'eval', '--strict', '-'], input=f'a = character("{who}", [{first}{c}])\n', capture_output=True, text=True); t = r.stdout + r.stderr
    return f, c, t.strip().split('\n')[0] if 'ERR' in t else ''
with ThreadPoolExecutor(4) as pool:
    for f, c, e in pool.map(run, seen):
        if e: bad += 1; print(f'{f}: {c}\n    {e[:260]}')
print(len(seen), 'llamadas,', bad, 'no valen')
