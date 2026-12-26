// The anime skill as a chat uses it: draws that repeat, recipes the engine takes, and a guide whose
// examples run.   node tests/anime_skill.mjs
import assert from "node:assert/strict";
import { execFile, spawnSync } from "node:child_process";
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
        assert.match(code, /wear\("(top|dress|sailor|shirt|tshirt|sweater|hoodie|blazer|kimono|tunic|gown|tabard)"/, code);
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

  // Face, hair and clothes from a picture: a character is drawn, one of them read from the
  // drawing and put on again, and both drawings have to agree. Needs Python with its libraries.
  const python = process.env.PYTHON ?? "python3";
  if (spawnSync(python, ["-c", "import numpy, PIL, skimage"]).status !== 0) {
    console.log("NOTE: numpy, pillow and scikit-image are not here; face, hair and clothes from a picture were not tested");
  } else {
    // The cases run side by side, each with files of its own.
    const run = (cmd, args) => new Promise((done) => execFile(cmd, args, { cwd: tmp, encoding: "utf8" }, (error, out, err) => done({ code: error ? 1 : 0, out: out + err })));
    const good = async (...a) => { const r = await run(...a); assert.equal(r.code, 0, r.out); return r.out; };
    const agree = async (name, test, box = "") => Number(await good(python, ["-c", `import numpy as n; from PIL import Image as I; a, b = [(lambda p: ${test})(n.asarray(I.open(f).convert('RGB')${box}).astype(int)) for f in ('${name}_a.png', '${name}_b.png')]; print((a & b).sum() / (a | b).sum())`]));
    // Draw it, read it back with picture.py, and draw what was read.
    const thereAndBack = async (name, { who, first, place, tool, read, list, rest, pose }) => {
      const hero = (parts) => `hero = character("${who}", ${parts}, pose="${pose}")\n`;
      writeFileSync(join(tmp, `${name}_a.sculta`), hero(`[${first}]`));
      await good(process.execPath, [join(SKILL, "scripts/anime.mjs"), "frame", `${name}_a.sculta`, ...place, "--out", `${name}_a.png`]);
      await good(python, [join(SKILL, "scripts/picture.py"), tool, `${name}_a.png`, ...read, "--out", `${name}_b.sculta`, "--show", `${name}_s.png`]);
      writeFileSync(join(tmp, `${name}_b.sculta`), readFileSync(join(tmp, `${name}_b.sculta`), "utf8") + hero(`${list} + [${rest}]`));
      await good(process.execPath, [join(SKILL, "scripts/anime.mjs"), "frame", `${name}_b.sculta`, ...place, "--out", `${name}_b.png`]);
    };

    const hair = async (style, turn, least) => {
      const body = 'iris("brown"), wear("tshirt", color="#d0d0d0", trim="#b0b0b0")';
      const at = ["--eyes", "450,400", "--chin", "450,518", "--turn", String(turn)];
      await thereAndBack(style, { who: "girl", pose: "relaxed", first: `hair("${style}", color="#2f9e63", tips="#2f9e63"), ${body}`, place: ["--photo", "900x900", ...at], tool: "hair", read: [...at, "--hair", "450,240", "390,260", "510,260"], list: "_hair", rest: body });
      const same = await agree(style, "p[..., 1] > p[..., 0] + 22", ".crop((0, 0, 900, 560))");
      console.log(`hair from a picture, ${style} turned ${turn}: ${(100 * same).toFixed(0)}% of the outline`);
      assert.ok(same > least, `${style}: only ${same.toFixed(2)} of the hair lies where the picture has it`);
    };

    // Every colour of the clothes has to come back where it was.
    const COLOURS = { green: "(p[..., 1] > p[..., 0] + 25) & (p[..., 1] > p[..., 2] + 15)", red: "(p[..., 0] > p[..., 1] + 70) & (p[..., 0] > p[..., 2] + 40)", blue: "p[..., 2] > p[..., 0] + 40" };
    const clothes = async (who, eyes, first, read, least) => {
      await thereAndBack(who, { who, pose: "t", first, place: ["--photo", "1200x1200", "--eyes", eyes, "--chin", "600,150"], tool: "clothes", read: ["--who", who, "--chin", "600,150", ...read], list: "_clothes", rest: "" });
      for (const [name, min] of Object.entries(least)) {
        const same = await agree(who, COLOURS[name]);
        console.log(`clothes from a picture, ${who}: ${(100 * same).toFixed(0)}% of the ${name}`);
        assert.ok(same > min, `${who}: only ${same.toFixed(2)} of the ${name} cloth lies where the picture has it`);
      }
    };

    // The face: irises and lashes lie where they were, and what else was on it is found.
    const face = async () => {
      const wig = 'hair("slick", color="#c04030")';
      const first = `${wig}, eyes("cat", gap=1.03), iris(color="#2fae5a", second="#9be08a"), brows("straight", color="#402020"), mouth(width=1.2), mark("star", color="#3050e0")`;
      await thereAndBack("face", { who: "girl", pose: "stand", first, place: ["--photo", "900x900", "--eyes", "450,420", "--chin", "450,700"], tool: "face",
        read: ["--who", "girl", "--eyes", "326,420", "574,420", "--chin", "450,700", "--hair", "450,110", "330,170", "570,170"], list: `[${wig}] + _face`, rest: "" });
      const found = readFileSync(join(tmp, "face_b.sculta"), "utf8");
      for (const part of ["body(skin=", "eyes(", "iris(", "brows(", "mark("]) assert.ok(found.includes(part), found);
      const eyes = ".crop((230, 330, 670, 500))";
      for (const [what, test, least] of [["irises", COLOURS.green, 0.62], ["lashes and brows", "p.sum(-1) < 260", 0.45], ["star", COLOURS.blue, 0.5]]) {
        const same = await agree("face", test, what === "star" ? "" : eyes);
        console.log(`face from a picture: ${(100 * same).toFixed(0)}% of the ${what}`);
        assert.ok(same > least, `only ${same.toFixed(2)} of the ${what} lies where the picture has it`);
      }
    };

    await Promise.all([
      face(),
      hair("messy", 0, 0.80), hair("bob", -20, 0.84), hair("long", 15, 0.84),
      clothes("girl", "600,85.8",
        'wear("dress", color="#2f9e63", neckline="v", sleeves="none", hem=0.36), wear("socks", height="none"), print("top", points=[(-181,0.83),(181,0.83),(181,0.76),(-181,0.76)], color="#c02848")',
        ["--shoulders", "522.1,192.8", "677.9,192.8", "--belt", "600,386.1", "--sole", "600,1089.4", "--top", "dress", "--sleeves", "none", "--hem", "448.1,739", "751.9,739"],
        { green: 0.93, red: 0.70 }),
      clothes("man", "600,78.7",
        'wear("top", color="#2f9e63", neckline="scoop", sleeves=0.35), print("top", points=[(-20,0.86),(20,0.86),(0,0.78)], color="#c02848"), wear("pants", color="#2c4a9c", flare=2)',
        ["--shoulders", "492.8,217.4", "707.2,217.4", "--belt", "600,460.3", "--crotch", "600,645.5", "--top", "top", "--bottom", "pants", "--arm", "707,217.4", "877,217.4", "1047,217.4", "--leg", "660,647.8", "669.7,822.5", "666.5,1160.9"],
        { green: 0.90, red: 0.72, blue: 0.90 }),
    ]);
  }
  console.log("anime skill: ok");
} finally {
  rmSync(tmp, { recursive: true, force: true });
}
