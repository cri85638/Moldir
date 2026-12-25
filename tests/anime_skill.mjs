// The anime skill as a chat uses it: draws that repeat, recipes the engine takes, and a guide whose
// examples run.   node tests/anime_skill.mjs
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync, existsSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { draw, recipe, THEMES, MOOD_NAMES } from "../skills/sculta-anime/scripts/draw.mjs";

const SKILL = join(dirname(fileURLToPath(import.meta.url)), "../skills/sculta-anime");
const tmp = mkdtempSync(join(tmpdir(), "anime-skill-"));
const anime = (...args) => {
  const r = spawnSync(process.execPath, [join(SKILL, "scripts/anime.mjs"), ...args], { cwd: tmp, encoding: "utf8" });
  return { code: r.status, out: `${r.stdout}${r.stderr}` };
};

try {
  // The same seed gives the same people, another seed others, and nobody in a batch comes twice.
  const text = (seed, n = 12, wish) => draw(seed, n, wish).map((d) => recipe(d));
  assert.deepEqual(text("a"), text("a"));
  assert.notDeepEqual(text("a"), text("b"));
  for (const seed of ["a", "b", "c", "d"]) {
    const cast = draw(seed, 12);
    assert.equal(new Set(cast.map((d) => d.id)).size, 12);
    assert.ok(new Set(cast.map((d) => d.theme)).size >= 5, "a batch shows most themes");
    assert.ok(new Set(cast.map((d) => d.parts.find((p) => p.startsWith("hair(")).split('"')[1])).size >= 9, "hairstyles differ");
  }
  // Every theme for everyone, always dressed: a top, and nothing that takes clothes off.
  for (const theme of THEMES) {
    for (const who of ["girl", "boy", "woman", "man"]) {
      for (const d of draw(`${theme}${who}`, 6, { theme, who })) {
        const code = recipe(d);
        assert.match(code, /wear\("(sailor|shirt|tshirt|sweater|hoodie|blazer|tunic|gown|tabard)"/, code);
        assert.doesNotMatch(code, /no_top|no_bottom|show=/);
        assert.equal(d.who, who);
      }
    }
  }
  assert.ok(MOOD_NAMES.length >= 7);

  // The engine takes them, without a complaint, and draws the sheet.
  const drawn = anime("random", "--count", "6", "--seed", "test", "--out", "cast");
  assert.equal(drawn.code, 0, drawn.out);
  assert.doesNotMatch(drawn.out, /ERR|WARN| \| /, drawn.out);
  assert.ok(readFileSync(join(tmp, "cast/sheet.png")).subarray(1, 4).equals(Buffer.from("PNG")));

  // The recipes in the guide work as they stand.
  const blocks = [...readFileSync(join(SKILL, "SKILL.md"), "utf8").matchAll(/^```sculta\n([\s\S]*?)^```/gm)].map((m) => m[1]);
  assert.ok(blocks.length >= 1);
  for (const [i, code] of blocks.entries()) {
    writeFileSync(join(tmp, `r${i}.sculta`), code);
    const made = anime("make", `r${i}.sculta`, "--size", "300");
    assert.equal(made.code, 0, made.out);
    assert.ok(readFileSync(join(tmp, `r${i}.vrm`)).subarray(0, 4).equals(Buffer.from("glTF")));
  }
  for (const link of readFileSync(join(SKILL, "SKILL.md"), "utf8").matchAll(/\]\((references\/[^)#]+)/g)) assert.ok(existsSync(join(SKILL, link[1])), link[1]);
  assert.match(anime("random", "--theme", "beach").out, /school\|casual/);

  // Hair from a picture: a character is drawn, its hair read from the drawing and put on a bald
  // head, and both outlines have to agree. Needs Python with its libraries.
  const python = process.env.PYTHON ?? "python3";
  if (spawnSync(python, ["-c", "import numpy, PIL, skimage"]).status !== 0) {
    console.log("NOTE: numpy, pillow and scikit-image are not here; hair from a picture was not tested");
  } else {
    const place = ["--photo", "900x900", "--eyes", "450,400", "--chin", "450,518"];
    for (const [style, turn, least] of [["messy", 0, 0.80], ["bob", -20, 0.84], ["long", 15, 0.84]]) {
      const body = 'iris("brown"), wear("tshirt", color="#d0d0d0", trim="#b0b0b0")';
      writeFileSync(join(tmp, "a.sculta"), `a = character("girl", [hair("${style}", color="#2f9e63", tips="#2f9e63"), ${body}])\n`);
      assert.equal(anime("frame", "a.sculta", ...place, "--turn", String(turn), "--out", "a.png").code, 0);
      const read = spawnSync(python, [join(SKILL, "scripts/picture.py"), "hair", "a.png", "--eyes", "450,400", "--chin", "450,518", "--turn", String(turn), "--hair", "450,240", "390,260", "510,260", "--out", "b.sculta"], { cwd: tmp, encoding: "utf8" });
      assert.equal(read.status, 0, read.stdout + read.stderr);
      writeFileSync(join(tmp, "b.sculta"), `${readFileSync(join(tmp, "b.sculta"), "utf8")}b = character("girl", _hair + [${body}])\n`);
      const drawnBack = anime("frame", "b.sculta", ...place, "--turn", String(turn), "--out", "b.png");
      assert.equal(drawnBack.code, 0, drawnBack.out);
      const green = "import numpy as n; from PIL import Image as I; a, b = [(lambda p: p[..., 1] > p[..., 0] + 22)(n.asarray(I.open(f).convert('RGB').crop((0, 0, 900, 560))).astype(int)) for f in ('a.png', 'b.png')]; print((a & b).sum() / (a | b).sum())";
      const same = Number(spawnSync(python, ["-c", green], { cwd: tmp, encoding: "utf8" }).stdout);
      console.log(`hair from a picture, ${style} turned ${turn}: ${(100 * same).toFixed(0)}% of the outline`);
      assert.ok(same > least, `${style}: only ${same.toFixed(2)} of the hair lies where the picture has it`);
    }
  }
  console.log("anime skill: ok");
} finally {
  rmSync(tmp, { recursive: true, force: true });
}
