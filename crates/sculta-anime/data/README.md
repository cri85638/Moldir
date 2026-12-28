# heads.bin

The shape of two finished anime heads in 53 kB, which `src/kin.rs` reads and `src/head.rs` turns into an adjustable head: how far the plain surface moves to lie on theirs, the opening of the eye, lashes and brows as flat shapes, the ear with a small picture, and the soft colour of the skin.

| Head | Model | Licence |
| --- | --- | --- |
| Woman | Sendagaya Shino, VRoid Studio sample model by pixiv | CC0 1.0 |
| Man | Sakurada Fumiriya, VRoid Studio sample model by pixiv | CC0 1.0 |

The licence is in the `meta` of each `.vrm`; the files are in [`madjin/vrm-samples`](https://github.com/madjin/vrm-samples) under `vroid/beta`.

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
