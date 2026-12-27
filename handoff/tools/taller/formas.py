"""formas.py a.vrm b.vrm …: which expressions differ between pairs of files, and whether anything else does."""
import json, struct, sys
def read(f):
    b = open(f, 'rb').read(); n = struct.unpack('<I', b[12:16])[0]; j = json.loads(b[20:20 + n]); return j, b[28 + n:]
def acc(j, B, i):
    x = j['accessors'][i]; out = [json.dumps({k: v for k, v in x.items() if k not in ('bufferView', 'sparse')})]
    for v in [x.get('bufferView')] + ([x['sparse']['indices']['bufferView'], x['sparse']['values']['bufferView']] if 'sparse' in x else []):
        if v is not None: w = j['bufferViews'][v]; out.append(B[w.get('byteOffset', 0):w.get('byteOffset', 0) + w['byteLength']])
    return out
names, other = set(), set()
for f, g in zip(sys.argv[1::2], sys.argv[2::2]):
    (a, A), (b, B) = read(f), read(g)
    for k in a:
        if k not in ('accessors', 'bufferViews', 'buffers', 'meshes', 'extensions', 'images', 'skins') and a[k] != b.get(k): other.add(k)
    for x, y in zip(a['meshes'], b['meshes']):
        for p, q in zip(x['primitives'], y['primitives']):
            for k in p['attributes']:
                if acc(a, A, p['attributes'][k]) != acc(b, B, q['attributes'][k]): other.add(f"{x['name']} {k}")
            # A piece names only the expressions that move it: they are matched by name.
            s, t = ({n: q for n, q in zip(m.get('extras', {}).get('targetNames', []) or map(str, range(999)), r.get('targets', []))} for m, r in ((x, p), (y, q)))
            for n in set(s) | set(t):
                if n not in s or n not in t or any(acc(a, A, s[n][k]) != acc(b, B, t[n][k]) for k in s[n]): names.add(f"{n} ({x['name']})")
    for x, y in zip(a['images'], b['images']):
        if [A[a['bufferViews'][x['bufferView']].get('byteOffset', 0):][:a['bufferViews'][x['bufferView']]['byteLength']]] != [B[b['bufferViews'][y['bufferView']].get('byteOffset', 0):][:b['bufferViews'][y['bufferView']]['byteLength']]]: other.add('imagen ' + x['name'])
print('gestos distintos:', ', '.join(sorted(map(str, names))) or 'ninguno'); print('lo demás distinto:', ', '.join(sorted(other)) or 'nada')
