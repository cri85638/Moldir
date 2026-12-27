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
| [`kai.sculta`](kai.sculta) | Strong man in a T-shirt, standing loosely |
| [`rei.sculta`](rei.sculta) | Woman with a fuller figure, long hair, sweater and trousers |
| [`iris.sculta`](iris.sculta) | Woman drawn by lot: looped braids, shirt, tie and trousers |
| [`vera.sculta`](vera.sculta) | Woman drawn by lot: bob, blazer and tie, with the face `pout` |
| [`rudeus.sculta`](rudeus.sculta) | Fan art from a picture: hair made after it with `picture.py hair`, long coat with a flap, tabard, belt, strapped boots, one hand on the hip |
| [`nova.sculta`](nova.sculta) | Made with the tools for the hand: groups of locks of her own, a hoodie painted in layers with stickers, glasses pushed up into the hair, an expression of her own, a turned head, the light of a studio |
| [`caro.sculta`](caro.sculta) | Diver after a drawing and a model sheet: tan lines, swimsuit with a window, choker, rubber boots, varnished nails, a mask and a snorkel as props, a pose written bone by bone |

`.vrm` is VRM 1.0 and needs a reader for that version, such as UniVRM in Unity, the VRM add-on for Blender, or three.js with `@pixiv/three-vrm` (the one these files were tested with). The same file named `.glb` opens in any glTF viewer, without toon shading.
