# Anime characters

Each script is a base and a list of parts. Render the sheet and write the rigged model:

```bash
sculta eval --strict --size 700 --out aoi.vrm --render aoi.png examples/anime/aoi.sculta
```

| Script | Shows |
| --- | --- |
| [`aoi.sculta`](aoi.sculta) | Parts kept in a list; twin tails, sweater, peace sign |
| [`yuki.sculta`](yuki.sculta) | Long straight hair, blazer and tie |
| [`ryu.sculta`](ryu.sculta) | Boy with spiky hair, scarf and a sword modelled in Sculta |
| [`mio.sculta`](mio.sculta) | Ponytail with another fringe, sailor uniform, walking |
| [`sora.sculta`](sora.sculta) | Woman with wavy hair, glasses and trousers |
| [`mini.sculta`](mini.sculta) | Chibi with cat ears |
| [`rudeus.sculta`](rudeus.sculta) | Fan art from a picture: locks placed by hand, long coat with flap, tunic, belt, knee-high boots, one hand on the hip |

`.vrm` is VRM 1.0 and needs a reader for that version, such as UniVRM in Unity, the VRM add-on for Blender, or three.js with `@pixiv/three-vrm` (the one these files were tested with). The same file named `.glb` opens in any glTF viewer, without toon shading.
