#!/usr/bin/env python3
"""De los puntos de baile.json a giros de hueso: python3 giros.py baile.json reposo.json salida.json

reposo.json: sitio de cada hueso humanoide en reposo (metros), de un .vrm. La salida guarda por cuadro el
sitio de la cadera (en largos de pierna) y el giro local de cada hueso normalizado (cuaternion x, y, z, w,
por 10000). Necesita numpy.
"""
import json, sys
import numpy as np

norm = lambda v: v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-9)
cross = np.cross
dot = lambda a, b: (a * b).sum(-1, keepdims=True)
step = lambda a, b, t: (lambda k: k * k * (3 - 2 * k))(np.clip((t - a) / (b - a), 0, 1))


def smooth(a, s):
    r = int(3 * s + 1)
    k = np.exp(-0.5 * (np.arange(-r, r + 1) / s) ** 2)
    k /= k.sum()
    p = np.pad(a, [(r, r)] + [(0, 0)] * (a.ndim - 1), mode="edge")
    return np.apply_along_axis(lambda c: np.convolve(c, k, "valid"), 0, p)


def frame(x, y):
    """Giro cuyas columnas son x (se respeta) e y lo mas cerca posible."""
    x = norm(x)
    y = norm(y - x * dot(y, x))
    return np.stack([x, y, cross(x, y)], -1)


T = lambda m: np.swapaxes(m, -1, -2)
turn = lambda m, v: np.einsum("...ij,...j->...i", m, v)


def quat(m):
    m = np.asarray(m)
    q = np.empty(m.shape[:-2] + (4,))
    tr = np.trace(m, axis1=-2, axis2=-1)
    for i in np.ndindex(tr.shape):
        a = m[i]
        k = np.argmax([a[0, 0], a[1, 1], a[2, 2], tr[i]])
        if k == 3:
            q[i] = [a[2, 1] - a[1, 2], a[0, 2] - a[2, 0], a[1, 0] - a[0, 1], 1 + tr[i]]
        else:
            j, l = (k + 1) % 3, (k + 2) % 3
            q[i][k] = 1 - tr[i] + 2 * a[k, k]
            q[i][j] = a[j, k] + a[k, j]
            q[i][l] = a[l, k] + a[k, l]
            q[i][3] = a[l, j] - a[j, l]
    q = norm(q)
    for f in range(1, len(q)):
        if (q[f] * q[f - 1]).sum() < 0:
            q[f] *= -1
    return q


def mat(q):
    x, y, z, w = np.moveaxis(norm(np.asarray(q, float)), -1, 0)
    return np.stack([np.stack([1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)], -1),
                     np.stack([2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)], -1),
                     np.stack([2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)], -1)], -2)


def part(m, k, most=None):
    """Una parte `k` de un giro, y como mucho `most` grados."""
    q = quat(m)
    q = np.where(q[..., 3:] < 0, -q, q)
    s = np.linalg.norm(q[..., :3], axis=-1)
    a = 2 * np.arctan2(s, q[..., 3]) * k
    if most is not None:
        a = np.radians(most) * np.tanh(a / np.radians(most))
    return mat(np.concatenate([norm(q[..., :3]) * np.sin(a / 2)[..., None], np.cos(a / 2)[..., None]], -1))


def main(points, rest, out):
    d = json.load(open(points))
    H = {k: np.array(v) for k, v in json.load(open(rest)).items()}
    n = {k: i for i, k in enumerate(d["articulaciones"])}
    P = smooth(np.array(d["milimetros"], float).reshape(-1, len(n), 3) / 1000, 0.8)
    # La camara miraba un poco hacia abajo: el suelo salia en cuesta.
    a = np.radians(9)
    P = P @ np.array([[1, 0, 0], [0, np.cos(a), np.sin(a)], [0, -np.sin(a), np.cos(a)]]) .T
    g = lambda k: P[:, n[k]]
    F = len(P)
    up = np.tile([0.0, 1, 0], (F, 1))
    mid = lambda k: 0.5 * (g(k + "_i") + g(k + "_d"))
    hip, chest = mid("cadera"), mid("hombro")
    spine = norm(chest - hip)

    def level(v, roll):
        """Quita la caida fija hacia un lado, visto el cuerpo de frente."""
        flat = np.hypot(v[:, 0], v[:, 2])
        e = np.arctan2(v[:, 1], flat) + np.radians(roll)
        return np.stack([v[:, 0], np.tan(e) * flat, v[:, 2]], -1)

    hx = smooth(norm(level(g("cadera_i") - g("cadera_d"), 3.5)), 2.0)
    cx = smooth(norm(level(g("hombro_i") - g("hombro_d"), 12)), 1.2)
    # La pelvis no se adelanta ni se atrasa mucho respecto al pecho.
    hx = norm(hx + 0.6 * cx)
    W = {}
    W["hips"] = frame(hx, norm(0.55 * up + 0.45 * spine))
    W["upperChest"] = frame(cx, spine)
    twist = T(W["hips"]) @ W["upperChest"]
    W["spine"], W["chest"] = W["hips"] @ part(twist, 0.35, 40), W["hips"] @ part(twist, 0.70, 60)
    W["upperChest"] = W["hips"] @ part(twist, 1.0, 75)
    # Cabeza: por las orejas y la nariz.
    ex = norm(level(g("oreja_i") - g("oreja_d"), 5))
    fz = norm(g("nariz") - mid("oreja"))
    hy = norm(cross(fz, ex))
    head = T(W["upperChest"]) @ frame(smooth(ex, 2.4), smooth(hy, 2.4))
    # Las orejas quedan mas altas que la nariz: lo normal es que mire al frente, un poco hacia abajo.
    fwd = turn(head, np.tile([0.0, 0, 1], (F, 1)))
    tilt = np.median(np.arctan2(fwd[:, 1], np.hypot(fwd[:, 0], fwd[:, 2]))) + np.radians(5)
    head = head @ np.array([[1, 0, 0], [0, np.cos(tilt), -np.sin(tilt)], [0, np.sin(tilt), np.cos(tilt)]])
    W["neck"], W["head"] = W["upperChest"] @ part(head, 0.4, 25), W["upperChest"] @ part(head, 1.0, 48)

    def two(root, joint, end, ax, bend, plain, least):
        """Dos huesos seguidos con una bisagra. `ax`: eje en reposo; `bend`: eje de la bisagra en reposo;
        `plain`: donde va la bisagra cuando el miembro esta recto."""
        a, b = norm(joint - root), norm(end - joint)
        h = cross(a, b)
        side = dot(h, plain)
        # Un doblez al reves es un error de profundidad: el miembro va recto.
        wrong = 1 - step(-0.25, 0.05, side) if least else np.zeros((F, 1))
        straight = norm(end - root)
        a, b = norm(a + (straight - a) * wrong), norm(b + (straight - b) * wrong)
        h = cross(a, b)
        s = np.linalg.norm(h, axis=-1, keepdims=True)
        k = step(0.10, 0.45, s) * (1 - wrong)
        hinge = smooth(norm(h) * k + norm(plain - a * dot(plain, a)) * (1.02 - k), 1.0)
        B = np.stack([ax, bend, np.cross(ax, bend)], -1)
        return frame(a, hinge) @ B.T, frame(b, hinge) @ B.T

    x, y, z = np.eye(3)
    # Sitios del tronco con la cadera en el origen, para que las manos no entren en el.
    S0 = {}
    S0["hips"] = np.zeros((F, 3))
    for b, q in (("spine", "hips"), ("chest", "spine"), ("upperChest", "chest"), ("neck", "upperChest"), ("head", "neck")):
        S0[b] = S0[q] + turn(W[q], H[b] - H[q])

    def outside(p, room):
        """Cuanto hay que mover un punto para que quede fuera del tronco y de la cabeza."""
        out = np.zeros((F, 3))
        # alto en reposo sobre la cadera, media anchura, delante, detras
        for b, lo, hi, w, fr, bk in (("hips", -0.16, 0.045, 0.185, 0.130, 0.150), ("spine", -0.02, 0.10, 0.150, 0.125, 0.115), ("chest", -0.02, 0.12, 0.150, 0.165, 0.110), ("upperChest", -0.03, 0.11, 0.150, 0.150, 0.110)):
            q = turn(T(W[b]), p + out - S0[b])
            deep = np.where(q[:, 2] > 0, fr, bk) + room
            e = np.sqrt((q[:, 0] / (w + room)) ** 2 + (q[:, 2] / deep) ** 2)
            on = step(lo - 0.03, lo, q[:, 1]) * (1 - step(hi, hi + 0.03, q[:, 1])) * (e < 1)
            k = (1 / np.maximum(e, 0.25) - 1) * on
            out += turn(W[b], np.stack([q[:, 0] * k, np.zeros(F), q[:, 2] * k], -1))
        q = p + out - S0["head"] - turn(W["head"], np.array([0, 0.10, 0.02]))
        l = np.linalg.norm(q, axis=1)
        out += norm(q) * np.maximum(0.125 + room - l, 0)[:, None]
        return out

    for s, e, f in (("left", "_i", 1.0), ("right", "_d", -1.0)):
        C = W["upperChest"]
        a = norm(g("codo" + e) - g("hombro" + e))
        # El hombro acompana al brazo que sube.
        lift = np.radians(24) * step(0.15, 0.95, a[:, 1:2])[:, 0] * f
        o, i = np.zeros(F), np.ones(F)
        W[s + "Shoulder"] = C @ np.stack([np.stack([np.cos(lift), -np.sin(lift), o], -1), np.stack([np.sin(lift), np.cos(lift), o], -1), np.stack([o, o, i], -1)], -2)
        ua, la = two(g("hombro" + e), g("codo" + e), g("muneca" + e), x * f, -y * f, turn(C, np.tile(-y * f * 0.6 - x * 0.8 * f * 0, (F, 1))) + 0 * a, False)
        # Fuera del cuerpo: la muneca se aparta y el codo se acomoda en su mismo plano.
        A, B = H[s + "LowerArm"] - H[s + "UpperArm"], H[s + "Hand"] - H[s + "LowerArm"]
        root_ = S0["upperChest"] + turn(C, H[s + "Shoulder"] - H["upperChest"]) + turn(W[s + "Shoulder"], H[s + "UpperArm"] - H[s + "Shoulder"])
        elbow = root_ + turn(ua, A)
        wrist = elbow + turn(la, B)
        palm = turn(la, x * f * 0.085)
        push = outside(wrist, 0.030)
        push = push + outside(wrist + push + palm, 0.030)
        # Tambien antes y despues, para que no de un tiron.
        push = smooth(push, 1.8) * 1.15
        goal = wrist + push
        a0, b0 = np.linalg.norm(A), np.linalg.norm(B)
        to = goal - root_
        L = np.clip(np.linalg.norm(to, axis=1), 0.10, (a0 + b0) * 0.995)
        u = norm(to)
        pole = elbow - root_
        pole = norm(pole - u * dot(pole, u))
        c = np.clip((a0 * a0 + L * L - b0 * b0) / (2 * a0 * L), -1, 1)[:, None]
        e2 = root_ + u * (a0 * c) + pole * (a0 * np.sqrt(1 - c * c))
        g2 = root_ + u * L[:, None]
        moved = step(0.001, 0.02, np.linalg.norm(push, axis=1, keepdims=True))[..., None]
        mixed = lambda m, d: np.where(moved > 0, frame(norm((1 - moved[..., 0]) * m[..., 0] + moved[..., 0] * norm(d) * f), m[..., 1]), m)
        ua, la = mixed(ua, e2 - root_), mixed(la, g2 - e2)
        W[s + "UpperArm"], W[s + "LowerArm"] = ua, la
        # La mano: a donde apuntan los nudillos y el canto; el antebrazo da la mitad del giro.
        tip = norm(0.5 * (g("indice" + e) + g("menique" + e)) - g("muneca" + e))
        edge = smooth(norm(g("indice" + e) - g("menique" + e)), 2.0)
        fore = norm(g("muneca" + e) - g("codo" + e))
        tip = norm(0.5 * tip + 0.5 * fore)
        hand = np.stack([norm(tip) * f, cross(norm(edge - tip * dot(edge, tip)), norm(tip) * f), norm(edge - tip * dot(edge, tip))], -1)
        rel = T(la) @ hand
        q = quat(rel)
        roll = 2 * np.arctan2(q[:, 0], q[:, 3])
        roll = smooth(np.unwrap(roll), 2.0)
        roll = (roll + np.pi) % (2 * np.pi) - np.pi
        roll = np.radians(80) * np.tanh(roll / np.radians(80))
        rx = lambda t: np.stack([np.stack([i, o, o], -1), np.stack([o, np.cos(t), -np.sin(t)], -1), np.stack([o, np.sin(t), np.cos(t)], -1)], -2)
        W[s + "LowerArm"] = la @ rx(0.5 * roll)
        W[s + "Hand"] = la @ rx(roll) @ part(T(rx(roll)) @ rel, 0.8, 38)
        ul, ll = two(g("cadera" + e), g("rodilla" + e), g("tobillo" + e), -y, x, turn(W["hips"], np.tile(x, (F, 1))), True)
        W[s + "UpperLeg"], W[s + "LowerLeg"] = ul, ll
        toe = smooth(norm(g("punta" + e) - g("talon" + e)), 1.5)
        foot = frame(ll[..., 0], cross(toe, ll[..., 0]))
        W[s + "Foot"] = ll @ part(T(ll) @ foot, 0.9, 42)

    PARENT = {"spine": "hips", "chest": "spine", "upperChest": "chest", "neck": "upperChest", "head": "neck"}
    for s in ("left", "right"):
        PARENT |= {s + "Shoulder": "upperChest", s + "UpperArm": s + "Shoulder", s + "LowerArm": s + "UpperArm", s + "Hand": s + "LowerArm", s + "UpperLeg": "hips", s + "LowerLeg": s + "UpperLeg", s + "Foot": s + "LowerLeg"}
    # La pierna del personaje, y su suela.
    leg = np.linalg.norm(H["leftLowerLeg"] - H["leftUpperLeg"]) + np.linalg.norm(H["leftFoot"] - H["leftLowerLeg"])
    own = np.mean([np.linalg.norm(g(a + e) - g(b + e), axis=1).mean() for a, b in (("cadera", "rodilla"), ("rodilla", "tobillo")) for e in ("_i", "_d")]) * 2
    ankle, planted = {}, {}
    root = hip.copy()
    root[:, [0, 2]] -= root[0, [0, 2]]
    root *= leg / own
    SOLE = {s: [np.array([0, -H[s + "Foot"][1], z]) for z in (-0.045, 0.06, 0.15)] for s in ("left", "right")}

    def reach(s, root):
        at = root + turn(W["hips"], H[s + "UpperLeg"] - H["hips"])
        at = at + turn(W[s + "UpperLeg"], H[s + "LowerLeg"] - H[s + "UpperLeg"])
        return at + turn(W[s + "LowerLeg"], H[s + "Foot"] - H[s + "LowerLeg"])

    def low(s, at):
        return np.min([(at + turn(W[s + "Foot"], p))[:, 1] for p in SOLE[s]], 0)

    # Cuanto levanta cada pie en el video, desde el suelo de ese momento.
    clear = {}
    for s, e in (("left", "_i"), ("right", "_d")):
        h = np.minimum(g("talon" + e)[:, 1], g("punta" + e)[:, 1])
        clear[s] = h
    ground = np.minimum(clear["left"], clear["right"])
    floor = smooth(np.array([np.percentile(ground[max(0, f - 20):f + 21], 25) for f in range(F)]), 6)
    air = np.maximum(ground - floor - 0.05, 0) * leg / own
    for s in clear:
        clear[s] = np.maximum(clear[s] - np.maximum(ground, 0), 0)
    # El detector exagera el salto: la camara lo ve acercarse.
    air = smooth(np.minimum(air, 0.17 * np.tanh(air / 0.17)), 1.0)
    # La cadera baja hasta que el pie mas bajo pisa.
    lows = np.minimum(low("left", reach("left", root)), low("right", reach("right", root)))
    root[:, 1] += smooth(-lows, 1.5) + air
    # Pies que pisan: quietos donde caen, con la rodilla resolviendo lo que falta.
    for s in ("left", "right"):
        at = reach(s, root)
        h = low(s, at)
        v = np.linalg.norm(np.gradient(smooth(at, 1.0), axis=0)[:, [0, 2]], axis=1) * 30
        on = (h < 0.045) & (v < 0.75) & (air < 0.02)
        goal, w = at.copy(), np.zeros(F)
        f = 0
        while f < F:
            if not on[f]:
                f += 1
                continue
            t = f
            while t < F and on[t]:
                t += 1
            if t - f >= 4:
                m = at[f:t].mean(0)
                goal[f:t, 0], goal[f:t, 2] = m[0], m[2]
                w[f:t] = 1
            f = t
        # Entra y sale del apoyo con suavidad, llevando el mismo desvio.
        off = goal - at
        off[:, 1] = 0
        off, soft = smooth(off * w[:, None], 1.6), smooth(w, 1.6)
        goal = np.where(w[:, None] > 0, goal, at + off)
        # Nunca bajo el suelo; donde pisa, justo encima.
        for _ in range(2):
            h = low(s, goal)
            goal[:, 1] -= np.where(h < 0, h, h * soft)
        goal = goal * 1.0
        hipj = root + turn(W["hips"], H[s + "UpperLeg"] - H["hips"])
        A, B = np.linalg.norm(H[s + "LowerLeg"] - H[s + "UpperLeg"]), np.linalg.norm(H[s + "Foot"] - H[s + "LowerLeg"])
        to = goal - hipj
        L = np.clip(np.linalg.norm(to, axis=1), abs(A - B) + 0.02, (A + B) * 0.998)
        u = norm(to)
        hinge = W[s + "UpperLeg"][..., 0]
        hinge = norm(hinge - u * dot(hinge, u))
        fwd = cross(hinge, -u) * -1
        fwd = np.where(dot(fwd, turn(W[s + "UpperLeg"], np.tile(z, (F, 1)))) < 0, -fwd, fwd)
        c = np.clip((A * A + L * L - B * B) / (2 * A * L), -1, 1)[:, None]
        knee = hipj + u * (A * c) + fwd * (A * np.sqrt(1 - c * c))
        foot = hipj + u * L[:, None]
        down = lambda a, b: np.stack([hinge, -norm(b - a), cross(hinge, -norm(b - a))], -1)
        # En reposo los huesos de la pierna no caen del todo rectos.
        ra, rb = norm(H[s + "LowerLeg"] - H[s + "UpperLeg"]), norm(H[s + "Foot"] - H[s + "LowerLeg"])
        rest = lambda r: np.stack([x_ := norm(x - r * (x @ r)), -r, np.cross(x_, -r)], -1)
        W[s + "UpperLeg"], W[s + "LowerLeg"] = down(hipj, knee) @ rest(ra).T, down(knee, foot) @ rest(rb).T
        ankle[s] = foot
        planted[s] = w > 0
        # Pie plano donde pisa.
        flat_x = norm(np.stack([W[s + "Foot"][:, 0, 0], np.zeros(F), W[s + "Foot"][:, 2, 0]], -1))
        flat = frame(flat_x, up)
        W[s + "Foot"] = W[s + "Foot"] @ part(T(W[s + "Foot"]) @ flat, 0.8 * soft)
    res = {"hips": quat(W["hips"])}
    for b, p in PARENT.items():
        res[b] = quat(T(W[p]) @ W[b])
    for b in res:
        res[b] = norm(smooth(res[b], 0.7))
    move = root - np.array([0, H["hips"][1], 0])
    move[:, [0, 2]] -= move[:, [0, 2]].mean(0)
    names = list(res)
    json.dump({"fps": d["cuadros_por_segundo"], "leg": round(float(leg), 4), "bones": names, "move": np.round(move / leg * 10000).astype(int).ravel().tolist(), "turn": np.round(np.concatenate([res[b] for b in names], 1) * 10000).astype(int).ravel().tolist()}, open(out, "w"), separators=(",", ":"))
    # Informe
    for s in ankle:
        v = np.linalg.norm(np.gradient(ankle[s], axis=0)[:, [0, 2]], axis=1) * 30
        h = low(s, ankle[s])
        p = planted[s]
        print(s, "pisa %.0f%% del tiempo; patina %.0f mm/s (mediana), %.0f (p90); suela mas baja %.0f mm" % (100 * p.mean(), 1000 * np.median(v[p]), 1000 * np.percentile(v[p], 90), 1000 * h.min()))
    print("salto mas alto %.0f mm; cadera entre %.0f y %.0f mm" % (1000 * air.max(), 1000 * root[:, 1].min(), 1000 * root[:, 1].max()))


if __name__ == "__main__":
    main(*sys.argv[1:4])
