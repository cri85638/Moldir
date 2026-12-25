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
  console.log("anime skill: ok");
} finally {
  rmSync(tmp, { recursive: true, force: true });
}
