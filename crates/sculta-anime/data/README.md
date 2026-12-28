# heads.bin

The shape of two finished anime heads in 53 kB, which `src/kin.rs` reads and `src/head.rs` turns into an adjustable head: how far the plain surface moves to lie on theirs, the opening of the eye, lashes and brows as flat shapes, the ear with a small picture, and the soft colour of the skin.

| Head | Model | Licence |
| --- | --- | --- |
| Woman | Sendagaya Shino, VRoid Studio sample model by pixiv | CC0 1.0 |
| Man | Sakurada Fumiriya, VRoid Studio sample model by pixiv | CC0 1.0 |

The licence is in the `meta` of each `.vrm`; the files are in [`madjin/vrm-samples`](https://github.com/madjin/vrm-samples) under `vroid/beta`.

# faces.bin

Seven more finished heads in 234 kB, which `src/looks.rs` reads. All of these heads share one mesh, so the file only says how far each place of them lies from the same place of the two in `heads.bin`: twelve nets of moves, six for the woman's head and six for the man's, the size of the iris that goes with each, and the lashes and brows drawn on six of them. What sets a head apart from the plain one of its sex is there for the other sex too, so every face exists for both. Written by `handoff/tools/campos.py`; mean error against the originals, 0.03 to 0.13 % of the height of the head.

| In `head("...")` | Model | Licence |
| --- | --- | --- |
| `plain` (woman) | Base Female, VRoid Studio sample model by pixiv; HairSample Female and Sendagaya Shibu have the same face | CC0 1.0 |
| `sharp` | AvatarSample D (Darkness Shibu), VRoid Studio beta sample by pixiv | CC0 1.0 |
| `lively` | Vita (AvatarSample F of the beta) by pixiv | CC0 1.0 |
| `doll` | Victoria Rubin (AvatarSample G of the beta) by pixiv | CC0 1.0 |
| `little` | Vivi (AvatarSample E of the beta) by pixiv | CC0 1.0 |
| `plain` (man) | Base Male by pixiv | CC0 1.0 |
| `keen` (man) | HairSample Male by pixiv | CC0 1.0 |

`mature`, `elegant`, `feline`, `merry` and `gentle` are sums of these. The ten everyday people (`quiet` to `fine`) are these same faces with measures, eyes and brows of our own: nothing in them comes from any other model. The files are in [`madjin/vrm-samples`](https://github.com/madjin/vrm-samples) under `vroid/beta` and in [VRoid Studio CC0 models](https://opengameart.org/content/vroid-studio-cc0-models) on OpenGameArt, whose page says that pixiv released them under CC0. The samples of the stable VRoid Studio (AvatarSample A to Z) are not CC0 and nothing here comes from them.

# bodies.bin

The skin of two finished anime bodies in 130 kB, which `src/bodies.rs` reads and `src/body.rs` fits to a figure: the left half as quads that follow the forms, the pull of every bone, and how far the bust carries the skin away from the ribs. The tables of measures in `src/body.rs` were taken from the same bodies, so plain measures give the bodies as they were made. The toes of the man are those of the woman at his size.

| Body | Model | Licence |
| --- | --- | --- |
| Woman | Hair Sample (Female), VRoid Studio sample model by pixiv | CC0 1.0 |
| Man | Hair Sample (Male), VRoid Studio sample model by pixiv | CC0 1.0 |

## `cloth.bin`

Seventeen kinds of real cloth, scanned: heights of the threads in millimetres and how light each is beside
its neighbours. Every piece repeats without a seam. The scans are from
[Poly Haven](https://polyhaven.com/textures/fabric) (public domain, CC0): stretch_poplin, rough_linen,
denim_fabric_04, terlenka, caban, knitted_fleece, ribbed_corduroy, polar_fleece, crepe_georgette, crepe_satin,
velour_velvet, leather_red_02, cotton_jersey, jogging_melange, poly_wool_herringbone, scuba_suede and
bi_stretch. `handoff/tools/telas/baja.py` fetches them, `hornea.py` beside it makes this file, and
`src/weave.rs` reads it.
