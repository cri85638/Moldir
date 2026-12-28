"""Mide con la misma prueba el cuerpo de anime-body y el nuestro. Solo números: no dibuja nada.

  python medir.py CARPETA torsion     grosor que conserva el brazo al torcerse
  python medir.py CARPETA dobla       codo y rodilla
  python medir.py CARPETA baile       piel aplastada en nuestro baile
  python medir.py CARPETA arreglo     lo mismo en nuestro cuerpo con huesos de ayuda, solo en memoria
  python medir.py CARPETA cintas      contornos en centímetros y cuánto cambia cada medida
  python medir.py CARPETA cintas a.glb b.glb   también los de archivos .glb guardados con anime-body
  python medir.py CARPETA todo

CARPETA es la que deja preparar.mjs. Necesita numpy.
Los huesos de ayuda siguen el reparto de body_gen/src/twist.rs de anime-body (Apache License 2.0,
Copyright 2026 The anime-body authors), escrito aquí de nuevo y simplificado.
"""
import json, struct, sys
from pathlib import Path
import numpy as np

HERE = Path(__file__).resolve().parent
DANCE = HERE.parents[1] / 'extras/anime-editor/dance.json'
SIDES = ('left', 'right')


class Tables:
    """body_gen.bin leído como datos."""
    def __init__(self, path):
        self.b = Path(path).read_bytes()
        assert self.b[:8] == b'BODYGEN1', 'no es body_gen.bin'
        self.t = {}
        for i in range(struct.unpack_from('<I', self.b, 12)[0]):
            h = self.b[16 + 64 * i:80 + 64 * i]
            self.t[h[:32].split(b'\0')[0].decode()] = struct.unpack_from('<IIQQ', h, 32)

    def __getitem__(self, name):
        kind, c, r, at = self.t[name]
        a = np.frombuffer(self.b, ['u1', '<u4', '<f4', '<f8'][kind], c * r, at)
        return a.reshape(r, c) if c > 1 else a

    def names(self, name): return bytes(self[name]).decode().split('\n')


class Gltf:
    def __init__(self, path):
        b = Path(path).read_bytes(); n, = struct.unpack_from('<I', b, 12)
        self.j = json.loads(b[20:20 + n]); self.B = b[28 + n:]
        self.up = {c: i for i, nd in enumerate(self.j['nodes']) for c in nd.get('children', [])}

    def read(self, i):
        a = self.j['accessors'][i]; v = self.j['bufferViews'][a['bufferView']]
        d = np.dtype({5126: '<f4', 5125: '<u4', 5123: '<u2', 5121: 'u1'}[a['componentType']]); c = {'SCALAR': 1, 'VEC2': 2, 'VEC3': 3, 'VEC4': 4}[a['type']]
        at, size = v.get('byteOffset', 0) + a.get('byteOffset', 0), d.itemsize * c; step = v.get('byteStride') or size
        raw = np.frombuffer(self.B, 'u1', (a['count'] - 1) * step + size, at)
        return np.lib.stride_tricks.as_strided(raw, (a['count'], size), (step, 1)).copy().view(d).reshape(a['count'], c)

    def world(self, i):
        p = np.zeros(3)
        while i is not None: p = p + np.array(self.j['nodes'][i].get('translation', [0, 0, 0]), float); i = self.up.get(i)
        return p


def rot(axis, degrees):
    a = np.array(axis, float); a /= np.linalg.norm(a); t = np.radians(degrees)
    K = np.array([[0, -a[2], a[1]], [a[2], 0, -a[0]], [-a[1], a[0], 0]])
    return np.eye(3) + np.sin(t) * K + (1 - np.cos(t)) * K @ K


def roll(R):
    """Grados que gira R alrededor de x, el eje del brazo."""
    w = np.sqrt(max(0, 1 + np.trace(R))) / 2; x = (R[2, 1] - R[1, 2]) / (4 * w) if w > 1e-6 else 1.0
    return (np.degrees(2 * np.arctan2(x, w)) + 180) % 360 - 180


class Body:
    """Puntos P, triángulos T, huesos (names, parent, place) y sus pesos. follow: hueso que copia una parte del giro de otro."""
    def bone(self, name): return self.names.index(name)
    def at(self, name): return self.place[self.bone(name)]

    def add(self, name, parent, of, share):
        self.names.append(name); self.parent.append(parent); self.place = np.vstack([self.place, self.place[parent]])
        self.follow[len(self.names) - 1] = (of, share); return len(self.names) - 1

    def ready(self):
        self.order, left = [], set(range(len(self.names)))
        while left:
            for i in sorted(left):
                if self.parent[i] < 0 or self.parent[i] in self.order: self.order.append(i); left.discard(i)
        return self

    def pose(self, turn, helpers=True):
        n = len(self.names); R, t = [None] * n, [None] * n
        for i in self.order:
            own = turn.get(self.names[i], np.eye(3)); f = self.follow.get(i)
            if f and helpers: own = rot([1, 0, 0], roll(turn.get(self.names[f[0]], np.eye(3))) * f[1])
            Rp, tp = (R[self.parent[i]], t[self.parent[i]]) if self.parent[i] >= 0 else (np.eye(3), np.zeros(3))
            R[i] = Rp @ own; t[i] = Rp @ self.place[i] + tp - R[i] @ self.place[i]
        R, t = np.array(R), np.array(t)
        return ((np.einsum('nkij,nj->nki', R[self.idx], self.P) + t[self.idx]) * self.w[..., None]).sum(1)

    def helped(self, steps, forearm=True, less=0.0):
        """Reparte el giro del brazo entre huesos de ayuda, en `steps` pasos."""
        N, extra = steps, []
        for side in SIDES:
            for limb, nxt, a, e, copies in [('UpperArm', 'LowerArm', -.04, .65, False)] + ([('LowerArm', 'Hand', .05, 1., True)] if forearm else []):
                own, of = self.bone(side + limb), self.bone(side + nxt)
                if copies and side + 'LowerArmTwist' in self.names: self.idx[self.idx == self.bone(side + 'LowerArmTwist')] = own
                back = [self.add(f'{side}{limb}Swing{i + 1}', own, own, i / N - 1) for i in range(N)]
                copy = [self.add(f'{side}{limb}Twist{i}', back[i] if i < N else own, of, i / N) for i in range(1, N + 1)] if copies else []
                bone = (lambda s: back[0] if s == 0 else copy[s - 1]) if copies else (lambda s: back[s] if s < N else own)
                o = self.place[own]; al = self.place[of] - o
                for c in range(self.idx.shape[1]):
                    rows = np.where((self.idx[:, c] == own) & (self.w[:, c] > 0))[0]; arm = self.P[rows] - o; x = arm @ al / (al @ al)
                    off = arm - x[:, None] * al; behind = np.minimum(off[:, 2], 0) ** 2 / np.maximum((off ** 2).sum(1), 1e-18)
                    left = np.clip((e - x) / (e - a), 0, 1); eased = np.where(left < .5, left * left, left - .25) / .75
                    at = N * (1 - (left if copies else eased)) * (1 - (less if copies else 0) * behind * np.clip((x - .6) / .4, 0, 1))
                    for r, s in zip(rows, at):
                        low = int(s); part = s - low; w = self.w[r, c]
                        self.idx[r, c] = bone(low); self.w[r, c] = w * (1 - part); extra.append((r, bone(min(low + 1, N)), w * part))
        rows = [[] for _ in self.P]
        for r, i, w in extra: rows[r].append((i, w))
        m = max(map(len, rows)); I, W = np.zeros((len(rows), m), int), np.zeros((len(rows), m))
        for r, l in enumerate(rows):
            for k, (i, w) in enumerate(l): I[r, k], W[r, k] = i, w
        self.idx, self.w = np.hstack([self.idx, I]), np.hstack([self.w, W]); return self.ready()


def theirs(folder):
    """El cuerpo estándar de anime-body, sin ejecutar su programa."""
    t = Tables(folder / 'body_gen.bin'); b = Body(); b.label = 'anime-body'; n = int(t['points_70k'][0]); k = t.names('part_name').index('body'); cut = t['parts_70k']
    b.P = t['points'][:n].astype(float); b.T = t['triangles_70k'][cut[k]:cut[k + 1]].astype(int); b.names = t.names('bone_name'); b.place = t['bone_place'].copy()
    b.parent = [-1 if p == i else int(p) for i, p in enumerate(t['bone_parent'])]; b.idx = t['bone_index'][:n].astype(int); b.w = t['bone_weight'][:n].astype(float); b.follow = {}
    return b.helped(6, less=.15)


def file(path, material='body'):
    """Un .vrm nuestro, o un .glb guardado con anime-body (material 'skin_body')."""
    g = Gltf(path); j = g.j; b = Body(); b.label = Path(path).stem; b.follow = {}
    ours = [(nd, p) for nd in j['nodes'] if 'mesh' in nd for p in j['meshes'][nd['mesh']]['primitives'] if j['materials'][p['material']].get('name') in (material, 'skin_body')]
    node, prim = ours[0]; joints = j['skins'][node['skin']]['joints']; ix = {n: i for i, n in enumerate(joints)}
    human = {h['node']: k for k, h in j.get('extensions', {}).get('VRMC_vrm', {}).get('humanoid', {}).get('humanBones', {}).items()}
    b.names = [human.get(n, j['nodes'][n].get('name')) for n in joints]; b.parent = [ix.get(g.up.get(n), -1) for n in joints]; b.place = np.array([g.world(n) for n in joints])
    at = prim['attributes']; b.P = g.read(at['POSITION']).astype(float); b.idx = g.read(at['JOINTS_0']).astype(int); b.w = g.read(at['WEIGHTS_0']).astype(float); b.w /= b.w.sum(1, keepdims=True)
    b.T = g.read(prim['indices']).reshape(-1, 3).astype(int)
    for i, n in enumerate(joints):
        c = j['nodes'][n].get('extensions', {}).get('VRMC_node_constraint', {}).get('constraint', {}).get('roll') or j['nodes'][n].get('extras', {}).get('twist')
        if c: b.follow[i] = (ix[c['source']], c['weight'])
    return b.ready()


def section(P, T, o, n, near):
    """Área que encierra la malla donde la corta el plano que pasa por o, a menos de near de o."""
    n = n / np.linalg.norm(n); d = (P - o) @ n; above = (d[T] > 0).sum(1); T = T[(above == 1) | (above == 2)]; T = T[np.linalg.norm(P[T].mean(1) - o, axis=1) < near]
    u = np.cross(n, [.3, .5, .81]); u /= np.linalg.norm(u); v = np.cross(n, u); total = 0
    for dd, q in zip(d[T], P[T]):
        e = []
        for a, c in ((0, 1), (1, 2), (2, 0)):
            if (dd[a] > 0) != (dd[c] > 0): e.append((q[a] + dd[a] / (dd[a] - dd[c]) * (q[c] - q[a]) - o, dd[a] > 0))
        (p, first), (r, _) = e
        if not first: p, r = r, p
        total += ((p @ u) * (r @ v) - (p @ v) * (r @ u)) / 2
    return abs(total)


def torsion(folder):
    X = [1, 0, 0]
    for b in (theirs(folder), file(folder / 'base.vrm')):
        sh, el, wr = b.at('leftUpperArm'), b.at('leftLowerArm'), b.at('leftHand'); print('==', b.label, len(b.T), 'triángulos')
        for title, bone, g, a, z in [('mano 90', 'leftHand', 90, el, wr), ('mano 120', 'leftHand', 120, el, wr), ('antebrazo 80', 'leftLowerArm', 80, sh + .6 * (el - sh), el + .6 * (wr - el)), ('brazo 60', 'leftUpperArm', 60, sh + .1 * (el - sh), el), ('brazo 90', 'leftUpperArm', 90, sh + .1 * (el - sh), el)]:
            Q = b.pose({bone: rot(X, g)}); r = [section(Q, b.T, a + s * (z - a), z - a, .1) / section(b.P, b.T, a + s * (z - a), z - a, .1) for s in np.linspace(0, 1, 14)]
            print('  %-13s conserva como mínimo el %.0f %% de su grosor' % (title, 100 * min(r)))


def bends(folder):
    for b in (theirs(folder), file(folder / 'base.vrm')):
        print('==', b.label)
        for title, bone, axis, before, after, near in [('codo', 'leftLowerArm', [0, -1, 0], 'leftUpperArm', 'leftHand', .11), ('rodilla', 'leftLowerLeg', [1, 0, 0], 'leftUpperLeg', 'leftFoot', .16)]:
            o = b.at(bone); a, c = b.at(before) - o, b.at(after) - o; a /= np.linalg.norm(a); c /= np.linalg.norm(c)
            for g in (60, 90, 130):
                R = rot(axis, g); Q = b.pose({bone: R}); out = -(a + R @ c); out /= np.linalg.norm(out); rest = np.cross(axis, c - a); rest /= np.linalg.norm(rest); rest = rest if rest @ out > 0 else -rest
                far = lambda P, d: max(((P - o) @ d)[np.linalg.norm(P - o - ((P - o) @ d)[:, None] * d, axis=1) < .02])
                print('  %-8s %3d  la punta sobresale %.0f mm; en reposo, %.0f' % (title, g, 1000 * far(Q, out), 1000 * far(b.P, rest)))


def dance():
    j = json.loads(DANCE.read_text()); names = j['bones']; q = np.array(j['turn'], float).reshape(-1, len(names), 4); q /= np.linalg.norm(q, axis=-1, keepdims=True); x, y, z, w = np.moveaxis(q, -1, 0)
    M = np.stack([1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w), 2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w), 2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)], -1).reshape(*x.shape, 3, 3)
    return names, M


def crushed(b, Q, o, near):
    """Parte de la piel, a menos de near de o, apretada a menos de la mitad de su ancho."""
    T = b.T[np.linalg.norm(b.P[b.T].mean(1) - o, axis=1) < near]; a, e = b.P[T[:, 1]] - b.P[T[:, 0]], b.P[T[:, 2]] - b.P[T[:, 0]]; n = np.cross(a, e); A = np.linalg.norm(n, axis=1) / 2; ok = A > 1e-10; T, a, e, n, A = T[ok], a[ok], e[ok], n[ok], A[ok]
    u = a / np.linalg.norm(a, axis=1, keepdims=True); v = np.cross(n / (2 * A)[:, None], u); D = np.stack([np.stack([(a * u).sum(1), (e * u).sum(1)], 1), np.stack([(a * v).sum(1), (e * v).sum(1)], 1)], 1)
    s = np.linalg.svd(np.stack([Q[T[:, 1]] - Q[T[:, 0]], Q[T[:, 2]] - Q[T[:, 0]]], 2) @ np.linalg.inv(D), compute_uv=False); return 100 * A[s[:, 1] < .5].sum() / A.sum()


def danced(b, title=None):
    names, M = dance(); out = []
    for side in SIDES:
        for f in M[::6]:
            Q = b.pose({n: f[i] for i, n in enumerate(names)}); out.append((crushed(b, Q, b.at(side + 'UpperArm'), .11), crushed(b, Q, b.at(side + 'LowerArm'), .08)))
    s, e = np.array(out).T; print('  %-38s hombro: media %.1f %%, peor %.1f %%   codo: media %.1f %%, peor %.1f %%' % (title or b.label, s.mean(), s.max(), e.mean(), e.max()))


def dances(folder):
    names, M = dance()
    for side in SIDES:
        a = np.abs([roll(m) for m in M[:, names.index(side + 'UpperArm')]]); print(f'  {side}UpperArm se tuerce más de 45 grados en el {100 * (a > 45).mean():.0f} % del baile')
    print('  Piel apretada a menos de la mitad:')
    for b in (theirs(folder), file(folder / 'base.vrm')): danced(b)


def remedy(folder):
    danced(file(folder / 'base.vrm'), 'el nuestro, como está')
    for n in (2, 3, 6): danced(file(folder / 'base.vrm').helped(n, False), f'+ {n} huesos por brazo')
    danced(file(folder / 'base.vrm').helped(3), '+ 3 por brazo y 6 por antebrazo')


def round_of(q):
    """Largo de una cinta tensa alrededor de los puntos, en cm."""
    q = q[np.lexsort((q[:, 1], q[:, 0]))]; side = []
    for pts in (q, q[::-1]):
        h = []
        for p in pts:
            while len(h) > 1 and (h[-1][0] - h[-2][0]) * (p[1] - h[-2][1]) - (h[-1][1] - h[-2][1]) * (p[0] - h[-2][0]) <= 0: h.pop()
            h.append(p)
        side += h[:-1]
    h = np.array(side); return 100 * np.linalg.norm(h - np.roll(h, -1, 0), axis=1).sum()


def girths(b):
    P, T = b.P, b.T; sh, hip, knee, ankle, neck = b.at('leftUpperArm'), *(b.at(n)[1] for n in ('leftUpperLeg', 'leftLowerLeg', 'leftFoot', 'neck')); span = neck - hip
    def ring(y):
        d = P[:, 1] - y; q = []
        for a, c in ((0, 1), (1, 2), (2, 0)):
            i, k = T[:, a], T[:, c]; m = (d[i] > 0) != (d[k] > 0); i, k = i[m], k[m]; q.append((P[i] + (d[i] / (d[i] - d[k]))[:, None] * (P[k] - P[i]))[:, [0, 2]])
        return np.concatenate(q)
    trunk = lambda y: (lambda q: round_of(q[abs(q[:, 0]) < (.4 if y < sh[1] - .12 else 1.05 * abs(sh[0]))]))(ring(y))
    leg = lambda y: (lambda q: round_of(q[q[:, 0] > 0]))(ring(y))
    ys = np.linspace(hip, neck - .05, 60); g = np.array([trunk(y) for y in ys]); low = (ys > hip + .12 * span) & (ys < hip + .62 * span); wy = ys[low][g[low].argmin()]
    return {'pecho': g[(ys > wy + .12 * span) & (ys < hip + .8 * span)].max(), 'cintura': g[low].min(), 'cadera': max(trunk(y) for y in np.linspace(hip - .06, hip + .06, 15)), 'muslo': leg(hip - .22 * (hip - knee)), 'gemelo': max(leg(y) for y in np.linspace(ankle + .55 * (knee - ankle), ankle + .85 * (knee - ankle), 9)), 'hombros': 200 * sh[0]}


def tapes(folder, more=()):
    show = lambda n, g, base=None: print('  %-24s' % n, '  '.join('%s %.1f%s' % (k, v, '' if base is None else ' (%+.1f %%)' % (100 * (v / base[k] - 1))) for k, v in g.items()))
    t = girths(theirs(folder)); show('anime-body estándar', t)
    for f in more: show(Path(f).stem, girths(file(f)), t)
    base = girths(file(folder / 'base.vrm')); show('el nuestro', base)
    for f in sorted(folder.glob('*_*.vrm')): show(f.stem, girths(file(f)), base)


if __name__ == '__main__':
    if len(sys.argv) < 3: sys.exit(__doc__)
    folder, what, more = Path(sys.argv[1]), sys.argv[2], sys.argv[3:]
    jobs = {'torsion': torsion, 'dobla': bends, 'baile': dances, 'arreglo': remedy, 'cintas': lambda f: tapes(f, more)}
    for name in (jobs if what == 'todo' else [what]): print(f'\n{name.upper()}'); jobs[name](folder)
