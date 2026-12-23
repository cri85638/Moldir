"""People and animals for the MCP agent benchmark, graded by geometry instead of by a judge.

Each check reads the exported GLB and measures it: height, how many legs, arms or fingers a cut
plane meets, and which colours cover the surface. An agent can reach the result any way it likes.

  python3 bench/eval_mcp_ax.py --suite organic --self-test          # no API key needed
  python3 bench/eval_mcp_ax.py --suite organic --model anthropic/claude-opus-5.6
"""
from __future__ import annotations

import json
import struct
from dataclasses import dataclass
from pathlib import Path
from typing import Any, Callable, Dict, List, Sequence, Tuple

Vec = Tuple[float, float, float]
Call = Tuple[str, Dict[str, Any]]

SYSTEM_PROMPT_ORGANIC = (
    "You are a sculptor working through the Sculta MCP server (`eval`, `inspect`, `tx`, `export`). "
    "Read `inspect(topic=\"organic\")` first. Work in stages: proportions, then limbs and pose, then face "
    "and details, then colour. Render after each stage, look at the picture, and fix what is wrong before "
    "going on. Export the final files after your last edit and say in one or two sentences what you made."
)

_COMPONENTS = {5121: ("B", 1, 255.0), 5123: ("H", 2, 65535.0), 5125: ("I", 4, 1.0), 5126: ("f", 4, 1.0)}
_WIDTH = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}


@dataclass
class Figure:
    """Triangles of an exported scene in Sculta's own axes (Z up, facing -Y)."""

    points: List[Vec]
    colors: List[Vec]
    tris: List[Tuple[int, int, int]]

    @property
    def size(self) -> Vec:
        return tuple(max(p[k] for p in self.points) - min(p[k] for p in self.points) for k in range(3))  # type: ignore[return-value]

    def low(self, axis: int) -> float:
        return min(p[axis] for p in self.points)

    def outlines(self, axis: int, at: float, keep: Callable[[Vec], bool] = lambda _p: True) -> int:
        """How many separate closed outlines the plane `axis = at` cuts."""
        parent: Dict[Tuple[int, int], Tuple[int, int]] = {}

        def top(e: Tuple[int, int]) -> Tuple[int, int]:
            parent.setdefault(e, e)
            while parent[e] != e:
                parent[e] = parent[parent[e]]
                e = parent[e]
            return e

        for tri in self.tris:
            hit = []
            for a, b in ((tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])):
                pa, pb = self.points[a], self.points[b]
                if (pa[axis] < at) != (pb[axis] < at) and keep(pa):
                    hit.append((min(a, b), max(a, b)))
            if len(hit) == 2:
                parent[top(hit[0])] = top(hit[1])
        return len({top(e) for e in list(parent)})

    def share(self, like: Callable[[Vec], bool]) -> float:
        """Part of the surface vertices whose colour satisfies `like`."""
        return sum(map(like, self.colors)) / max(1, len(self.colors))


def _accessor(doc: Dict[str, Any], blob: bytes, index: int) -> List[Tuple[float, ...]]:
    acc = doc["accessors"][index]
    view = doc["bufferViews"][acc["bufferView"]]
    code, size, full = _COMPONENTS[acc["componentType"]]
    n = _WIDTH[acc["type"]]
    step = view.get("byteStride") or n * size
    start = view.get("byteOffset", 0) + acc.get("byteOffset", 0)
    scale = 1.0 / full if acc.get("normalized") else 1.0
    fmt = f"<{n}{code}"
    return [tuple(v * scale for v in struct.unpack_from(fmt, blob, start + i * step)) for i in range(acc["count"])]


def _place(node: Dict[str, Any], p: Sequence[float]) -> Vec:
    s = node.get("scale", (1.0, 1.0, 1.0))
    x, y, z = p[0] * s[0], p[1] * s[1], p[2] * s[2]
    qx, qy, qz, qw = node.get("rotation", (0.0, 0.0, 0.0, 1.0))
    tx, ty, tz = 2 * (qy * z - qz * y), 2 * (qz * x - qx * z), 2 * (qx * y - qy * x)
    x, y, z = x + qw * tx + qy * tz - qz * ty, y + qw * ty + qz * tx - qx * tz, z + qw * tz + qx * ty - qy * tx
    t = node.get("translation", (0.0, 0.0, 0.0))
    return (x + t[0], y + t[1], z + t[2])


def read_figure(path: Path) -> Figure:
    """Load a GLB written by Sculta. Vertices split for shading are joined again."""
    data = path.read_bytes()
    if data[:4] != b"glTF":
        raise ValueError(f"{path.name} is not a GLB")
    json_len = struct.unpack_from("<I", data, 12)[0]
    doc = json.loads(data[20 : 20 + json_len])
    blob = data[28 + json_len :]
    fig = Figure([], [], [])
    seen: Dict[Tuple[int, int, int, int], int] = {}

    def walk(index: int, above: List[Dict[str, Any]]) -> None:
        node = doc["nodes"][index]
        chain = [node, *above]
        for prim in doc["meshes"][node["mesh"]]["primitives"] if "mesh" in node else []:
            pos = _accessor(doc, blob, prim["attributes"]["POSITION"])
            tint = prim["attributes"].get("COLOR_0")
            colors = _accessor(doc, blob, tint) if tint is not None else [(1.0, 1.0, 1.0)] * len(pos)
            local = []
            for p, c in zip(pos, colors):
                q: Sequence[float] = p
                for n in chain:
                    q = _place(n, q)
                # glTF is Y-up and faces +Z.
                spot = (q[0], -q[2], q[1])
                key = (index, *(round(v * 1e5) for v in spot))
                if key not in seen:
                    seen[key] = len(fig.points)
                    fig.points.append(spot)
                    fig.colors.append((c[0], c[1], c[2]))
                local.append(seen[key])
            order = [int(i[0]) for i in _accessor(doc, blob, prim["indices"])] if "indices" in prim else list(range(len(pos)))
            for i in range(0, len(order) - 2, 3):
                a, b, c3 = (local[k] for k in order[i : i + 3])
                if len({a, b, c3}) == 3:
                    fig.tris.append((a, b, c3))
        for child in node.get("children", []):
            walk(child, chain)

    for root in doc["scenes"][doc.get("scene", 0)]["nodes"]:
        walk(root, [])
    return fig


@dataclass
class OrganicTask:
    task_id: str
    title: str
    prompt: str
    check: Callable[[Figure], List[str]]
    script: str

    def file(self, wd: Path) -> Path:
        return wd / "out" / f"{self.task_id}.glb"

    def full_prompt(self) -> str:
        return f"{self.prompt} Use metres. Export it to out/{self.task_id}.glb and a preview picture to out/{self.task_id}.png."

    def errors(self, wd: Path) -> List[str]:
        out = self.file(wd)
        missing = [f"missing {p.name}" for p in (out, out.with_suffix(".png")) if not p.is_file()]
        return missing or self.check(read_figure(out))

    def oracle(self, wd: Path) -> List[Call]:
        out = self.file(wd)
        args = {"code": self.script, "strict": True, "scene": True, "size": 256, "inline": False}
        return [("eval", {**args, "out": [str(out), str(out.with_suffix(".png"))]})]


def _expect(*rules: Tuple[bool, str]) -> List[str]:
    return [why for ok, why in rules if not ok]


def _reddish(c: Vec) -> bool:
    return c[0] > 0.25 and c[0] > 2.0 * c[1] and c[0] > 2.0 * c[2]


def _orange(c: Vec) -> bool:
    return c[0] > 0.3 and 0.12 * c[0] < c[1] < 0.75 * c[0] and c[2] < 0.6 * c[1] + 0.02


def _woman(f: Figure) -> List[str]:
    base = f.low(2)
    arm = [p for p in f.points if p[0] > 0.25 and p[2] > base + 1.45]
    return _expect(
        (1.62 < f.size[2] < 2.25, f"height {f.size[2]:.2f} m, expected about 1.70"),
        (f.outlines(2, base + 0.45) == 2, f"{f.outlines(2, base + 0.45)} outlines at the shins, expected two legs"),
        (len(arm) > 40, "the left hand (+X) is not raised above the shoulder"),
        (f.share(_reddish) > 0.05, f"only {f.share(_reddish):.0%} of the surface is red, expected a red shirt"),
    )


def _fox(f: Figure) -> List[str]:
    base = f.low(2)
    legs = f.outlines(2, base + 0.07)
    # The tail trails behind (+Y) everything else.
    back = max(p[1] for p in f.points)
    tail = [c for p, c in zip(f.points, f.colors) if p[1] > back - 0.07]
    pale = sum(min(c) > 0.45 for c in tail) / max(1, len(tail))
    return _expect(
        (0.35 < f.size[2] < 0.85, f"overall height {f.size[2]:.2f} m, expected 0.40 at the shoulder"),
        (f.size[1] > 0.7, f"length {f.size[1]:.2f} m is too short for a fox with its tail"),
        (legs == 4, f"{legs} outlines near the ground, expected four legs"),
        (f.share(_orange) > 0.35, f"only {f.share(_orange):.0%} of the surface is orange"),
        (pale > 0.5, "the tip of the tail is not white"),
    )


def _octopus(f: Figure) -> List[str]:
    base = f.low(2)
    cx = (max(p[0] for p in f.points) + min(p[0] for p in f.points)) / 2
    cy = (max(p[1] for p in f.points) + min(p[1] for p in f.points)) / 2
    reach = max(((p[0] - cx) ** 2 + (p[1] - cy) ** 2) ** 0.5 for p in f.points)
    # Count the arms where they are apart: triangles beyond 70 % of the reach, joined by corners.
    far = {i for i, p in enumerate(f.points) if ((p[0] - cx) ** 2 + (p[1] - cy) ** 2) ** 0.5 > 0.7 * reach}
    parent = {i: i for i in far}

    def top(i: int) -> int:
        while parent[i] != i:
            parent[i] = parent[parent[i]]
            i = parent[i]
        return i

    for a, b, c in f.tris:
        inside = [i for i in (a, b, c) if i in far]
        for i in inside[1:]:
            parent[top(inside[0])] = top(i)
    arms = len({top(i) for i in far})
    return _expect(
        (arms == 8, f"{arms} separate arm tips, expected eight"),
        (f.size[2] > 0.25 * max(f.size[0], f.size[1]), "there is no raised head"),
        (base > -0.05, f"the lowest point is at z={base:.2f}, expected it on the floor"),
    )


def _rider(f: Figure) -> List[str]:
    base = f.low(2)
    legs = f.outlines(2, base + 0.25)
    return _expect(
        (2.1 < f.size[2] < 3.1, f"overall height {f.size[2]:.2f} m, expected a rider on a 1.6 m horse"),
        (legs == 4, f"{legs} outlines near the ground, expected only the horse's four legs"),
        (f.size[1] > 1.9, f"length {f.size[1]:.2f} m is too short for a horse"),
    )


TASKS: List[OrganicTask] = [
    OrganicTask(
        "waving_woman",
        "Person with pose, hair and clothes",
        "Model a woman 1.70 m tall with a ponytail and a red shirt, waving with her raised left hand.",
        _woman,
        'woman = human(height=1.7, pose="wave", hair="ponytail", figure=0.8, top=(0.75, 0.1, 0.1))',
    ),
    OrganicTask(
        "red_fox",
        "Animal that is not one of the ready-made species",
        "Model a standing red fox, 0.40 m at the shoulder: orange coat, pointed ears, slim legs and a long bushy "
        "tail with a white tip.",
        _fox,
        '_fox = quadruped("dog", height=0.4, tail=0.4, ear=1.2, snout=1.1, color=(0.85, 0.38, 0.1), '
        "color2=(0.95, 0.93, 0.9), dark=(0.1, 0.07, 0.06))\n"
        "red_fox = sculpt(_fox + [limb([(0,0.23,0.34,0.03),(0,0.36,0.32,0.05),(0,0.52,0.33,0.055),(0,0.66,0.36,0.012)], "
        "k=0.02, color=(0.85,0.38,0.1), tag=\"tail\"), paint(blob(0.12, at=(0,0.70,0.36)), color=(0.95,0.94,0.92), on=\"tail\")])",
    ),
    OrganicTask(
        "octopus",
        "Creature built from nothing",
        "Model an octopus resting on the sea floor (z = 0): a big rounded head with two eyes, and eight separate arms "
        "that taper to their tips and spread evenly around it.",
        _octopus,
        "_arm = [limb([(0.05*cos(a),0.05*sin(a),0.10,0.05),(0.2*cos(a),0.2*sin(a),0.05,0.035),"
        "(0.36*cos(a+0.15),0.36*sin(a+0.15),0.03,0.02),(0.5*cos(a+0.05),0.5*sin(a+0.05),0.02,0.008)], k=0.04) "
        "for a in [pi*(i+0.5)/4 for i in range(8)]]\n"
        "octopus = sculpt([blob(0.12,0.14,0.15, at=(0,0.03,0.24), k=0.06)] + _arm + "
        "[blob(0.022, at=(0.07,-0.09,0.24), k=0.004, color=(0.95,0.85,0.4)), "
        "blob(0.022, at=(-0.07,-0.09,0.24), k=0.004, color=(0.95,0.85,0.4))], color=(0.75,0.3,0.25))",
    ),
    OrganicTask(
        "horse_rider",
        "Two figures that have to fit together",
        "Model a horse 1.60 m at the withers with an adult sitting on its back, legs hanging down on both sides.",
        _rider,
        'horse = quadruped("horse")\n'
        "rider = place(human(leg_l=(48,24,62), leg_r=(48,24,62), arm_l=(38,6,42), arm_r=(38,6,42)), at=(0,0.05,0.72))",
    ),
]


if __name__ == "__main__":
    # A checker that accepts a crate would accept anything.
    corners = [(x, y, z) for x in (-0.5, 0.5) for y in (-0.5, 0.5) for z in (0.0, 1.7)]
    quads = [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)]
    crate = Figure(corners, [(0.8, 0.1, 0.1)] * 8, [t for a, b, c, d in quads for t in ((a, b, c), (a, c, d))])
    assert crate.outlines(2, 0.5) == 1
    for task in TASKS:
        assert task.check(crate), f"{task.task_id} accepts a crate"
    print("OK organic_tasks")
