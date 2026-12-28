# heads.bin

The shape of two finished anime heads in 53 kB, which `src/kin.rs` reads and `src/head.rs` turns into an adjustable head: how far the plain surface moves to lie on theirs, the opening of the eye, lashes and brows as flat shapes, the ear with a small picture, and the soft colour of the skin.

| Head | Model | Licence |
| --- | --- | --- |
| Woman | Sendagaya Shino, VRoid Studio sample model by pixiv | CC0 1.0 |
| Man | Sakurada Fumiriya, VRoid Studio sample model by pixiv | CC0 1.0 |

The licence is in the `meta` of each `.vrm`; the files are in [`madjin/vrm-samples`](https://github.com/madjin/vrm-samples) under `vroid/beta`.

# faces.bin

Eleven more finished heads in 421 kB, which `src/looks.rs` reads. The skin of all of these heads has one map, so the same place on it is the same place of a face, and the file only says how far each place lies from the same one of the two in `heads.bin`: twenty nets of moves, ten for the woman's head and ten for the man's, the size and place of the iris that goes with each, and the lashes and brows drawn on them. Written by `handoff/tools/campos.py`; mean distance to the originals, 0.03 to 0.16 % of the height of the head.

| In `head("...")` | Model | Licence |
| --- | --- | --- |
| `plain` (woman) | Base Female, VRoid Studio sample model by pixiv; HairSample Female and Sendagaya Shibu have the same face | CC0 1.0 |
| `sharp` | AvatarSample D (Darkness Shibu), VRoid Studio beta sample by pixiv | CC0 1.0 |
| `lively` | Vita (AvatarSample F of the beta) by pixiv | CC0 1.0 |
| `doll` | Victoria Rubin (AvatarSample G of the beta) by pixiv | CC0 1.0 |
| `little` | Vivi (AvatarSample E of the beta) by pixiv | CC0 1.0 |
| `plain` (man) | Base Male by pixiv | CC0 1.0 |
| `keen` (man) | HairSample Male by pixiv | CC0 1.0 |
| `tender` | FLEUR, version 2, by Karindou (華鈴) | CC0 |
| `pensive` | VANASYA, version 1, by Karindou | CC0 |
| `stately` | YUÈJI by Karindou | CC0 |
| `cunning` | VULPEK, version 2, by Karindou | CC0 |

The last four are on women and men as they are. Of the others, what sets a head apart from the plain one of its sex was carried over to the other sex. `mature`, `elegant`, `feline`, `merry` and `gentle` are sums of these.

The licence is in the `meta` of every `.vrm`. The samples by pixiv are in [`madjin/vrm-samples`](https://github.com/madjin/vrm-samples) under `vroid/beta` and in [VRoid Studio CC0 models](https://opengameart.org/content/vroid-studio-cc0-models) on OpenGameArt; those by Karindou in [式神 COLLECTION](https://karindou.itch.io/vroid) (`VRM_Files_V.03.zip`). Only the form of the face, the lashes and the brows are taken from them. The samples of the stable VRoid Studio (AvatarSample A to Z) are not CC0 and nothing here comes from them.

# bodies.bin

The skin of two finished anime bodies in 130 kB, which `src/bodies.rs` reads and `src/body.rs` fits to a figure: the left half as quads that follow the forms, the pull of every bone, and how far the bust carries the skin away from the ribs. The tables of measures in `src/body.rs` were taken from the same bodies, so plain measures give the bodies as they were made. The toes of the man are those of the woman at his size.

| Body | Model | Licence |
| --- | --- | --- |
| Woman | Hair Sample (Female), VRoid Studio sample model by pixiv | CC0 1.0 |
| Man | Hair Sample (Male), VRoid Studio sample model by pixiv | CC0 1.0 |
