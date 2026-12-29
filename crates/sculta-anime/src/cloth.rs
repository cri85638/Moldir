//! Clothes: every garment is its own mesh over the figure, with turned-in edges, drawn seams and
//! drawn folds.

use crate::mesh::Far;
use crate::body::{Figure, Form, FOOT_X, LIMB};
use crate::garment::Cloth;
use crate::mesh::{lookup, mix, ramp, smooth, spline, v, Mesh, Skin};
use crate::model::Bone;
use crate::paint::{edge, hex, mix3, oval, stroke, times, Image, Rgb};
use sculta_core::math::Vec3;
use std::f64::consts::PI;

mod beach;
mod coat;
mod drawn;
mod kimono;
mod layers;
mod medieval;
pub mod relief;
mod suit;
mod swim;
mod trims;
mod weave;
pub use drawn::{Cloth as On, Neckline, Print};
pub use layers::{Apron, Cape, Layer, Over};
pub use suit::{one_piece, suit_colors, Suit, BOTTOMS as SWIM_BOTTOMS, RASH, TOPS as SWIM_TOPS, TRUNKS, WETSUITS, WHOLE};
pub use swim::{Swim, SwimCut};
pub use trims::{beside, Kind, Place, Trim, PLACES};
pub(crate) use trims::{frilled, ruffle};
use crate::fabric::Fabric;
use relief::{Flat, Lay, Relief};
pub use weave::{woven as printed, Weave, WEAVES};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Top {
    Sailor,
    Shirt,
    TShirt,
    Sweater,
    Hoodie,
    Blazer,
    /// A tunic with a belt, a linen shirt under it.
    Tunic,
    /// A gown to the floor with wide sleeves over a linen shift.
    Gown,
    /// A dark close tunic with a band collar that ends in a point in front.
    Tabard,
    /// Nothing over the plain body; for grown-ups.
    None,
    /// A plain top of any neckline, with or without sleeves. New ones follow, as the folds go by the
    /// order.
    Plain,
    /// Two crossed fronts, wide sleeves and a broad sash.
    Kimono,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bottom {
    Skirt,
    Pants,
    Shorts,
    /// Close-fitting woollen legs.
    Hose,
    /// The straight wrap of a kimono, made with it.
    Wrap,
    /// A cloth wound round the hips and knotted at one side.
    Sarong,
    /// Nothing over the plain body; for grown-ups.
    None,
}

/// How shorts and trousers are finished.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Finish {
    /// A waistband, a fly and pockets.
    Tailored,
    /// Drawn together by a rubber band and a cord.
    Drawn,
    /// A stiff waistband laced in front, and stripes over the thighs.
    Board,
    /// Bound edges that are cut round at the sides.
    Retro,
    /// Cut off, with frayed ends.
    Frayed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shoes {
    Loafers,
    Sneakers,
    Boots,
    /// Short wide boots of rubber with a thick sole.
    Rubber,
    /// Low pointed shoes of soft leather.
    Turnshoes,
    /// Tall boots with a turned-down cuff.
    Riding,
    /// A flat sole held by two straps that meet between the toes.
    Sandals,
    /// The same of rubber.
    Flops,
    /// A sole of rubber with one broad band.
    Slides,
    /// Leather bands with buckles on a sole of cork.
    Strapped,
    /// Plaited leather.
    Huaraches,
    /// Canvas on a sole of twisted straw.
    Espadrilles,
    /// Thin and close, for walking into the sea.
    Water,
    /// Bare feet, or socks alone.
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Neck {
    None,
    Bow,
    Tie,
    Scarf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pattern {
    Plain,
    Plaid,
    Stripes,
    /// One line near the hem.
    Hem,
    Woven(Weave),
}

impl Pattern {
    /// The same as a printed cloth, for what has no pleats.
    fn weave(self) -> Weave {
        match self {
            Pattern::Plain | Pattern::Hem => Weave::Plain,
            Pattern::Plaid => Weave::Plaid,
            Pattern::Stripes => Weave::Stripes,
            Pattern::Woven(w) => w,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Outfit {
    pub top: Top,
    pub top_color: Rgb,
    /// Collar, cuffs, hood lining.
    pub trim: Rgb,
    /// Where the sleeves end, 0 shoulder to 1 wrist.
    pub sleeve: f64,
    /// Room between body and top, 1 as usual; and its hem as a position on the body, 0 for the
    /// usual one.
    pub fit: f64,
    pub top_hem: f64,
    pub bottom: Bottom,
    pub bottom_color: Rgb,
    pub pattern: Pattern,
    /// What is woven into the top, and the colours of the patterns of top and bottom; none for the
    /// usual ones.
    pub weave: Weave,
    pub ink: [Option<Rgb>; 2],
    pub finish: Finish,
    /// Edges and stripes of shorts for the beach, and what holds a sarong.
    pub bottom_trim: Rgb,
    /// The upper edge of what is worn below, as a share of the height; 0 for the usual one.
    pub rise: f64,
    /// Hem of the skirt or shorts as a share of the chin height; the knee is at 0.37.
    pub hem: f64,
    /// A skirt without pleats, and one that belongs to its top as a dress.
    pub smooth: bool,
    pub dress: bool,
    /// The neck of a plain top, and what is drawn on the clothes.
    pub neckline: Option<Neckline>,
    pub prints: Vec<Print>,
    /// Width of the skirt or the trouser legs, 1 as usual.
    pub flare: f64,
    /// Top of the socks, the same way; 0 for bare legs, 0.6 for tights.
    pub socks: f64,
    pub sock_color: Rgb,
    pub shoes: Shoes,
    pub shoe_color: Rgb,
    /// The sole of rubber boots.
    pub sole_color: Rgb,
    pub neck: Neck,
    pub neck_color: Rgb,
    pub neck_size: f64,
    /// The plain top and shorts painted on the skin of whoever is no grown-up.
    pub under: Rgb,
    /// Straps wound round knee-high boots, none for the usual laced ones; and those of sandals.
    pub boot_straps: Option<Rgb>,
    pub coat: Option<Coat>,
    /// A belt low on the hips.
    pub belt: Option<Rgb>,
    /// Sleeves gathered into a band, 0 none to 1.6 very full.
    pub puff: f64,
    /// What is sewn on.
    pub trims: Vec<Trim>,
    /// Worn over the top, with the coat, if there is one, over all of it.
    pub layer: Option<Layer>,
    pub apron: Option<Apron>,
    pub cape: Option<Cape>,
    /// A swimsuit on the skin, under everything else.
    pub swim: Option<Swim>,
    /// The same for all other cuts: what covers the chest, or all of the body, and what is worn below.
    pub suits: [Option<Suit>; 2],
    /// What top, bottom, jacket and coat (or cape, or apron) are made of; none for the usual cloth.
    pub fabric: [Option<Fabric>; 4],
}

impl Outfit {
    /// The same clothes in one grey, to paint how high everything on them stands: neither colours nor
    /// prints have a height.
    pub fn clay(&self) -> Self {
        const GREY: Rgb = [0.5; 3];
        Self {
            top_color: GREY,
            trim: GREY,
            bottom_color: GREY,
            bottom_trim: GREY,
            ink: [Some(GREY); 2],
            weave: Weave::Plain,
            pattern: if matches!(self.pattern, Pattern::Woven(_)) { self.pattern } else { Pattern::Plain },
            prints: self.prints.iter().map(|p| Print { color: GREY, ..p.clone() }).collect(),
            sock_color: GREY,
            shoe_color: GREY,
            neck_color: GREY,
            boot_straps: self.boot_straps.map(|_| GREY),
            coat: self.coat.map(|c| Coat { color: GREY, trim: GREY, weave: Weave::Plain, ink: None, ..c }),
            belt: self.belt.map(|_| GREY),
            sole_color: GREY,
            swim: self.swim.map(|s| Swim { color: GREY, trim: GREY, weave: Weave::Plain, ink: None, ..s }),
            suits: self.suits.map(|s| s.map(|s| Suit { color: GREY, trim: GREY, weave: Weave::Plain, ink: None, ..s })),
            trims: self.trims.iter().map(|t| Trim { color: GREY, ..*t }).collect(),
            layer: self.layer.map(|l| Layer { color: GREY, trim: GREY, weave: Weave::Plain, ink: None, ..l }),
            apron: self.apron.map(|a| Apron { color: GREY, trim: GREY, ..a }),
            cape: self.cape.map(|c| Cape { color: GREY, trim: GREY, ..c }),
            ..self.clone()
        }
    }

    /// How the clothes are cut, without their colours.
    pub fn in_form(&self) -> Self {
        const NO: Rgb = [0.0; 3];
        Self {
            top_color: NO,
            trim: NO,
            bottom_color: NO,
            bottom_trim: NO,
            ink: [None; 2],
            prints: self.prints.iter().map(|p| Print { color: NO, ..p.clone() }).collect(),
            sock_color: NO,
            shoe_color: NO,
            neck_color: NO,
            under: NO,
            boot_straps: self.boot_straps.map(|_| NO),
            coat: self.coat.map(|c| Coat { color: NO, trim: NO, ink: None, ..c }),
            belt: self.belt.map(|_| NO),
            sole_color: NO,
            swim: self.swim.map(|s| Swim { color: NO, trim: NO, ink: None, ..s }),
            suits: self.suits.map(|s| s.map(|s| Suit { color: NO, trim: NO, ink: None, ..s })),
            trims: self.trims.iter().map(|t| Trim { color: NO, ..*t }).collect(),
            layer: self.layer.map(|l| Layer { color: NO, trim: NO, ink: None, ..l }),
            apron: self.apron.map(|a| Apron { color: NO, trim: NO, ..a }),
            cape: self.cape.map(|c| Cape { color: NO, trim: NO, ..c }),
            ..self.clone()
        }
    }
}

/// A long hooded coat worn open over everything else.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Coat {
    pub kind: Long,
    pub color: Rgb,
    /// What is printed on it.
    pub weave: Weave,
    pub ink: Option<Rgb>,
    /// Front edges, cuffs and hood lining.
    pub trim: Rgb,
    pub fit: f64,
    pub hem: f64,
    pub flare: f64,
    /// A buttoned flap across the chest.
    pub flap: bool,
}

/// What falls from the shoulders over everything else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Long {
    /// A coat with a hood and turned-back cuffs.
    Hooded,
    /// A light robe, open in front, with wide sleeves.
    Robe,
    /// Closed, with a deep neck and borders of the second colour.
    Kaftan,
    /// Closed, of towelling, with a hood and short sleeves.
    Poncho,
}

/// Where the skirts of coat and tabard leave the body and start to fall.
const FALL: f64 = 0.665;

/// A shoe from heel to toe: depth, half width, height, sideways shift.
const UPPER: [[f64; 5]; 11] = [
    [0.0, -0.0560, 0.0075, 0.030, 0.000],
    [0.1, -0.0530, 0.0175, 0.046, 0.000],
    [0.2, -0.0425, 0.0212, 0.054, 0.000],
    [0.3, -0.0260, 0.0218, 0.057, 0.000],
    [0.4, -0.0070, 0.0214, 0.053, 0.001],
    [0.5, 0.0140, 0.0225, 0.042, 0.002],
    [0.6, 0.0350, 0.0250, 0.033, 0.003],
    [0.7, 0.0550, 0.0265, 0.028, 0.003],
    [0.8, 0.0725, 0.0245, 0.024, 0.001],
    [0.9, 0.0855, 0.0180, 0.020, -0.002],
    [1.0, 0.0925, 0.0030, 0.0085, -0.004],
];

/// How much higher the inner edge of a pleat hangs, as a share of the girth.
const PLEAT: f64 = 0.0045;

/// A finished garment part.
#[derive(Debug, Clone)]
pub struct Piece {
    pub name: &'static str,
    pub mesh: Mesh,
    pub image: Image,
    pub double_sided: bool,
}

/// What a point of a top's picture shows.
#[derive(Debug, Clone, Copy)]
enum Spot {
    /// Angle around the body (0 front, positive left) and height share.
    Torso(f64, f64),
    /// Along the arm (0 to 1.1), around it as patterns take it (0 low at the front to 1 high behind,
    /// the same on the way over the front), and all the way round (0 to 1, from low at the front
    /// over the back).
    Sleeve(f64, f64, f64),
    /// The inside of wide sleeves.
    Lining,
}

/// The outer edge of the collar and the lapels of a jacket: degrees from the front, height.
const LAPEL: [[f64; 2]; 10] = [[0.5, 0.788], [16.0, 0.822], [33.0, 0.862], [46.0, 0.896], [41.0, 0.909], [54.0, 0.918], [76.0, 0.938], [100.0, 0.944], [135.0, 0.943], [180.0, 0.942]];

/// The outer edge of a sailor's collar.
const SAILOR: [[f64; 2]; 11] = [[0.0, 0.852], [22.0, 0.868], [44.0, 0.892], [62.0, 0.926], [80.0, 0.9475], [100.0, 0.9465], [118.0, 0.926], [128.0, 0.886], [140.0, 0.868], [160.0, 0.867], [180.0, 0.867]];

/// Heights of the buttons of a jacket.
const BUTTONS: [f64; 3] = [0.775, 0.735, 0.695];

const Y0: f64 = 0.55;
const Y1: f64 = 1.0;

fn torso_uv(a: f64, share: f64) -> [f32; 2] {
    [(0.5 + a / (2.0 * PI)) as f32, (0.40 + 0.60 * (share - Y0) / (Y1 - Y0)) as f32]
}

fn sleeve_uv(t: f64, k: f64) -> [f32; 2] {
    // Every sleeve has its half of the picture, and what lies across its seam is on it twice.
    [(0.5 + 0.5 * (0.02 + 0.86 * k)) as f32, (0.37 * (1.0 - t / 1.1)) as f32]
}

fn spot(u: f64, w: f64) -> Spot {
    if w > 0.385 {
        Spot::Torso((u - 0.5) * 2.0 * PI, Y0 + (w - 0.40) / 0.60 * (Y1 - Y0))
    } else if w > 0.374 {
        Spot::Lining
    } else {
        let k = ((2.0 * (u - 0.5).abs() - 0.02) / 0.86).rem_euclid(1.0);
        Spot::Sleeve(1.1 * (1.0 - w / 0.37), 1.0 - (2.0 * k - 1.0).abs(), k)
    }
}

/// Lays rows of points on a garment, each as far off it as `off` says for its row and place. What
/// lies over a hollow stays a sheet: it goes with the highest places around.
fn laid(pts: &mut [Vec<Vec3>], on: &crate::fit::Worn, off: impl Fn(usize, usize) -> f64, much: impl Fn(f64) -> f64) {
    let (nj, ni) = (pts.len(), pts[0].len());
    let way = |j: usize, i: usize| {
        let (a, b) = (pts[j][(i + 1).min(ni - 1)] - pts[j][i.saturating_sub(1)], pts[(j + 1).min(nj - 1)][i] - pts[j.saturating_sub(1)][i]);
        let n = a.cross(b).normalized();
        let p = pts[j][i];
        // Away from the middle of the trunk, whichever way the rows run.
        if n.dot(v(p.x, 0.02, p.z + 0.02)) < 0.0 { n * -1.0 } else { n }
    };
    let ways: Vec<Vec<Vec3>> = (0..nj).map(|j| (0..ni).map(|i| way(j, i)).collect()).collect();
    let own: Vec<Vec<Option<f64>>> = (0..nj).map(|j| (0..ni).map(|i| on.outside(pts[j][i], ways[j][i], 0.030).map(|far| (far + off(j, i)).clamp(-0.010, 0.030))).collect()).collect();
    let mut go: Vec<Vec<Option<f64>>> = own.clone();
    for _ in 0..8 {
        let old = go.clone();
        for j in 0..nj {
            for i in 0..ni {
                let mut around = [(j.wrapping_sub(1), i), (j + 1, i), (j, i.wrapping_sub(1)), (j, i + 1)].into_iter().filter(|(a, b)| *a < nj && *b < ni).filter_map(|(a, b)| old[a][b]).collect::<Vec<_>>();
                around.extend(old[j][i]);
                if around.is_empty() {
                    continue;
                }
                let mean = around.iter().sum::<f64>() / around.len() as f64;
                go[j][i] = Some(own[j][i].map_or(mean, |o| o.max(mean)));
            }
        }
    }
    for j in 0..nj {
        for i in 0..ni {
            let own = much(pts[j][i].y);
            pts[j][i] += ways[j][i] * (own * go[j][i].unwrap_or(0.0));
        }
    }
}

/// Where the shirt under a sweater or a jacket ends.
const UNDER: f64 = 0.74;

/// Pixels to a side of the picture of a garment that covers trunk and arms.
const FINE: usize = 2048;

/// A seam at the distance `d` from it: the furrow where two cloths meet, the thicker edge of the upper
/// one and, on a hem or a cuff, the thread that holds it, `along` the seam, and how it draws the cloth
/// in. In the colours only the furrow and the thread show, and faintly.
fn seam(p: Rgb, d: f64, along: f64, thread: bool) -> Rgb {
    if d.abs() > 0.0060 {
        return p;
    }
    let line = edge(d.abs() - 0.0004, 0.0007);
    let stitch = if thread { edge((d + 0.0030).abs() - 0.0002, 0.0006) * edge(((along / 0.0032).rem_euclid(1.0) - 0.5).abs() - 0.32, 0.12) } else { 0.0 };
    if crate::paint::raised() {
        let drawn = if thread { edge((d + 0.0030).abs() - 0.0006, 0.0016) } else { 0.0 };
        let high = 0.055 * edge((d - 0.0021).abs() - 0.0012, 0.0014) - 0.15 * line - 0.050 * drawn + 0.10 * stitch;
        return p.map(|v| (v + high).clamp(0.0, 1.0));
    }
    let dark = times(p, 0.62);
    mix3(mix3(p, dark, 0.30 * line), dark, 0.38 * stitch)
}

/// The furrows of ribs, and lines along which something is sewn.
fn shade_of(c: Rgb) -> Rgb {
    relief::furrow(c)
}

/// How a top is cut.
struct Cut {
    hem: f64,
    neck: f64,
    /// Room between body and cloth, in metres.
    ease: f64,
    /// 0 follows the waist, 1 hangs straight from the chest.
    loose: f64,
    sleeve: f64,
    sleeve_ease: f64,
    /// Extra fullness just above the cuff.
    puff: f64,
}

/// What one garment leaves for the next while an outfit is made.
#[derive(Default)]
pub struct Bench {
    /// The edge of the top at the neck, left half from the front to the back, once it is cut.
    seams: std::cell::RefCell<Vec<[Vec3; 3]>>,
    /// The garment finished last, on which collars, flaps and ties are laid.
    worn: std::cell::RefCell<Option<crate::fit::Worn>>,
    /// The band knitted round its neck, once it is cut.
    knit: std::cell::RefCell<Option<Mesh>>,
    /// The form of the jacket over it all, how far down it goes and how wide it is: an apron is tied over that.
    jacket: std::cell::RefCell<Option<(Form, f64, f64)>>,
    /// The skin it cuts from.
    net: std::cell::OnceCell<std::sync::Arc<crate::body::Net>>,
}

pub struct Tailor<'a> {
    pub fig: &'a Figure,
    pub skin: Rgb,
    pub bones: &'a [Bone],
    pub outfit: &'a Outfit,
    /// What lies on the table while it sews.
    pub bench: Bench,
}

/// What a top is usually made of.
fn usual(t: Top) -> Fabric {
    match t {
        Top::Hoodie => Fabric::Sweat,
        Top::TShirt => Fabric::Jersey,
        Top::Sweater => Fabric::Knit,
        Top::Blazer => Fabric::Wool,
        Top::Tunic | Top::Gown => Fabric::Linen,
        Top::Kimono => Fabric::Silk,
        _ => Fabric::Cotton,
    }
}

impl Outfit {
    /// What each garment is made of: the top, what is worn on the legs, what is worn over the top,
    /// and coat, cape and apron.
    pub fn fabric_of(&self, which: usize) -> Fabric {
        let o = self;
        o.fabric[which].unwrap_or(match which {
            0 => usual(o.top),
            1 => match o.bottom { Bottom::Hose => Fabric::Linen, Bottom::Wrap => self.fabric_of(0), Bottom::Skirt if o.dress => self.fabric_of(0), _ => Fabric::Twill },
            2 => match o.layer.map(|l| l.kind) { Some(Over::Cardigan) => Fabric::Knit, Some(Over::Bomber) => Fabric::Satin, Some(Over::Life) => Fabric::Twill, Some(Over::Varsity) => Fabric::Wool, Some(Over::Denim) => Fabric::Denim, Some(Over::Camp | Over::CampShut) => Fabric::Cotton, _ => Fabric::Wool },
            _ => if o.apron.is_some() { Fabric::Cotton } else { match o.coat.map(|c| c.kind) { Some(Long::Robe) => Fabric::Silk, Some(Long::Kaftan) => Fabric::Linen, Some(Long::Poncho) => Fabric::Terry, _ => Fabric::Wool } },
        })
    }
}

impl Tailor<'_> {
    /// The surface of a top of this cloth.
    fn top_of(&self, fabric: Fabric) -> Relief {
        Relief { fabric, metre: self.fig.y(1.0) - self.fig.y(0.0) }
    }

    /// The surface of cloth that is laid flat, by how many shares of the height of the figure it takes.
    fn flat_of(&self, fabric: Fabric, size: [f64; 2]) -> Flat {
        let metre = self.fig.y(1.0) - self.fig.y(0.0);
        Flat { fabric, size: size.map(|v| v * metre), lay: Lay::Whole }
    }

    fn fabric(&self, which: usize) -> Fabric {
        self.outfit.fabric_of(which)
    }

    /// What a finished piece is made of, by its name; none for what is no cloth.
    pub fn made_of(&self, name: &str) -> Option<Fabric> {
        Some(match name {
            "top" | "hood" | "pocket" | "sleeves" | "lapel" | "flaps" => self.fabric(if matches!(name, "pocket" | "flaps") && self.outfit.layer.is_some() { 2 } else { 0 }),
            "border" if self.outfit.top == Top::Sweater => Fabric::Knit,
            "skirt" | "trousers" => if matches!(self.outfit.top, Top::Tunic | Top::Gown | Top::Tabard) && name == "skirt" { self.fabric(0) } else { self.fabric(1) },
            "jacket" | "vest" => self.fabric(2),
            "coat" | "coat_skirt" | "cape" | "cape_yoke" | "apron" | "apron_bib" | "apron_straps" => self.fabric(3),
            "swimsuit" | "swim_top" | "swim_bottom" | "flounce" => self.outfit.suits.iter().flatten().find(|s| name == "flounce" || (name == "swim_bottom") == (SWIM_BOTTOMS.contains(&s.cut) || TRUNKS.contains(&s.cut))).map_or(Fabric::Lycra, |s| s.fabric),
            "tie" | "bow" | "ribbon" | "sash_bow" => Fabric::Satin,
            "sash" => Fabric::Silk,
            "scarf" | "scarf_end" => Fabric::Knit,
            "socks" => Fabric::Jersey,
            "collar" | "shirt" | "dickey" | "cuffs" => match self.outfit.top { Top::Tunic | Top::Gown => Fabric::Linen, Top::Shirt | Top::Kimono => self.fabric(0), _ => Fabric::Cotton },
            _ => return None,
        })
    }

    /// Upper edge of skirts and trousers: at the waist on women, on the hips of men.
    fn band(&self) -> f64 {
        if self.outfit.rise > 0.0 { self.outfit.rise } else { mix(0.722, 0.688, self.fig.male) }
    }

    /// A shirt goes into the waistband unless it is given a hem of its own.
    fn tucked(&self) -> bool {
        self.outfit.top == Top::Shirt && self.outfit.top_hem == 0.0 || self.outfit.dress && self.outfit.top == Top::Plain
    }

    fn cut(&self) -> Cut {
        let s = self.outfit.sleeve;
        let o = self.outfit;
        let tucked = self.tucked();
        // Every top reaches over the waistband.
        let c = |hem: f64, neck, ease: f64, loose, sleeve_ease: f64, puff| Cut { hem: if o.top_hem > 0.0 { o.top_hem } else { hem }.min(self.band() - if tucked { 0.0 } else { 0.018 }), neck, ease: ease * o.fit, loose, sleeve: s, sleeve_ease: sleeve_ease * o.fit, puff };
        match self.outfit.top {
            Top::Sailor => c(0.700, 0.955, 0.0070, 0.62, 0.0080, 0.005),
            Top::Shirt => c(if tucked { self.band() - 0.030 } else { 0.690 }, 0.974, 0.0070, 0.50, 0.0100, 0.007),
            Top::TShirt => c(0.655, 0.976, 0.0095, 0.80, 0.0170, 0.0),
            // Cut close: a wide one is asked for with fit=.
            Top::Plain => c(if tucked { self.band() - 0.030 } else { 0.660 }, 0.976, 0.0062, 0.45, 0.0095, 0.002),
            Top::Sweater => c(0.660, 0.962, 0.0125, 0.80, 0.0150, 0.010),
            Top::Hoodie => c(0.632, 0.966, 0.0145, 0.92, 0.0190, 0.012),
            Top::Blazer => c(0.612, 0.964, 0.0140, 0.66, 0.0155, 0.0),
            Top::Tunic | Top::Gown | Top::Tabard | Top::None => c(0.655, 0.976, 0.0, 0.0, 0.0, 0.0),
            Top::Kimono => c(self.band() - 0.010, 0.955, 0.0095, 0.42, 0.0135, 0.0),
        }
    }

    fn form(&self, c: &Cut) -> Form {
        let f = self.fig;
        let mut form = f.torso(c.ease);
        // Cloth hangs over the bust from one side to the other and falls from there, the looser
        // the straighter; it never clings below.
        let b = &mut form.1;
        let soft = 1.0 - f.male;
        // A full bust holds the cloth out further and lets less of it hang below.
        let more = (b.out / f.g(0.0235) - 1.0).max(0.0) * soft;
        b.span = mix(mix(0.28, 0.86, c.loose) / (1.0 + 0.35 * more), 0.80, f.male);
        b.wide *= mix(1.04, mix(1.26, 1.12, (0.6 * more).min(1.0)), c.loose);
        // Over a full one it lies on top and falls from there, the straighter the looser it is.
        let large = (0.7 * more).min(1.0);
        b.down *= if self.tucked() { 1.2 } else { mix(mix(1.5, 2.9, c.loose), mix(1.35, 2.3, c.loose), large) } * mix(0.7, 1.0, soft);
        b.out *= mix(mix(0.98, 0.84, c.loose), 1.0, large);
        // It follows the round of a full one and does not run in a straight line from the neck to its tip.
        b.up *= mix(1.12, 0.94, large);
        b.firm = mix(b.firm, 2.7, large);
        b.round += 0.75 * large;
        form.2.down *= mix(1.2, 2.2, c.loose);
        for r in &mut form.0 {
            let share = f.share(r[0]);
            if share > 0.945 {
                // Close to the neck the cloth lies on the shoulders.
                let k = 0.35 * c.ease;
                (r[1], r[2], r[3]) = (r[1] - c.ease + k + 0.004, r[2] - c.ease + k + 0.003, r[3] + c.ease - k - 0.003);
                r[0] += 0.4 * c.ease;
            }
        }
        form.covered(self.cover(c))
    }

    /// Where the cloth of a top lies on the body: on the shoulders, the chest and the hips, drawn
    /// across what lies between them.
    fn cover(&self, c: &Cut) -> crate::drape::Cover {
        let (f, o) = (self.fig, self.outfit);
        let (s, band) = (f.skinned(), self.band());
        let tucked = self.tucked() && c.hem < band - 0.029;
        let low = if tucked { band } else { c.hem };
        // Women's tops are cut to the waist, and so are those of a man who has something to show.
        let cut = mix(0.28, 0.62 - 0.25 * f.shape.muscle.min(1.5), f.male);
        let across = 0.55 + 0.45 * c.loose;
        // Over the bust of a grown woman cloth follows both sides and dips between them, and it comes
        // back in below: one straight board from side to side hides what is under it.
        let bust = f.front();
        let full = ramp(0.0235, 0.0400, bust.out / f.g(1.0)) * (1.0 - f.male);
        let near = move |y: f64| (-((y - bust.y) / (1.25 * if y > bust.y { bust.up } else { bust.down })).powi(2)).exp();
        let mut m = s
            .skin
            .clone()
            .each(|a, y, r| {
                let ease = if tucked { mix(0.0025, c.ease, ramp(f.y(band + 0.002), f.y(band + 0.050), y)) } else { c.ease };
                mix(r, s.band.far(a, y), across * (1.0 - 0.75 * full * near(y) * ramp(0.15, 0.75, a.cos()))) + ease
            })
            .taut([f.y(low), f.y(0.925)], |a| {
                let front = ramp(-0.10, 0.55, a.cos());
                [c.loose * mix(cut, 0.90 - 0.30 * full, front), mix(0.010, 0.026, c.loose)]
            })
            .even(12, [f.y(low - 0.02), f.y(0.925)]);
        // What is worn round the hips lies under it, or over it when it is tucked in.
        match o.bottom {
            Bottom::Skirt if tucked => {
                let inner = self.pleated().each(|_, y, r| r * (1.0 - 0.110 * ramp(f.y(band - 0.018), f.y(o.hem), y)));
                m = m.within(&inner, 0.0030, |y| y < f.y(band));
            }
            Bottom::Pants | Bottom::Shorts => {
                let mut under = f.torso(0.0062);
                under.0.iter_mut().for_each(|r| r[1] += 0.002);
                let under = crate::drape::Cover::of(f, &under);
                if tucked {
                    return m.within(&under, 0.0030, |y| y < f.y(band));
                }
                m = self.hanging(m, low).over(&under, |y| (y < f.y(band + 0.030)).then(|| mix(0.0085, -0.0010, ramp(f.y(band + 0.008), f.y(band + 0.030), y))));
            }
            Bottom::Sarong => m = self.hanging(m, low).over(&self.sarong_cover(), |y| (y < f.y(band + 0.014)).then(|| mix(0.0150, 0.0, ramp(f.y(band), f.y(band + 0.014), y)))),
            Bottom::Skirt => m = self.hanging(m, low).over(&self.pleated(), |y| (y < f.y(band + 0.012)).then(|| mix(0.0065, 0.0, ramp(f.y(band), f.y(band + 0.012), y)))),
            _ => {}
        }
        m
    }

    /// Cloth that is not tucked in hangs by itself: it leaves the body and falls free, so that there is
    /// air under its hem. What ends in a band is held by it.
    fn hanging(&self, m: crate::drape::Cover, low: f64) -> crate::drape::Cover {
        let (f, waist) = (self.fig, self.band() + 0.034);
        // From where it falls, how much of the hollow above the hips it leaves out, how far it opens
        // for every metre, and whether a band gathers its end.
        let (from, free, open, band) = match self.outfit.top {
            Top::Blazer => (waist, 1.0, 0.30, false),
            Top::Shirt => (0.80, 0.45, 0.14, false),
            Top::TShirt => (0.80, 0.55, 0.12, false),
            Top::Plain => (0.80, 0.35, 0.10, false),
            Top::Sailor => (waist, 1.0, 0.16, false),
            Top::Sweater => (0.78, 0.60, 0.06, true),
            Top::Hoodie => (0.80, 0.70, 0.08, true),
            _ => return m,
        };
        let loose = m.clone().fallen(f.y(from), |a, _| open * (0.75 + 0.25 * a.sin().abs()) * self.outfit.fit.clamp(0.6, 1.6));
        let (hem, held) = (f.y(low), f.y(low + 0.030));
        m.each(|a, y, r| mix(r, loose.far(a, y), free * if band { ramp(hem, held, y) } else { 1.0 })).even(5, [f.y(low - 0.02), f.y(from)])
    }

    /// The outside of a pleated skirt.
    fn pleated(&self) -> crate::drape::Cover {
        let (f, o) = (self.fig, self.outfit);
        let open = 0.11 * o.flare + 0.27 * (o.flare - 1.0).max(0.0);
        let band = self.band();
        f.skirt_cover(band, 0.0055, [0.80 * open, open, 0.62 * open]).each(|_, y, r| r * (1.0 + 0.050 * ramp(f.y(band - 0.015), f.y(band - 0.085), y)))
    }

    fn weigh(&self, m: &mut Mesh) {
        m.paint_skin(|p| self.fig.skin_at(self.bones, p));
    }

    /// The net of the skin from `low` on the body to the end of the sleeves, lifted off it as a top:
    /// down from the collar bones on `form`, above them and round the shoulders close to the skin,
    /// and on the arms as far from it as `sleeve` says, by how far down and in which direction.
    fn lifted(&self, low: f64, ease: f64, end: f64, form: &Form, steps: &[f64], plain: bool, sleeve: impl Fn(f64, Vec3) -> f64) -> Cloth {
        let f = self.fig;
        let joint = f.shoulder();
        let mut m = Cloth::new(&self.net(), |p| p.share > low - 0.045 && p.arm < end + 0.16);
        // Over the chest cloth lies evenly, whatever the net of the skin under it is like.
        let chest = |p: &crate::garment::Point| ramp(1.95, 1.60, p.way) * ramp(0.735, 0.765, p.share) * ramp(0.930, 0.905, p.share) * ramp(-0.01, -0.09, p.arm);
        m.untie(f.g(0.0150), |p| chest(p) > 0.05);
        m.finer(|p| chest(p) > 0.25 && p.arm <= -0.12 && p.share <= 0.885);
        // Arms that hardly show do with the net of the skin.
        m.finer(|p| if p.arm > 0.05 { !plain } else { p.arm > -0.12 || p.share > 0.885 });
        m.spread(50, chest);
        for at in steps {
            m.slice(|p| at - p.arm);
        }
        m.shape(|p| {
            // On the arm: around the line between its joints.
            let round = v(0.0, p.skin.y - joint.y, p.skin.z - joint.z).normalized();
            let t = p.arm.max(-0.12);
            let grow = sleeve(t, round);
            let arm = p.skin + round * grow - Vec3::Y * (0.25 * grow.min(0.020) * ramp(0.1, 0.4, t));
            let skin = p.skin + p.out * (0.6 * ease + 0.0025);
            // Down from the collar bones the cloth has a form of its own, above them it lies on the skin.
            let side = (ramp(0.58, 0.88, p.skin.x / joint.x) * ramp(0.846, 0.892, p.share)).max(ramp(0.868, 0.938, p.share));
            form.beyond(p.skin, f.y(p.share), p.way).lerp(skin.lerp(arm, ramp(0.0, 0.16, p.arm)), side)
        });
        m.iron(9, |p| ramp(0.835, 0.875, p.share) * (1.0 - ramp(0.10, 0.30, p.arm)) * ramp(0.35, 0.60, p.skin.x / joint.x).max(ramp(0.855, 0.890, p.share)));
        // Creases of the skin do not show through.
        let band = self.band();
        m.iron(4, |p| ramp(0.870, 0.845, p.share) * ramp(band + 0.028, band + 0.048, p.share) * ramp(-0.05, -0.20, p.arm) * ramp(0.42, 0.55, p.skin.x / joint.x));
        // Seams and edges run where the cloth lies now, not where the skin below it does.
        for p in m.points.iter_mut().filter(|p| p.arm < 0.0) {
            let own = ramp(-0.10, -0.35, p.arm);
            p.share = mix(p.share, f.share(p.at.y), own);
            p.way = if p.skin.x == 0.0 { p.way } else { mix(p.way, form.way(p.at), own * (1.0 - ramp(0.880, 0.925, p.share) * ramp(0.35, 0.60, p.skin.x / joint.x))) };
        }
        m.lay_picture(120, |p| chest(p) > 0.05);
        m
    }

    /// Torso and sleeves of a top. `open` is where its front edge runs, as an angle by height.
    fn shell(&self, c: &Cut, form: &Form, open: impl Fn(f64) -> f64) -> Mesh {
        let f = self.fig;
        // The sleeves of a jacket stay open at the end.
        let long = c.sleeve > 0.75 && self.outfit.top != Top::Blazer;
        // The cuff begins with a step.
        let steps = if long { vec![c.sleeve - 0.047, c.sleeve - 0.040] } else { Vec::new() };
        let mut m = self.lifted(c.hem, c.ease, c.sleeve, form, &steps, false, |t, round| self.sleeve_room(c, long, t, round));
        m.cut(|p| (p.share - c.hem) * 1.5);
        if c.sleeve > 0.0 {
            m.cut(|p| c.sleeve - p.arm);
        } else {
            m.cut(|p| self.armhole(p.skin.y) - p.arm);
            m.even_edge(8, |p| p.share > 0.80);
        }
        if open(0.940) > 0.0 || open(0.90) > 0.0 || open(c.hem) > 0.0 {
            // Only round the neck: on top of the shoulders front and back lie close together.
            m.cut(|p| if p.skin.x > 0.62 * f.shoulder().x { 1.0 } else { p.way - open(p.share) });
        }
        if let Some(n) = self.worn_neck() {
            self.cut_neck(&mut m, &n);
            if self.outfit.top == Top::TShirt {
                let joint = f.shoulder();
                let mut edge: Vec<Vec3> = m.edge(|p| { let share = f.share(p.at.y); share > 0.80 && p.arm < 0.03 && n.cloth(p.at, share, joint).min(self.neck_top() - share).abs() < 0.014 }).into_iter().map(|i| m.points[i as usize].at).collect();
                // It goes on in the other half.
                if edge.len() > 2 {
                    let (a, b) = (edge[1], edge[edge.len() - 2]);
                    edge.insert(0, v(-a.x, a.y, a.z));
                    edge.push(v(-b.x, b.y, b.z));
                }
                // How far it is over the cloth to the edge.
                let round = |p: Vec3| edge.windows(2).map(|w| { let d = w[1] - w[0]; let t = ((p - w[0]).dot(d) / d.dot(d).max(1e-12)).clamp(0.0, 1.0); (p - w[0] - d * t).len() }).fold(1.0, f64::min);
                *self.bench.knit.borrow_mut() = Some(self.knitted(&m, &round, &|_| -10.0));
            }
        } else if matches!(self.outfit.top, Top::Sweater | Top::Blazer) && c.neck < 0.966 {
            // It ends in one round below the collar of the shirt.
            let round = |p: Vec3| self.neckline(p, if self.outfit.top == Top::Blazer { 0.0555 } else { 0.0500 }, 0.9420, 0.9530, 2.2);
            m.cut(|p| round(p.at));
            m.even_edge(8, |p| p.arm < 0.02 && p.share > 0.80);
            if self.outfit.top == Top::Sweater {
                *self.bench.knit.borrow_mut() = Some(self.knitted(&m, &round, &open));
            }
        } else {
            self.collar_up(&mut m, form, c.neck, matches!(self.outfit.top, Top::TShirt | Top::Plain), &open);
        }
        if self.outfit.trims.iter().any(|t| matches!(t.at, Place::Neck | Place::Front | Place::Double)) {
            *self.bench.seams.borrow_mut() = self.neck_seam(&m);
        }
        m.hem(if self.outfit.top == Top::Blazer { 0.0058 } else { 0.0045 }, |p| if p.arm > 0.05 { 0.030 } else if p.share < c.hem + 0.01 { 0.026 } else { 0.012 });
        // Round the hips it goes with what is worn there.
        for p in m.points.iter_mut().filter(|p| p.share < 0.760 && p.arm < 0.0) {
            let own = ramp(0.760, 0.710, p.share);
            p.pull.iter_mut().for_each(|e| e.1 *= 1.0 - own);
            p.pull.extend(f.skin_at(self.bones, p.at).iter().map(|e| (e.0, f64::from(e.1) * own)));
            p.gather();
        }
        let m = self.top_mesh(&m, false);
        *self.bench.worn.borrow_mut() = Some(crate::fit::Worn::new(&m));
        m
    }

    /// What lies over what round the neck, for good: the lower one of two pieces gives way under the
    /// upper one, seen from a place deep in the chest, and what a collar hides of the edge below it
    /// goes.
    fn settle(&self, out: &mut [Piece]) {
        // A suit lies under shorts and trousers, however close they sit: nobody sees it sink in there.
        if let Some(over) = out.iter().find(|p| p.name == "trousers").map(|p| crate::fit::Worn::new(&p.mesh)) {
            for m in out.iter_mut().filter(|p| matches!(p.name, "swimsuit" | "swim_bottom" | "swim_top")).map(|p| &mut p.mesh) {
                let mut ways = m.clone();
                ways.smooth_normals();
                for (p, n) in m.pos.iter_mut().zip(&ways.nrm) {
                    // The lining faces the other way.
                    if let Some((n, far)) = [*n, *n * -1.0].into_iter().find_map(|n| over.outside(*p, n, 0.014).map(|far| (n, far))) {
                        *p += n * (far - 0.0024).min(0.0);
                    }
                }
            }
        }
        const ORDER: [&str; 6] = ["shirt", "collar", "dickey", "top", "border", "lapel"];
        // The collar of a sailor or a shirt lies on the top, that of a shirt under something below it.
        let inner = matches!(self.outfit.top, Top::Sweater | Top::Blazer);
        let rank = |n: &str| match n { "collar" if !inner => Some(7), "dickey" => Some(2), n => ORDER.iter().position(|o| *o == n) };
        let f = self.fig;
        let deep = v(0.0, f.y(0.872), f.g(-0.020));
        let found: Vec<(usize, usize)> = out.iter().enumerate().filter_map(|(i, p)| Some((rank(p.name)?, i))).collect();
        for (r, i) in &found {
            let over: Vec<crate::fit::Worn> = found.iter().filter(|(q, _)| q > r && *q != 2).map(|(_, k)| crate::fit::Worn::new(&out[*k].mesh)).collect();
            if over.is_empty() {
                continue;
            }
            let g = &mut out[*i].mesh;
            for p in g.pos.iter_mut().filter(|p| p.y > f.y(0.840) && p.x.abs() < 0.92 * f.shoulder().x) {
                let d = (*p - deep).normalized();
                for o in &over {
                    if let Some(far) = o.inside(*p, d, 0.030) {
                        if far < 0.0020 {
                            *p += d * (far - 0.0020);
                        }
                    }
                }
            }
        }
    }

    /// The band of a sweater round its neck and down the V: a strip of the cloth itself, raised a little.
    fn knitted(&self, cloth: &Cloth, round: &impl Fn(Vec3) -> f64, open: &impl Fn(f64) -> f64) -> Mesh {
        let f = self.fig;
        let wide = f.g(0.0118);
        // Below the point of the V it goes round it.
        let tip = 0.862;
        let slant = |p: &crate::garment::Point| ((p.way - open(p.share)).max(0.0) * 0.115 * f.shape.height).far(1.25 * (tip - p.share).max(0.0) * f.shape.height);
        let far = |p: &crate::garment::Point| if p.skin.x > 0.62 * f.shoulder().x { round(p.at) } else { round(p.at).min(slant(p)) };
        let mut m = cloth.clone();
        m.cut(|p| if p.arm > 0.6 || p.share < 0.83 { -1.0 } else { wide - far(p) });
        m.raise(0.0022);
        let mid = f.g(-0.026);
        self.both(m.mesh(|_, _| 0, |_, p| {
            // Metres along it, the V below and the round above.
            let along = if slant(p) < round(p.at) && p.at.z > mid { p.at.y - f.y(0.950) } else { p.at.x.max(0.0).atan2(p.at.z - mid) * f.g(0.060) };
            [(0.40 + along) as f32, (far(p) / wide).clamp(0.0, 1.0) as f32]
        }))
    }

    /// Both halves of a top with their places in its picture; `lined` gives wide sleeves an inside of
    /// their own colour.
    fn top_mesh(&self, m: &Cloth, lined: bool) -> Mesh {
        let joint = self.fig.shoulder();
        let round = |p: &crate::garment::Point| ((-54.0 - (p.skin.y - joint.y).atan2(p.skin.z - joint.z).to_degrees()) / 360.0).rem_euclid(1.0);
        self.both(m.mesh(
            |p, lining| {
                let arm = p.iter().map(|p| p.arm).sum::<f64>() / p.len() as f64;
                if lined && lining && arm > 0.3 {
                    return 2;
                }
                let (low, high) = p.iter().map(|p| round(p)).fold((1.0, 0.0), |(a, b): (f64, f64), k| (a.min(k), b.max(k)));
                if arm > 0.015 { 1 + 2 * u8::from(high - low > 0.5) } else { 0 }
            },
            |kind, p| match kind {
                0 => torso_uv(p.way, p.share),
                2 => [0.25, 0.379],
                // What lies across the seam goes on beyond the end.
                _ => sleeve_uv(p.arm.max(-0.035), round(p) + f64::from(u8::from(kind == 3 && round(p) < 0.5))),
            },
        ))
    }

    /// From where the skin of the body ends at the foot of the neck up to a neckline, `share` high on
    /// the form: every column leaves as the cloth arrives and ends upright. Where no collar hides it,
    /// a `bare` one climbs over the shoulders: lowest in front, highest at the sides.
    fn collar_up(&self, m: &mut Cloth, form: &Form, share: f64, bare: bool, open: &impl Fn(f64) -> f64) {
        const STEPS: usize = 5;
        let f = self.fig;
        let mut row = m.edge(|p| p.share > 0.925 && p.arm < 0.2);
        let foot: Vec<crate::garment::Point> = row.iter().map(|i| m.points[*i as usize].clone()).collect();
        let come = m.arrives(&row);
        let y = f.y(share);
        let [_, w, front, back, _] = lookup(&form.0, y);
        let mid = 0.5 * (front + back);
        let round = |p: Vec3| if p.x == 0.0 { if p.z > mid { 0.0 } else { PI } } else { (p.x / w).atan2((p.z - mid) / (0.5 * (front - back))) };
        let first = foot.first().map_or(0.0, |p| round(p.at));
        let ways: Vec<f64> = foot.iter().map(|p| mix(open(share), PI, (round(p.at) - first) / (PI - first))).collect();
        let climbs = |way: f64| way.sin().max(0.0).raised(1.3);
        let climb = if bare { foot.iter().zip(&ways).filter(|(_, w)| climbs(**w) > 0.35).map(|(p, w)| (p.at.y + f.g(0.0060) - y) / climbs(*w)).fold(0.0, f64::max) } else { 0.0 };
        let ends: Vec<Vec3> = ways.iter().map(|w| form.at(*w, y + climb * climbs(*w))).collect();
        for k in 1..=STEPS {
            let t = k as f64 / STEPS as f64;
            let (t2, t3) = (t * t, t * t * t);
            let next = foot
                .iter()
                .zip(&come)
                .zip(&ends)
                .map(|((p, d), q)| {
                    let far = (*q - p.at).len();
                    let at = p.at * (2.0 * t3 - 3.0 * t2 + 1.0) + *d * (far * (t3 - 2.0 * t2 + t)) + *q * (3.0 * t2 - 2.0 * t3) + Vec3::Y * (0.8 * far * (t3 - t2));
                    let at = if p.at.x == 0.0 { v(0.0, at.y, at.z) } else { at };
                    crate::garment::Point { at, skin: at, way: mix(p.way, round(at), t), share: mix(p.share, share, t), ..p.clone() }
                })
                .collect();
            row = m.grow(&row, next);
        }
    }

    /// Both halves of what was cut from the left half of the skin.
    fn both(&self, m: Mesh) -> Mesh {
        let mut other = m.clone();
        other.uv.iter_mut().for_each(|u| u[0] = 1.0 - u[0]);
        self.halves(m, other)
    }

    /// The same for two that need not be alike: both are given as left halves.
    fn halves(&self, mut m: Mesh, mut other: Mesh) -> Mesh {
        // The middle line belongs to both: pulled by one side more, it would open in a pose.
        for (s, _) in [&mut m, &mut other].into_iter().flat_map(|m| m.skin.iter_mut().zip(&m.pos)).filter(|(_, p)| p.x == 0.0) {
            let mut w: Vec<(u8, f64)> = Vec::new();
            for (b, k) in s.iter().flat_map(|e| [(e.0, f64::from(e.1)), (self.pair(e.0), f64::from(e.1))]) {
                match w.iter_mut().find(|e| e.0 == b) {
                    Some(e) => e.1 += k,
                    None => w.push((b, k)),
                }
            }
            *s = crate::body::pack(w);
        }
        let mut other = other.mirrored();
        other.skin.iter_mut().for_each(|s| s.iter_mut().for_each(|e| e.0 = self.pair(e.0)));
        m.append(&other);
        m
    }

    /// The skin all clothes are cut from.
    fn net(&self) -> std::sync::Arc<crate::body::Net> {
        self.bench.net.get_or_init(|| std::sync::Arc::new(self.fig.net(self.bones))).clone()
    }

    /// The same bone on the other side.
    fn pair(&self, b: u8) -> u8 {
        let n = &self.bones[b as usize].name;
        let other = if let Some(t) = n.strip_prefix("left") { format!("right{t}") } else if let Some(t) = n.strip_prefix("right") { format!("left{t}") } else { return b };
        self.bones.iter().position(|x| x.name == other).expect("pair") as u8
    }

    /// Cloth lying on a form: rows of (angle, height share), `off` metres above it.
    fn drape(&self, form: &Form, rows: &[Vec<[f64; 2]>], off: impl Fn(f64, f64) -> f64) -> Mesh {
        let (nj, ni) = (rows.len() as f64 - 1.0, rows[0].len() as f64 - 1.0);
        let mut pts: Vec<Vec<Vec3>> = rows
            .iter()
            .enumerate()
            .map(|(j, r)| r.iter().enumerate().map(|(i, p)| form.off(p[0], self.fig.y(p[1]), off(i as f64 / ni, j as f64 / nj))).collect())
            .collect();
        if let Some(on) = &*self.bench.worn.borrow() {
            // Round the neck the form is better than what was cut there; see [`Tailor::settle`].
            let (high, low) = (self.fig.y(0.940), self.fig.y(0.912));
            laid(&mut pts, on, |j, i| off(i as f64 / ni, j as f64 / nj), |y| ramp(high, low, y));
        }
        let mut m = Mesh::grid(&pts, |j, i| [(i as f64 / ni) as f32, (j as f64 / nj) as f32]);
        m.thicken(0.0016);
        self.weigh(&mut m);
        m
    }

    /// A strip between two curves over the left half, mirrored to the right. Curves are keyed
    /// from the front (0) to the back (1) and give (angle in degrees, height share).
    fn strip(&self, form: &Form, outer: &[[f64; 2]], inner: &[[f64; 2]], n: usize, off: impl Fn(f64, f64) -> f64) -> Mesh {
        let rows: Vec<Vec<[f64; 2]>> = (0..=5)
            .map(|j| {
                (0..=n)
                    .map(|i| {
                        let t = i as f64 / n as f64;
                        let a = spline(outer, t * (outer.len() - 1) as f64);
                        let b = spline(inner, t * (inner.len() - 1) as f64);
                        let k = f64::from(j) / 5.0;
                        [mix(a[0], b[0], k).to_radians(), mix(a[1], b[1], k)]
                    })
                    .collect()
            })
            .collect();
        let half = self.drape(form, &rows, off);
        let mut other = half.mirrored();
        self.weigh(&mut other);
        let mut m = half;
        m.append(&other);
        m
    }

    /// Everything worn, in drawing order.
    pub fn build(&self) -> Vec<Piece> {
        // Each garment is painted again only when a colour of its own has changed, or the way it is cut.
        let (o, form) = (self.outfit, format!("{:?}", self.outfit.in_form()));
        let mut out = Vec::new();
        // Neither half looks at the measures of the other.
        let trunk = format!("{:?}", Outfit { flare: 1.0, hem: 0.0, socks: 0.0, shoes: Shoes::None, ..o.in_form() });
        let legs = format!("{:?}", Outfit { sleeve: 0.0, puff: 0.0, fit: 1.0, neckline: None, ..o.in_form() });
        let sewn = std::cell::Cell::new(0);
        let mut step = |what: &str, colours: String, sew: &dyn Fn(&mut Vec<Piece>)| crate::paint::painted_once(&format!("clothes: {what} {colours} {}", match what { "upper" => &trunk, "lower" => &legs, _ => &form }), || sew(&mut out));
        step("swimsuit", format!("{:?} {:?}", o.swim, o.suits), &|out| { self.suits(out); sewn.set(out.len()) });
        step("legs", format!("{:?}", o.sock_color), &|out| self.legs(out));
        step("lower", format!("{:?}", (o.bottom_color, o.bottom_trim, o.ink[1])), &|out| self.lower(out));
        step("upper", format!("{:?}", (o.top_color, o.trim, o.neck_color, o.ink[0], o.bottom_color, o.belt)), &|out| self.upper(out));
        self.bench.worn.borrow_mut().take();
        // Bows, rings and frills of a suit find no room in shorts or trousers.
        if let Some(high) = out.iter().find(|p| p.name == "trousers").map(|p| p.mesh.pos.iter().map(|p| p.y).fold(f64::MIN, f64::max)) {
            let mut k = 0;
            out.retain(|p| { k += 1; k > sewn.get() || matches!(p.name, "swimsuit" | "swim_top" | "swim_bottom") || p.mesh.pos.iter().any(|q| q.y > high - self.fig.g(0.004)) });
        }
        self.settle(&mut out);
        let mut step = |what: &str, colours: String, sew: &dyn Fn(&mut Vec<Piece>)| crate::paint::painted_once(&format!("clothes: {what} {colours} {form}"), || sew(&mut out));
        step("feet", format!("{:?}", (o.shoe_color, o.sole_color, o.sock_color, o.bottom_color, o.boot_straps, self.skin)), &|out| self.feet(out));
        // What is drawn or sewn on them, and worn over them, looks at all that lies below.
        let all = format!("{o:?}");
        if !o.prints.is_empty() {
            step("prints", all.clone(), &|out| self.printed(out));
        }
        step("trims", all, &|out| self.trims(out));
        step("layers", format!("{:?}", (o.layer, o.apron, o.cape)), &|out| self.layered(out));
        step("coat", format!("{:?} {:?}", o.coat, o.belt), &|out| { self.coat(out); self.hip_belt(out) });
        step("threads", format!("{o:?}"), &|out| self.threads(out));
        // Crocheted cloth lets through what is under it; that of teenagers is lined.
        if self.fig.whole() && o.fabric.contains(&Some(Fabric::Crochet)) && !crate::paint::raised() {
            for p in out.iter_mut().filter(|p| matches!(p.name, "top" | "skirt")) {
                let Some(l) = p.image.laid.clone().filter(|l| l.fabric == Fabric::Crochet) else { continue };
                let (w, h) = (p.image.w, p.image.h);
                let px = p.image.pixels().into_iter().enumerate().map(|(i, c)| {
                    let at = l.at(((i % w) as f64 + 0.5) / w as f64, 1.0 - ((i / w) as f64 + 0.5) / h as f64);
                    [c[0], c[1], c[2], if at.is_some_and(|q| weave::crocheted(q) > 0.0004) { 0 } else { 255 }]
                }).collect();
                p.image = Image::from_rgba(w, h, px);
                p.image.laid = Some(l);
            }
        }
        out
    }

    /// Gives small pieces the threads of their cloth: collars, lapels, flaps, ribbons and the like.
    fn threads(&self, out: &mut [Piece]) {
        for p in out.iter_mut().filter(|p| p.image.laid.is_none() && p.image.holes().is_none()) {
            let Some(fabric) = self.made_of(p.name) else { continue };
            let size = crate::maps::spread(&p.mesh);
            if size.iter().any(|s| !(0.015..4.0).contains(s)) { continue }
            let cloth = Flat { fabric, size, lay: Lay::Whole };
            // Threads need room in the maps of a file.
            let many = |have: usize, metres: f64| have.max(((metres / 0.00045) as usize).next_power_of_two().clamp(32, 512));
            let old = p.image.clone();
            p.image = Image::paint(many(old.w, size[0]), many(old.h, size[1]), |u, w| cloth.on(old.sample(u, w)));
        }
    }

    /// What is left of the skin once the clothes are on.
    pub fn shows_skin(&self, p: Vec3) -> bool {
        let f = self.fig;
        let o = self.outfit;
        let share = f.share(p.y);
        if self.bare_neck(p) == Some(true) && o.coat.is_none() {
            return true;
        }
        // Beside an armhole it goes on a little way under the cloth, up over the shoulder too.
        if share > 0.895 && o.sleeve <= 0.0 && o.coat.is_none() && !matches!(o.top, Top::Tabard | Top::Gown | Top::Tunic) && self.past_the_armhole(p) > 0.0 {
            return true;
        }
        if share > 0.80 && p.x.abs() > f.g(0.09) {
            let t = (p.x.abs() - f.shoulder().x) / f.arm_length();
            return if o.coat.is_none() && o.sleeve <= 0.0 { self.past_the_armhole(p) > 0.0 } else { t > if o.coat.is_some_and(|c| c.kind == Long::Hooded) { 0.90 } else { o.sleeve - 0.06 } };
        }
        if share > 0.6 {
            // Only the neck, and the throat in a sailor's V.
            if o.top == Top::Kimono {
                return share > 0.872 && self.in_neck(p);
            }
            let throat = (o.top == Top::Sailor && share > 0.895 && p.z > f.g(-0.070) && p.x.abs() < f.g(0.062)) || (matches!(o.top, Top::Gown | Top::Tunic) && share > 0.872 && (self.in_neck(p) || (o.top == Top::Tunic && share > 0.886 && p.z > 0.0 && p.x.abs() < f.g(0.026))));
            return throat || (share > 0.957 && p.x.abs() < f.g(0.060));
        }
        let covered = match o.bottom {
            Bottom::Skirt | Bottom::Sarong => 0.575,
            Bottom::Pants | Bottom::Hose => if self.barefoot() || self.own_feet() { 0.075 } else { 0.0 },
            Bottom::Shorts => o.hem + 0.02,
            // Its hem goes up when a leg is lifted.
            Bottom::Wrap => (o.top_hem + 0.03).max(0.27),
            Bottom::None => 0.575,
        };
        share < covered && !(self.strapped() && share < 0.24) && share > o.socks - 0.02 && (share > 0.02 || self.barefoot() || self.own_feet())
    }

    /// Whether a teenager's own feet, which are not modelled under socks, show in low shoes.
    pub fn own_feet(&self) -> bool {
        !self.fig.whole() && matches!(self.outfit.shoes, Shoes::Loafers | Shoes::Sneakers | Shoes::Sandals | Shoes::Flops | Shoes::Slides | Shoes::Strapped | Shoes::Huaraches | Shoes::Espadrilles | Shoes::Water) && self.outfit.socks <= 0.02 && self.outfit.bottom != Bottom::Hose
    }

    pub fn barefoot(&self) -> bool {
        self.outfit.shoes == Shoes::None && self.outfit.socks <= 0.02
    }

    /// Knee-high boots with straps.
    fn strapped(&self) -> bool {
        self.outfit.shoes == Shoes::Boots && self.outfit.boot_straps.is_some()
    }

    fn upper(&self, out: &mut Vec<Piece>) {
        let o = self.outfit;
        if o.top == Top::Tabard {
            self.tabard(out);
            return;
        }
        if matches!(o.top, Top::Tunic | Top::Gown) {
            self.medieval(out);
            return;
        }
        if o.top == Top::Kimono {
            self.kimono(out);
            return;
        }
        if o.top == Top::None {
            // A scarf needs no collar.
            if o.neck == Neck::Scarf {
                self.neckwear(out, &self.fig.torso(0.0), 0.940, 0.0);
            }
            return;
        }
        let c = self.cut();
        let form = self.form(&c);
        let base = o.top_color;
        let dark = shade_of(base);
        let ink = times(base, 0.52);
        let long = o.sleeve > 0.75;
        let ribbed = matches!(o.top, Top::Sweater | Top::Hoodie);
        // Drawing shared by all tops: side seam, shoulder seam and cuffs.
        let folds = self.top_of(self.fabric(0));
        let print = self.top_print();
        let common = move |s: Spot, mut p: Rgb| -> Rgb {
            p = print(s, p);
            match s {
                Spot::Torso(a, y) => {
                    p = seam(p, (a.abs() - PI * 0.53) * 0.09, y, false);
                    if ribbed { p } else { seam(p, y - c.hem - 0.014, a * 0.09, true) }
                }
                Spot::Lining => p,
                Spot::Sleeve(t, _, k) => {
                    p = seam(p, (t - 0.035) * 0.3, k * 0.16, false);
                    if long { p } else { seam(p, (o.sleeve - 0.05 - t) * 0.3, k * 0.16, true) }
                }
            }
        };
        let closed = |_: f64| 0.0;
        let push = |out: &mut Vec<Piece>, name, mesh, image| out.push(Piece { name, mesh, image, double_sided: true });
        let cuff = move |s: Spot| matches!(s, Spot::Sleeve(t, _, _) if t > o.sleeve - 0.042);
        // The ribbed band that was knitted round the neck.
        let rib_band = |out: &mut Vec<Piece>| {
            let Some(band) = self.bench.knit.borrow_mut().take() else { return };
            let (c, deep) = (o.trim, shade_of(o.trim));
            push(out, "border", band, Image::paint(2048, 48, |u, w| {
                let rib = ramp(-0.5, 0.4, (u * 250.0 * 2.0 * PI).sin());
                let p = mix3(c, deep, 0.75 * (1.0 - rib) + 0.35 * ramp(0.22, 0.0, w));
                mix3(p, times(deep, 0.7), edge((w - 0.93).abs() - 0.03, 0.04))
            }));
        };
        let paint = |f: &dyn Fn(Spot) -> Rgb| Image::paint(FINE, FINE, |u, w| { let s = spot(u, w); folds.on(f(s), s) });
        match o.top {
            Top::Sailor => {
                // Its edge stays under the collar all the way round.
                let inner = [[0.0, 0.884], [24.0, 0.912], [42.0, 0.938], [62.0, 0.957], [84.0, 0.965], [105.0, 0.967], [122.0, 0.967], [138.0, 0.967], [152.0, 0.967], [166.0, 0.967], [180.0, 0.967]];
                let mut top = self.shell(&c, &form, |y| Self::v_open(y, 0.866, 0.955, 84.0));
                // The inner rim of the collar as it is seen from above: way round the neck, distance.
                let f = self.fig;
                let y = f.y(0.955);
                let [_, _, front, back, _] = lookup(&form.0, y);
                let round = |p: Vec3| { let z = p.z - 0.5 * (front + back); [p.x.abs().atan2(z).to_degrees(), p.x.far(z)] };
                let rim: Vec<[f64; 2]> = (0..=36).map(|i| { let a = 5.0 * f64::from(i); round(form.at(a.to_radians(), f.y(lookup(&inner, a)[1]))) }).collect();
                for p in top.pos.iter_mut().filter(|p| p.y > f.y(0.895)) {
                    let [way, far] = round(*p);
                    // On the shoulders; behind, the collar lies close and covers it as it is.
                    let own = ramp(132.0, 104.0, way);
                    let edge = lookup(&rim, way)[1] + 0.016;
                    if far < edge && own > 0.0 {
                        // Tucked out and down under the collar in one narrow band, still one cloth.
                        let k = 1.0 - far / edge;
                        let (z, wide) = (0.5 * (front + back), mix(1.0, (edge + 0.003 * k) / far.max(1e-6), own));
                        *p = v(p.x * wide, p.y - own * (0.004 + 0.012 * k), z + (p.z - z) * wide);
                    }
                }
                *self.bench.worn.borrow_mut() = Some(crate::fit::Worn::new(&top));
                push(out, "top", top, paint(&|s| {
                    let mut p = common(s, base);
                    if cuff(s) {
                        p = o.trim;
                        if let Spot::Sleeve(t, _, _) = s {
                            for k in [0.012, 0.022] {
                                p = mix3(p, [1.0; 3], edge((o.sleeve - k - t).abs() * 0.3 - 0.0008, 0.0008));
                            }
                        }
                    }
                    p
                }));
                let outer = SAILOR;
                let collar = self.strip(&form, &outer, &inner, 34, |i, j| 0.0045 + 0.004 * (PI * j).sin() + (0.0055 * (PI * i).sin().powi(2) + 0.0125 * (-((i - 0.50) / 0.15).powi(2)).exp()) * (1.0 - 0.6 * j));
                push(out, "collar", collar, Image::paint(64, 256, |_, w| {
                    let mut p = o.trim;
                    for k in [0.13, 0.22] {
                        p = mix3(p, [1.0; 3], edge((w - k).abs() - 0.016, 0.012));
                    }
                    p
                }));
                // The cloth that fills the V.
                let dickey: Vec<Vec<[f64; 2]>> = (0..=6)
                    .map(|j| {
                        let t = f64::from(j) / 6.0;
                        (0..=10).map(|i| [mix(-1.0, 1.0, f64::from(i) / 10.0) * mix(4.0, 37.0, t).to_radians(), mix(0.862, 0.916, t)]).collect()
                    })
                    .collect();
                push(out, "dickey", self.drape(&form, &dickey, |_, _| 0.0012), Image::paint(32, 64, |_, w| mix3(base, o.trim, edge((w - 0.86).abs() - 0.03, 0.02))));
                self.neckwear(out, &form, 0.866, 0.185);
            }
            Top::Shirt => {
                push(out, "top", self.shell(&c, &form, closed), paint(&|s| Self::placket(common(s, base), s, dark, ink, 0.70)));
                self.shirt_collar(out, &form, base, false);
                self.neckwear(out, &form, 0.950, 0.185);
            }
            Top::TShirt => {
                push(out, "top", self.shell(&c, &form, closed), paint(&|s| {
                    let mut p = common(s, base);
                    if let Spot::Torso(a, y) = s {
                        // A star on the chest.
                        let q = [a * 0.09, y - 0.845];
                        // One tenth of it is a wedge between a point and a notch.
                        let (r, t) = (q[0].far(q[1]), q[0].atan2(q[1]));
                        let t = (t.rem_euclid(PI * 0.4) - PI * 0.2).abs();
                        let t = PI * 0.2 - t;
                        let (point, notch) = ([0.029, 0.0], [0.0118 * (PI * 0.2).cos(), 0.0118 * (PI * 0.2).sin()]);
                        let (dx, dy) = (notch[0] - point[0], notch[1] - point[1]);
                        let side = ((r * t.cos() - point[0]) * dy - (r * t.sin() - point[1]) * dx) / dx.far(dy);
                        if o.weave == Weave::Plain && o.neckline.is_none() {
                            p = mix3(p, o.trim, edge(side, 0.0012));
                        }
                    }
                    if let Spot::Sleeve(t, _, _) = s {
                        p = mix3(p, o.trim, edge(o.sleeve - 0.045 - t, 0.004));
                    }
                    p
                }));
                rib_band(out);
                self.neckwear(out, &form, 0.950, 0.185);
            }
            Top::Plain => {
                push(out, "top", self.shell(&c, &form, closed), paint(&|s| self.plain_paint(s, common(s, base))));
                self.neckwear(out, &form, 0.950, 0.185);
            }
            Top::Sweater => {
                self.under_shirt(out);
                let neck = |y: f64| Self::v_open(y, 0.862, 0.950, 46.0);
                push(out, "top", self.shell(&c, &form, neck), paint(&|s| {
                    let mut p = common(s, base);
                    let rib = |x: f64| 0.35 * ramp(0.55, 0.9, (x * 2.0 * PI).sin());
                    match s {
                        Spot::Torso(a, y) => {
                            if y < c.hem + 0.030 {
                                p = mix3(p, dark, rib(a * 26.0));
                                p = mix3(p, o.trim, edge((y - c.hem - 0.023).abs() - 0.003, 0.0012));
                            }
                        }
                        Spot::Sleeve(t, k, _) if cuff(s) => p = mix3(p, dark, rib(k * 13.0) + 0.0 * t),
                        Spot::Sleeve(..) | Spot::Lining => {}
                    }
                    p
                }));
                rib_band(out);
            }
            Top::None | Top::Tunic | Top::Gown | Top::Tabard | Top::Kimono => {}
            Top::Hoodie => {
                self.hoodie(out, &c, &form, &common, &folds);
                self.neckwear(out, &form, 0.940, 0.185);
            }
            Top::Blazer => {
                self.under_shirt(out);
                let neck = |y: f64| if y < 0.660 { 0.55 * ((0.660 - y) / 0.04).max(0.0).powi(2) * 0.6 } else { Self::v_open(y, 0.790, 0.962, 34.0) };
                push(out, "top", self.shell(&c, &form, neck), paint(&|s| {
                    let mut p = common(s, base);
                    match s {
                        Spot::Torso(a, y) => {
                            p = mix3(p, ink, 0.7 * edge((a - 0.02).abs() * 0.09 - if y < 0.790 { 0.0008 } else { -1.0 }, 0.0012));
                            // A crest.
                            let q = [a * 0.09 - 0.071, y - 0.869];
                            let shield = q[0].abs().max(-q[1] * 0.9 + q[0].abs() * 0.6).max(q[1]) - 0.0115;
                            p = mix3(p, hex(0xf0c75e), edge(shield, 0.001));
                            p = mix3(p, o.trim, edge(shield + 0.0025, 0.001));
                            p = mix3(p, hex(0xf0c75e), edge(oval(q, [0.0, 0.001], [0.0045, 0.0045], 0.0), 0.001));
                        }
                        Spot::Lining => {}
                        Spot::Sleeve(t, k, _) => {
                            for b in [0.025, 0.055] {
                                p = mix3(p, hex(0xf0c75e), edge(oval([t * 0.3, k * 0.08], [(o.sleeve - b) * 0.3, 0.052], [0.0036, 0.0036], 0.0), 0.001));
                            }
                        }
                    }
                    p
                }));
                let outer = LAPEL;
                let inner = [[0.0, 0.790], [9.0, 0.825], [17.0, 0.862], [24.0, 0.895], [28.0, 0.913], [32.0, 0.930], [52.0, 0.955], [90.0, 0.964], [135.0, 0.966], [180.0, 0.966]];
                let lapel = self.strip(&form, &outer, &inner, 40, |_, j| 0.0045 + 0.0055 * (PI * j).sin() + 0.0030 * (1.0 - j));
                self.jacket(out, &c, &form, base);
                push(out, "lapel", lapel, Image::paint(256, 64, |u, w| {
                    let p = mix3(times(base, 0.94), dark, 0.8 * edge((w - 0.07).abs() - 0.012, 0.02));
                    mix3(p, ink, 0.8 * edge((u - 0.425).abs() - 0.004, 0.004))
                }));
            }
        }
    }

    /// What is sewn onto a jacket, each with a body of its own: the edge that closes over the other
    /// side, flaps on the pockets and buttons; and the cuffs of the shirt that look out of its sleeves.
    fn jacket(&self, out: &mut Vec<Piece>, c: &Cut, form: &Form, base: Rgb) {
        let (f, s) = (self.fig, c.sleeve);
        let rows = |n: i32, from: [f64; 2], to: [f64; 2]| -> Vec<Vec<[f64; 2]>> {
            (0..=n).map(|j| (0..=6).map(|i| [mix(from[0], to[0], f64::from(i) / 6.0), mix(from[1], to[1], f64::from(j) / f64::from(n))]).collect()).collect()
        };
        let mut sewn = self.drape(form, &rows(12, [-0.045, 0.664], [0.30, 0.788]), |i, j| 0.0068 * ramp(1.0, 0.60, i) * ramp(0.0, 0.16, j) - 0.0024);
        for side in [1.0, -1.0] {
            let a = 0.066 / 0.09;
            let (l, r) = (side * a - 0.29, side * a + 0.29);
            sewn.append(&self.drape(form, &rows(4, [l, 0.683], [r, 0.704]), |_, j| 0.0030 + 0.0035 * (1.0 - j)));
        }
        out.push(Piece { name: "flaps", mesh: sewn, image: Image::flat(base), double_sided: true });
        let mut buttons = Mesh::default();
        for b in BUTTONS {
            let (a, y) = (0.012 / 0.09, f.y(b));
            let (at, out) = (form.off(a, y, 0.0062), form.off(a, y, 0.0162));
            buttons.append(&Self::button(at, (out - at).normalized(), 0.0060 * f.shape.height));
        }
        self.weigh(&mut buttons);
        out.push(Piece { name: "buttons", mesh: buttons, image: Image::flat(hex(0xf0c75e)), double_sided: true });
        if s > 0.75 {
            let mut m = self.lifted(c.hem, 0.004, s + 0.034, form, &[], false, |_, _| 0.0052);
            m.cut(|p| p.arm - (s - 0.075));
            m.cut(|p| s + 0.030 - p.arm);
            m.hem(0.0026, |_| 0.016);
            out.push(Piece { name: "cuffs", mesh: self.top_mesh(&m, false), image: Image::flat(hex(0xfafafc)), double_sided: true });
        }
    }

    /// Front edge of a V neck: closed below `low`, `wide` degrees at `high`.
    fn v_open(y: f64, low: f64, high: f64, wide: f64) -> f64 {
        wide.to_radians() * ((y - low) / (high - low)).clamp(0.0, 1.0).raised(0.85)
    }

    fn placket(mut p: Rgb, s: Spot, dark: Rgb, ink: Rgb, low: f64) -> Rgb {
        if let Spot::Torso(a, y) = s {
            let x = a * 0.09;
            for e in [-0.008, 0.008] {
                p = mix3(p, dark, 0.9 * edge((x - e).abs() - 0.0005, 0.0011));
            }
            for i in 0..6 {
                let b = low + 0.035 + 0.040 * f64::from(i);
                p = mix3(p, ink, 0.8 * edge(oval([x, y], [0.0, b], [0.0032, 0.0032], 0.0), 0.0012));
                p = mix3(p, [1.0; 3], edge(oval([x, y], [0.0, b], [0.0022, 0.0022], 0.0), 0.0010));
            }
        }
        p
    }

    /// A white shirt whose collar and front show under a sweater or blazer.
    fn under_shirt(&self, out: &mut Vec<Piece>) {
        let c = Cut { hem: UNDER, neck: 0.974, ease: 0.0045, loose: 0.2, sleeve: 0.25, sleeve_ease: 0.003, puff: 0.0 };
        let form = self.form(&c);
        let white = hex(0xfafafc);
        let (dark, ink) = (shade_of(white), hex(0x8c90a8));
        let mut m = self.shell(&c, &form, |_| 0.0);
        // Only the front and the neck are ever seen.
        let g = self.fig;
        let keep = |p: Vec3| p.y > g.y(0.76) && p.x.abs() < g.g(0.064) && (p.z > g.g(-0.025) || p.y > g.y(0.95));
        m.quads.retain(|q| q.iter().all(|i| keep(m.pos[*i as usize])));
        out.push(Piece { name: "shirt", mesh: m, image: Image::paint(1024, 1024, |u, w| Self::placket(white, spot(u, w), dark, ink, 0.70)), double_sided: true });
        self.shirt_collar(out, &form, white, true);
        if self.outfit.neck == Neck::Bow {
            // A bow lies on the outer layer, which is not made yet.
            self.bench.worn.borrow_mut().take();
            self.neckwear(out, &self.form(&self.cut()), 0.940, 0.0);
        } else {
            self.neckwear(out, &form, 0.950, if self.outfit.top == Top::Blazer { 0.142 } else { 0.110 });
        }
    }

    /// `tucked` keeps it inside the neck of what is worn over the shirt.
    fn shirt_collar(&self, out: &mut Vec<Piece>, form: &Form, c: Rgb, tucked: bool) {
        let outer = if tucked {
            [[15.0, 0.922], [25.0, 0.945], [48.0, 0.966], [90.0, 0.971], [135.0, 0.971], [180.0, 0.971]]
        } else {
            [[25.0, 0.913], [34.0, 0.938], [54.0, 0.956], [90.0, 0.963], [135.0, 0.963], [180.0, 0.962]]
        };
        let inner = [[2.0, 0.958], [18.0, 0.966], [50.0, 0.976], [90.0, 0.981], [135.0, 0.984], [180.0, 0.985]];
        let m = self.strip(form, &outer, &inner, 24, |i, j| 0.0045 + 0.0040 * (1.0 - j) + 0.002 * (1.0 - i));
        let dark = shade_of(c);
        out.push(Piece { name: "collar", mesh: m, image: Image::paint(64, 64, |_, w| mix3(c, dark, 0.8 * edge((w - 0.12).abs() - 0.02, 0.03))), double_sided: true });
    }

    fn hoodie(&self, out: &mut Vec<Piece>, c: &Cut, form: &Form, common: &dyn Fn(Spot, Rgb) -> Rgb, folds: &Relief) {
        let o = self.outfit;
        let base = o.top_color;
        let dark = shade_of(base);
        let cloth = Flat { fabric: folds.fabric, size: [0.24, 0.14], lay: Lay::Whole };
        let mesh = self.shell(c, form, |_| 0.0);
        let image = Image::paint(FINE, FINE, |u, w| {
            let s = spot(u, w);
            let mut p = common(s, base);
            let rib = |x: f64| 0.6 * ramp(0.4, 0.9, (x * 2.0 * PI).sin());
            match s {
                Spot::Torso(a, y) if y < 0.660 => {
                    p = mix3(base, dark, rib(a * 22.0));
                    p = mix3(p, times(base, 0.6), edge((y - 0.660).abs() - 0.0008, 0.0012));
                }
                Spot::Sleeve(t, k, _) if t > o.sleeve - 0.042 => p = mix3(base, dark, rib(k * 10.0)),
                _ => {}
            }
            folds.on(p, s)
        });
        out.push(Piece { name: "top", mesh, image, double_sided: true });
        // Pouch pocket.
        let rows: Vec<Vec<[f64; 2]>> = (0..=8)
            .map(|j| {
                let t = f64::from(j) / 8.0;
                let half = if t < 0.45 { 43.0 } else { mix(43.0, 27.0, smooth((t - 0.45) / 0.55)) };
                (0..=14).map(|i| [mix(-half, half, f64::from(i) / 14.0).to_radians(), mix(0.666, 0.752, t)]).collect()
            })
            .collect();
        let pocket = self.drape(form, &rows, |i, j| 0.0022 + 0.0018 * (PI * i).sin() * (0.4 + 0.6 * (PI * j * 0.9).sin()));
        out.push(Piece {
            name: "pocket",
            mesh: pocket,
            image: Image::paint(512, 256, |u, w| {
                let side = (u - 0.5).abs();
                // Sewn on above and below, open at the slanted sides.
                let p = cloth.on(base);
                let p = seam(p, (w - 0.95) * 0.086, u * 0.15, true);
                let p = seam(p, (0.475 - side) * 0.15, w * 0.086, true);
                mix3(p, times(dark, 0.72), edge(0.490 - side, 0.008))
            }),
            double_sided: true,
        });
        // The hood lying on the back: a soft roll, thin at the throat, full and hanging behind.
        let f = self.fig;
        let n = 60;
        let rings: Vec<Vec<Vec3>> = (0..=n)
            .map(|i| {
                let t = i as f64 / n as f64;
                let a = mix(-172.0, 172.0, t).to_radians();
                // `a` runs round the back: 0 is the nape.
                let around = PI + a;
                let back = 0.5 + 0.5 * a.cos();
                let (sn, cs) = around.sin_cos();
                let grow = mix(1.0, 1.16, f.male);
                let c0 = v(f.g(0.047 * grow) * sn, f.y(mix(0.946, 0.965, ramp(0.0, 0.5, back))), f.g(-0.031) + f.g(if cs > 0.0 { 0.041 } else { 0.042 }) * cs);
                let out_dir = v(sn, 0.0, cs);
                let (wide, tall) = (f.g(mix(0.011, 0.032, back.raised(1.3))), f.g(mix(0.013, 0.032, back)));
                let mid = c0 + out_dir * (wide * mix(0.30, 0.80, back));
                (0..20)
                    .map(|k| {
                        let (s, q) = (f64::from(k) / 20.0 * 2.0 * PI).sin_cos();
                        // The bottom of the hood sags into a soft point behind.
                        let sag = f.g(0.045) * back.powi(5) * (-s).max(0.0);
                        mid + out_dir * (q * wide) + Vec3::Y * (s * tall - sag)
                    })
                    .collect()
            })
            .collect();
        let mut hood = crate::mesh::tube(&rings, |u, j| [u as f32, j as f32 / n as f32], true, true);
        hood.quads.iter_mut().for_each(|q| if q[2] == q[3] { q.swap(0, 1) } else { q.reverse() });
        self.weigh(&mut hood);
        out.push(Piece {
            name: "hood",
            mesh: hood,
            image: Image::paint(512, 1024, |u, w| {
                let inside = edge((u - 0.425).abs() - 0.145, 0.012);
                // A hem along the opening.
                let out = seam(cloth.on(base), (u - 0.255) * 0.12, w * 0.5, true);
                mix3(out, o.trim, inside)
            }),
            double_sided: true,
        });
        // Drawstrings, unless a scarf hangs over them.
        if o.neck == Neck::Scarf {
            return;
        }
        let mut cords = Mesh::default();
        for (s, end) in [(1.0, 0.842), (-1.0, 0.856)] {
            let path: Vec<Vec3> = (0..=10)
                .map(|i| {
                    let t = f64::from(i) / 10.0;
                    let y = mix(0.945, end, t);
                    let x = f.g(mix(0.015, 0.021, t)) * s;
                    form.off(form.angle(x, f.y(y)), f.y(y), 0.0055 + 0.004 * (1.0 - t))
                })
                .collect();
            cords.append(&cord(&path, |t| if t > 0.90 { 0.0044 } else { 0.0028 }));
        }
        self.weigh(&mut cords);
        out.push(Piece { name: "cords", mesh: cords, image: Image::flat(mix3([1.0; 3], o.trim, 0.12)), double_sided: false });
    }

    fn neckwear(&self, out: &mut Vec<Piece>, form: &Form, y: f64, drop: f64) {
        let o = self.outfit;
        let c = o.neck_color;
        let tone = relief::Shades::of(c);
        let f = self.fig;
        match o.neck {
            Neck::None => {}
            Neck::Tie => {
                // Knot, then a blade that widens and ends in a point.
                const BLADE: [[f64; 2]; 8] = [[0.0, 0.0085], [0.05, 0.0098], [0.10, 0.0072], [0.14, 0.0068], [0.50, 0.0125], [0.86, 0.0160], [0.93, 0.0120], [1.0, 0.0004]];
                let low = y - drop;
                let rows: Vec<Vec<[f64; 2]>> = (0..=22)
                    .map(|j| {
                        let t = 1.0 - f64::from(j) / 22.0;
                        let share = mix(y + 0.004, low, t);
                        let half = f.g(lookup(&BLADE, t)[1]);
                        (0..=6).map(|i| [form.angle(mix(-half, half, f64::from(i) / 6.0), f.y(share)), share]).collect()
                    })
                    .collect();
                let m = self.drape(form, &rows, |i, j| 0.0055 + 0.0045 * (PI * i).sin() + 0.004 * ramp(0.86, 0.95, j));
                out.push(Piece {
                    name: "tie",
                    mesh: m,
                    image: Image::paint(128, 512, |u, w| {
                        let stripe = ((u * 0.16 + w) * 11.0).fract();
                        let p = mix3(c, mix3(c, [1.0; 3], 0.60), edge((stripe - 0.5).abs() - 0.09, 0.03));
                        // It is drawn in below the knot.
                        let pull = edge((u - 0.5 - 0.10 * (0.87 - w) * 8.0).abs() - 0.03, 0.10) * ramp(0.74, 0.86, w) * f64::from(u8::from(w < 0.885));
                        let p = tone.on(p, [0.8 * pull, 0.0]);
                        mix3(p, times(c, 0.45), edge((w - 0.885).abs() - 0.004, 0.004))
                    }),
                    double_sided: true,
                });
            }
            Neck::Bow => {
                let y = y - 0.012;
                let at = form.off(0.0, f.y(y), 0.013);
                let mut m = bow(at, f.g(0.042) * o.neck_size);
                // Two ribbon ends hang from the knot.
                for s in [1.0, -1.0] {
                    let rows: Vec<Vec<[f64; 2]>> = (0..=8)
                        .map(|j| {
                            let t = 1.0 - f64::from(j) / 8.0;
                            let (mid, half) = (f.g(mix(0.004, 0.020, t)), f.g(mix(0.004, 0.0115, t)));
                            (0..=4)
                                .map(|i| {
                                    let k = mix(-1.0, 1.0, f64::from(i) / 4.0);
                                    let share = y - 0.074 * t - 0.007 * t.powi(6) * (k.abs() - 0.5) * 2.0;
                                    [form.angle(s * mid + k * half, f.y(share)), share]
                                })
                                .collect()
                        })
                        .collect();
                    let mut end = self.drape(form, &rows, |i, _| 0.0055 + 0.003 * (PI * i).sin());
                    end.uv.iter_mut().for_each(|u| *u = [0.02 + 0.10 * u[0], u[1]]);
                    m.append(&end);
                }
                self.weigh(&mut m);
                out.push(Piece {
                    name: "bow",
                    mesh: m,
                    image: Image::paint(512, 256, |u, w| {
                        // Creases fan out from the knot.
                        let x = (u - 0.5).abs() * 2.0;
                        if u <= 0.13 {
                            // The ribbon ends: a fold down the middle.
                            return tone.on(c, [0.5 * edge((u / 0.13 - 0.52).abs() - 0.03, 0.22) * ramp(0.1, 0.5, w), 0.0]);
                        }
                        let crease = |k: f64, long: f64| edge(((w - 0.5) - k * (x + 0.22)).abs() - 0.030 * (1.0 - x / long).max(0.0), 0.034) * (1.0 - ramp(0.6 * long, long, x));
                        let folds = crease(0.17, 0.80).max(crease(-0.14, 0.72)).max(crease(0.40, 0.62)).max(crease(-0.40, 0.66));
                        tone.on(c, [folds, 0.75 * crease(0.02, 0.9) * (1.0 - folds)])
                    }),
                    double_sided: true,
                });
            }
            Neck::Scarf => {
                let n = 40;
                let rings: Vec<Vec<Vec3>> = (0..=n)
                    .map(|i| {
                        let a = i as f64 / n as f64 * 2.0 * PI;
                        let (s, k) = a.sin_cos();
                        let mid = v(f.g(0.050) * s, f.y(0.972) + f.g(0.008) * (-k), f.g(-0.030) + f.g(0.052) * k);
                        let out_dir = v(s, 0.0, k);
                        (0..10)
                            .map(|q| {
                                let (t, r) = (f64::from(q) / 10.0 * 2.0 * PI).sin_cos();
                                let lump = 1.0 + 0.07 * (a * 5.0 + r * 2.0).sin();
                                mid + out_dir * (r * f.g(0.019) * lump) + Vec3::Y * (t * f.g(0.025) * lump)
                            })
                            .collect()
                    })
                    .collect();
                let mut m = crate::mesh::tube(&rings, |u, j| [u as f32, j as f32 / n as f32], false, false);
                m.quads.iter_mut().for_each(|q| q.reverse());
                let rows: Vec<Vec<[f64; 2]>> = (0..=12)
                    .map(|j| {
                        let t = 1.0 - f64::from(j) / 12.0;
                        let share = mix(0.955, 0.745, t);
                        let (mid, half) = (f.g(mix(0.026, 0.040, t)), f.g(mix(0.017, 0.022, t)));
                        (0..=5).map(|i| [form.angle(mid + mix(-half, half, f64::from(i) / 5.0), f.y(share)), share]).collect()
                    })
                    .collect();
                let mut end = self.drape(form, &rows, |i, j| 0.006 + 0.006 * (PI * i).sin() + 0.012 * ramp(0.75, 1.0, j) + 0.018 * ramp(0.95, 0.1, j));
                // The end has a place of its own in the picture.
                m.uv.iter_mut().for_each(|u| u[0] *= 0.70);
                end.uv.iter_mut().for_each(|u| *u = [0.74 + 0.26 * u[1], u[0]]);
                m.append(&end);
                self.weigh(&mut m);
                out.push(Piece {
                    name: "scarf",
                    mesh: m,
                    image: Image::paint(1024, 512, |u, w| {
                        let u = if u < 0.72 { u / 0.70 } else { (u - 0.74) / 0.26 };
                        // Knitted in ribs; where it is wound it lies in soft folds.
                        let rib = 0.30 * ramp(0.10, 0.75, (u * 34.0 * 2.0 * PI).sin());
                        let turn = (w * 2.0 * PI * 3.0 + 2.2 * (u * 2.0 * PI).sin()).cos();
                        let p = mix3(c, mix3(c, [1.0; 3], 0.75), edge((u - 0.10).abs() - 0.02, 0.003));
                        tone.on(p, [2.4 * rib + 0.5 * ramp(0.2, 0.95, turn), 0.8 * ramp(0.2, 1.0, -turn)])
                    }),
                    double_sided: true,
                });
            }
        }
    }

    fn lower(&self, out: &mut Vec<Piece>) {
        let (f, o) = (self.fig, self.outfit);
        let c = o.bottom_color;
        if o.bottom == Bottom::Skirt {
            let (mesh, image) = if o.smooth { self.plain_skirt() } else { self.skirt() };
            out.push(Piece { name: "skirt", mesh, image, double_sided: true });
            // Plain shorts under every skirt; a whole body brings its own.
            if f.whole() {
                return;
            }
            let mut m = Mesh::default();
            // Low and tight at the hips, where a raised leg would push them through the pleats.
            let form = f.torso(-0.005);
            let ys = f.torso_rows(0.575, 0.612);
            let (rows, _) = f.torso_half(&mut m, &form, &ys, |_| 0.0, |_, _| [0.5, 0.5]);
            f.legs_half(&mut m, &rows[0], &[0.542, 0.522, 0.505], |_| 0.0015, |_, _| [0.5, 0.5]);
            let mut m = m.both_sides();
            self.weigh(&mut m);
            out.push(Piece { name: "undershorts", mesh: m, image: Image::flat(times(c, 0.45)), double_sided: true });
            return;
        }
        if matches!(o.bottom, Bottom::None | Bottom::Wrap) {
            return;
        }
        if o.bottom == Bottom::Sarong {
            self.sarong(out);
            return;
        }
        if o.bottom == Bottom::Hose {
            self.hose(out);
            return;
        }
        let shorts = o.bottom == Bottom::Shorts;
        let hem = if shorts { o.hem } else { 0.048 };
        let mut m = Mesh::default();
        let mut form = f.torso(0.0062);
        // Room at the seat, none at the waist.
        form.0.iter_mut().for_each(|r| r[1] += 0.002);
        let band = self.band();
        let ys = f.torso_rows(0.575, band);
        let uv = |s: f64, k: f64| [(0.5 + 0.5 * k) as f32, (s / 0.80) as f32];
        let (rows, _) = f.torso_half(&mut m, &form, &ys, |_| 0.0, |a, y| uv(f.share(y), a / PI * 0.8));
        let mut shares: Vec<f64> = [0.542, 0.532, 0.518, 0.50, 0.482, 0.465, 0.447, 0.43, 0.414, 0.400, 0.389, 0.378, 0.367, 0.356, 0.345, 0.334, 0.322, 0.31, 0.29, 0.27, 0.25, 0.23, 0.21, 0.17, 0.13, 0.09].into_iter().filter(|s| *s > hem + 0.012).collect();
        shares.push(hem);
        // Trousers fall straight from the thigh: the calf and knee get more room.
        let grow = |s: f64| if shorts { 0.0065 + 0.014 * ((0.570 - s) / (0.570 - hem)).clamp(0.0, 1.0) } else { 0.0070 + f.g(mix(0.0, mix(0.0130, 0.0160, f.male) * o.flare, ramp(0.52, 0.18, s))) + f.g(0.0030) * ramp(0.30, 0.40, s) * (1.0 - ramp(0.40, 0.50, s)) };
        // Outside, the cloth falls from the hips to the middle of the thigh without following the
        // hollow between them.
        let hip = form.at(0.5 * PI, f.y(0.575)).x;
        let fall = |s: f64, k: f64, mut p: Vec3| {
            const LOW: f64 = 0.440;
            if s > LOW {
                let outer = |s: f64| f.leg(f.y(s), 8.0, grow(s)).x;
                // The first rings are lifted at the hips, so these begin at once.
                let line = mix(outer(LOW), hip, ((s - LOW) / (0.548 - LOW)).min(1.0).raised(0.80));
                p.x += (line - outer(s)).max(0.0) * (-54.0 + k * 360.0 / LIMB as f64).to_radians().sin().max(0.0);
            }
            p
        };
        // Shorts stand away from the thigh outside and in front, not between the legs.
        let wide = |s: f64, k: f64, less: f64| f.leg(f.y(s), k, mix(0.0040, grow(s), if shorts { ramp(-0.95, 0.0, (-54.0 + k * 360.0 / LIMB as f64).to_radians().sin()) } else { 1.0 }) - less);
        // Cloth goes straight from the thigh to the hem where the leg is thinner than that: it bridges
        // the hollows above and below the knee, and only the calf still shows a little.
        let straight = |s: f64, k: f64| {
            if shorts {
                return fall(s, k, wide(s, k, 0.0));
            }
            let p = fall(s, k, f.leg(f.y(s), k, grow(s)));
            if s > 0.505 {
                return p;
            }
            let (a, b) = (fall(0.505, k, f.leg(f.y(0.505), k, grow(0.505))), f.leg(f.y(hem), k, grow(hem)));
            let mut q = a.lerp(b, (a.y - p.y) / (a.y - b.y));
            q.y = p.y;
            let mid = |s: f64| (f.leg(f.y(s), 3.0, 0.0) + f.leg(f.y(s), 13.0, 0.0)) * 0.5;
            let c = mid(s);
            // The further of the two, eased.
            let (dp, dq) = ((p - c).len(), (q - c).len());
            if dp > dq {
                // Of what stands out beyond that line, the calf, the cloth shows half.
                return p.lerp(q, 0.5 * ramp(0.0, 0.004, dp - dq));
            }
            p.lerp(q, mix(0.8, 1.0, ramp(-0.2, 0.4, (p - c).z / dp)) * ramp(0.0, 0.004, dq - dp))
        };
        let end = f.legs_as(&mut m, &rows[0], &shares, straight, uv);
        let mut high = end;
        for (dy, less) in [(0.003, 0.004), (0.05, 0.006)] {
            let low: Vec<u32> = (0..LIMB).map(|k| { let mut p = wide(hem, k as f64, if shorts { 0.003_f64.min(less) } else { less }); p.y += dy; m.vert(p, uv(hem, k as f64 / LIMB as f64)) }).collect();
            m.stitch(&low, &high, true);
            high = low;
        }
        // Wide legs end side by side, not one in the other.
        let crotch = f.y(0.50);
        m.pos.iter_mut().filter(|p| p.y < crotch).for_each(|p| p.x = p.x.max(0.0015));
        m.close_rings(0.5);
        let mut m = m.both_sides();
        self.weigh(&mut m);
        self.leg_by_leg(&mut m, crotch);
        f.round_seat(&mut m);
        let ink = times(c, 0.5);
        let (weave, print) = (o.pattern.weave(), o.ink[1].unwrap_or(weave::ink_for(o.pattern.weave(), c)));
        let cloth = self.flat_of(self.fabric(1), [0.30, 0.80]).laid(Lay::Mirrored);
        let image = Image::paint(FINE, FINE, |u, w| {
            let (k, s) = ((u - 0.5).abs() * 2.0, w * 0.80);
            let mut p = if weave == Weave::Plain { c } else { weave::woven(weave, [k * 0.30, f.y(s)], c, print) };
            // Side seam, hem, waistband.
            let q = [k * 0.30, s];
            let side = (k - 0.40) * 0.3;
            match o.finish {
                Finish::Board => {
                    // Two stripes that run down from one hip over both thighs.
                    let x = (0.5 - u).signum() * if k < 0.42 { k } else { (0.84 - k).max(0.0) };
                    let line = band - 0.056 + 0.017 * x.clamp(-0.45, 0.45) * 2.0;
                    p = mix3(p, hex(0xffca52), edge((s - line).abs() - 0.0085, 0.0008));
                    p = mix3(p, o.bottom_trim, edge((s - line + 0.0215).abs() - 0.0055, 0.0008));
                }
                Finish::Retro => {
                    let bound = (s - hem).min(if s < hem + 0.075 { side.abs() + 0.0 } else { 1.0 });
                    p = mix3(p, o.bottom_trim, edge(bound - 0.0062, 0.0008).max(edge(side.abs() - 0.0036, 0.0008)));
                }
                _ => {}
            }
            p = seam(p, side, s, false);
            if o.finish != Finish::Frayed { p = seam(p, s - hem - if o.finish == Finish::Retro { 0.0070 } else { 0.016 }, k * 0.30, true) }
            if shorts && o.pattern == Pattern::Hem {
                p = mix3(p, hex(0x2b2927), edge(s - hem - 0.040, 0.0015));
            }
            if matches!(o.finish, Finish::Retro | Finish::Board) && s > band - 0.023 { p = o.bottom_trim }
            if matches!(o.finish, Finish::Drawn | Finish::Retro) && s > band - 0.024 && crate::paint::raised() {
                // Gathered by the band.
                p = p.map(|v| (v + 0.11 * (q[0] / 0.0058 * 2.0 * PI + 0.9 * (q[0] * 90.0).sin()).sin()).clamp(0.0, 1.0));
            }
            if o.finish == Finish::Frayed && s < hem + 0.010 { p = mix3(p, [0.93, 0.95, 0.98], 0.55 * edge(s - hem - 0.004 - 0.003 * crate::paint::noise(q[0] * 260.0, 5), 0.003)) }
            p = cloth.on(p);
            if s > band - 0.024 {
                p = mix3(p, ink, 0.6 * edge((s - band + 0.023).abs() - 0.0008, 0.0012));
            }
            if s > 0.575 && matches!(o.finish, Finish::Tailored | Finish::Frayed) {
                p = mix3(p, ink, 0.8 * edge((k * 0.3 - 0.0).abs() - 0.0006, 0.0012));
                p = mix3(p, ink, 0.7 * edge(stroke(q, &[[0.052, band - 0.027, 0.0008], [0.085, band - 0.072, 0.0008]]), 0.0012));
            }
            p
        });
        let strands = (o.finish == Finish::Frayed).then(|| {
            let mut one = Mesh::default();
            for i in 0..150 {
                let k = f64::from(i) / 150.0 * LIMB as f64;
                let h = |n: i64| crate::paint::hash(i64::from(i) * 17 + n);
                let (p, q) = (wide(hem, k, 0.0005), wide(hem, k + 0.12, 0.0005));
                let along = (q - p).normalized();
                let long = f.g(0.0060 + 0.0120 * h(1));
                let lean = along * (0.45 * (h(2) - 0.5) * long);
                let rows: Vec<Vec<Vec3>> = (0..=3).rev().map(|j| { let t = f64::from(j) / 3.0; [-1.0, 1.0].map(|s| p + Vec3::Y * (0.002 - long * t) + lean * (t * t) + along * (s * 0.0009)).to_vec() }).collect();
                one.append(&Mesh::grid(&rows, |_, _| [0.5, 0.5]));
            }
            one.pos.iter_mut().for_each(|p| p.x = p.x.max(0.0010));
            let mut m = one.both_sides();
            m.smooth_normals();
            self.weigh(&mut m);
            self.leg_by_leg(&mut m, crotch);
            Piece { name: "fringe", mesh: m, image: Image::flat(mix3(c, [0.95, 0.97, 1.0], 0.62)), double_sided: true }
        });
        out.push(Piece { name: "trousers", mesh: m, image, double_sided: true });
        out.extend(strands);
        if matches!(o.finish, Finish::Drawn | Finish::Retro | Finish::Board) && (o.top == Top::None || self.tucked()) && o.coat.is_none() { self.laced(out, band) }
    }

    /// Knife pleats: flat faces with a sharp step between them.
    fn skirt(&self) -> (Mesh, Image) {
        let (f, o) = (self.fig, self.outfit);
        let pleats = 24;
        let wide = if matches!(o.pattern, Pattern::Woven(_)) { 12 } else { 6 };
        let rows = 9;
        let band = self.band();
        let cover = self.pleated();
        let point = |a: f64, s: f64, step: f64| {
            let open = ramp(band - 0.018, o.hem, s);
            // The inner edge of a pleat lies under the next one.
            let y = f.y(s) + f.g(PLEAT) * (1.0 - step) * open;
            let mut p = cover.at(a, f.y(s));
            let q = v(a.sin(), 0.0, a.cos()) * (cover.far(a, f.y(s)) * (1.0 - step) * 0.110 * open);
            p = p - q;
            v(p.x, y, p.z)
        };
        let share = |j: usize| mix(o.hem, band, j as f64 / rows as f64);
        let mut m = Mesh::default();
        let strip = |m: &mut Mesh, a: [f64; 2], step: [f64; 2], n: usize, us: [f64; 2]| {
            let mut last: Option<Vec<u32>> = None;
            for j in 0..=rows {
                let s = share(j);
                let row = m.row((0..=n).map(|i| {
                    let t = i as f64 / n as f64;
                    {
                        let p = point(mix(a[0], a[1], t), s, mix(step[0], step[1], t));
                        // The pattern stays level where a pleat hangs higher.
                        let rise = (f.share(p.y) - s) / (band - o.hem);
                        (p, [mix(us[0], us[1], t) as f32, (j as f64 / rows as f64 + rise) as f32])
                    }
                }).collect::<Vec<_>>());
                if let Some(l) = last {
                    m.stitch(&l, &row, false);
                }
                last = Some(row);
            }
        };
        for p in 0..pleats {
            let one = 2.0 * PI / f64::from(pleats);
            let a = f64::from(p) * one;
            // What is strewn over the cloth is drawn over all of it, the rest once for every pleat.
            let of = |u: f64| (f64::from(p % wide) + u) / f64::from(wide);
            strip(&mut m, [a, a + one], [1.0, 0.0], 3, [of(0.0), of(0.94)]);
            strip(&mut m, [a + one, a + one], [0.0, 1.0], 1, [of(0.94), of(1.0)]);
        }
        // Each strip keeps its own normals, so the steps stay crisp.
        m.nrm = {
            let mut n = vec![Vec3::ZERO; m.pos.len()];
            for q in &m.quads {
                let p = q.map(|i| m.pos[i as usize]);
                let d = (p[2] - p[0]).cross(p[3] - p[1]);
                q.iter().for_each(|i| n[*i as usize] += d);
            }
            n.iter().map(|d| d.normalized()).collect()
        };
        self.bind_skirt(&mut m, band);
        let c = o.bottom_color;
        let light = mix3(c, [1.0; 3], 0.75);
        let tall = band - o.hem;
        let light = o.ink[1].unwrap_or(light);
        let print = o.ink[1].unwrap_or(weave::ink_for(o.pattern.weave(), c));
        // As wide as it lies half way down.
        let round = 2.0 * PI * cover.far(0.5 * PI, f.y(mix(o.hem, band, 0.4))) / f64::from(pleats);
        let fabric = Flat { fabric: self.fabric(1), size: [f64::from(wide) * round, tall * f.y(1.0)], lay: Lay::Whole };
        let image = Image::paint(192 * wide as usize, 1024, |u, w| {
            let y = w * tall;
            let (all, u) = (u * f64::from(wide), (u * f64::from(wide)).fract());
            let mut p = c;
            match o.pattern {
                Pattern::Plain => {}
                Pattern::Woven(k) => p = weave::woven(k, [all * round, y * f.y(1.0)], c, print),
                Pattern::Hem => {
                    p = mix3(p, light, edge((y - 0.026).abs() - 0.0035, 0.0010));
                    p = mix3(p, light, edge((y - 0.038).abs() - 0.0012, 0.0010));
                }
                Pattern::Stripes => p = mix3(p, light, edge(((y / 0.036).fract() - 0.5).abs() - 0.14, 0.03)),
                Pattern::Plaid => {
                    let (a, b) = ((u * 1.0).fract(), (y / 0.052).fract());
                    let band = |t: f64| edge((t - 0.5).abs() - 0.20, 0.02);
                    p = mix3(p, times(c, 0.62), 0.55 * band(a));
                    p = mix3(p, times(c, 0.62), 0.55 * band(b));
                    p = mix3(p, light, 0.85 * edge((a - 0.5).abs() - 0.018, 0.012));
                    p = mix3(p, light, 0.85 * edge((b - 0.5).abs() - 0.022, 0.016));
                }
            }
            p = fabric.on(p);
            p = seam(p, y - 0.0085, all * round / f.shape.height, true);
            if w > 0.93 { mix3(p, times(c, 0.45), 0.6 * edge((w - 0.932).abs() - 0.0015, 0.002)) } else { p }
        });
        (m, image)
    }

    fn legs(&self, out: &mut Vec<Piece>) {
        let (f, o) = (self.fig, self.outfit);
        if o.socks <= 0.02 {
            return;
        }
        // Long trousers hide the rest, and a full calf would push it through them.
        let top = o.socks.min(if o.bottom == Bottom::Pants { 0.12 } else { 0.56 });
        let mut m = Mesh::default();
        let mut shares: Vec<f64> = [0.03, 0.055, 0.09, 0.13, 0.17, 0.21, 0.25, 0.29, 0.325, 0.348, 0.365, 0.382, 0.40, 0.43, 0.465, 0.50, 0.53].into_iter().filter(|s| *s < top - 0.026).collect();
        let band = top < 0.55;
        shares.extend(if band { vec![top - 0.024, top - 0.022, top] } else { vec![top] });
        let mut low: Option<Vec<u32>> = None;
        let count = shares.len();
        for (i, s) in shares.into_iter().chain([top - 0.002]).enumerate() {
            let grow = if i == count { -0.001 } else if band && s > top - 0.023 { 0.0042 } else { 0.0022 };
            let row: Vec<u32> = (0..LIMB)
                .map(|k| {
                    let mut p = f.stocking(f.y(s), k as f64, grow);
                    p.x = p.x.max(f.g(0.001));
                    m.vert(p, [(k as f64 / LIMB as f64) as f32, (s / 0.6) as f32])
                })
                .collect();
            if let Some(l) = low {
                m.stitch(&l, &row, true);
            }
            low = Some(row);
        }
        m.close_rings(1.0);
        let mut m = m.both_sides();
        self.weigh(&mut m);
        let c = o.sock_color;
        let (dark, tone) = (shade_of(c), relief::Shades::of(c));
        out.push(Piece {
            name: "socks",
            mesh: m,
            image: Image::paint(512, 1024, |u, w| {
                let s = w * 0.6;
                // Ribs at the band.
                let ribs = if band && s > top - 0.0225 { 0.45 * ramp(0.35, 0.85, (u * 46.0 * 2.0 * PI).sin()) } else { 0.0 };
                let p = tone.on(c, [ribs, 0.0]);
                if band { mix3(p, dark, 0.9 * edge((s - top + 0.0225).abs() - 0.0009, 0.0010)) } else { p }
            }),
            double_sided: true,
        });
    }

    fn feet(&self, out: &mut Vec<Piece>) {
        let (f, o) = (self.fig, self.outfit);
        if self.barefoot() {
            return;
        }
        let c = o.shoe_color;
        let (riding, pointed) = (o.shoes == Shoes::Riding, matches!(o.shoes, Shoes::Turnshoes | Shoes::Riding));
        let rubber = o.shoes == Shoes::Rubber;
        let boots = o.shoes == Shoes::Boots || riding || rubber;
        let sneakers = o.shoes == Shoes::Sneakers;
        let fat = f.g(if rubber { 0.0040 } else if sneakers { 0.0025 } else { 0.0 });
        let cx = self.foot_x();
        let k = f.shape.feet;
        let sole = self.sole();
        // Where a low shoe ends: the instep and the ankle stay free.
        const LOW: [[f64; 2]; 6] = [[0.0, 0.030], [0.12, 0.034], [0.30, 0.029], [0.44, 0.027], [0.56, 0.036], [0.62, 0.060]];
        let section = |t: f64, grow: f64, flat: Option<[f64; 2]>, low_cut: bool| -> Vec<Vec3> {
            let [_, z, w, h, dx] = lookup(&UPPER, t);
            // The foot is flatter than the shoe over the toes.
            let h = if grow < 0.0 { h * (1.0 - 0.30 * ramp(0.46, 0.62, t)) } else { h };
            // Medieval ones end in a point.
            let tip = if pointed && grow >= 0.0 { ramp(0.66, 1.0, t) } else { 0.0 };
            let (z, w, h) = (z + 0.0190 * tip * tip, w * (1.0 - 0.34 * tip) + 0.0012 * tip, h * (1.0 - 0.16 * tip));
            let (z, w, dx) = (-0.022 + (z + 0.022) * k, w * k * mix(1.0, 1.12, f.male), dx * k);
            (0..18)
                .map(|k| {
                    let (s, q) = (f64::from(k) / 18.0 * 2.0 * PI).sin_cos();
                    let round = |x: f64, p: f64| x.signum() * x.abs().raised(p);
                    let x = cx + f.g(dx) + round(q, 0.80) * (f.g(w) + fat + grow);
                    let y = match flat {
                        // A slab for the sole.
                        Some([lo, hi]) => if s > 0.0 { hi } else { lo },
                        None => {
                            let (lo, hi) = (sole * 0.7, f.g(if low_cut { h.min(lookup(&LOW, t)[1]) } else { h }) + sole * 0.5);
                            let m = lo + (hi - lo) * 0.34;
                            m + if s > 0.0 { round(s, 0.86) * (hi - m) } else { round(s, 0.6) * (m - lo) }
                        }
                    };
                    v(x, y, f.g(z) + f.heel() + grow * if t > 0.95 { 1.0 } else if t < 0.05 { -1.0 } else { 0.0 })
                })
                .collect()
        };
        let ts: Vec<f64> = (0..=20).map(|i| f64::from(i) / 20.0).collect();
        let build = |grow: f64, flat: Option<[f64; 2]>, low_cut: bool| {
            let rings: Vec<Vec<Vec3>> = ts.iter().map(|t| section(*t, grow, flat, low_cut)).collect();
            let half = crate::mesh::tube(&rings, |u, j| [ts[j] as f32, u as f32], true, true);
            let mut m = half.clone();
            m.append(&half.mirrored());
            self.weigh_foot(&mut m);
            m
        };
        let loafers = matches!(o.shoes, Shoes::Loafers | Shoes::Espadrilles | Shoes::Water);
        // The foot itself, in sock or skin, fills the opening.
        let foot = if o.socks > 0.02 { o.sock_color } else { self.skin };
        let strapped = self.strapped();
        let foot = if strapped { c } else { foot };
        let foot = if o.bottom == Bottom::Hose && o.socks <= 0.02 { o.bottom_color } else { foot };
        if o.socks > 0.02 || (!f.whole() && !self.own_feet()) || o.bottom == Bottom::Hose {
            out.push(Piece { name: "feet", mesh: build(-f.g(0.0012), None, false), image: Image::flat(foot), double_sided: false });
        }
        if o.shoes == Shoes::None {
            return;
        }
        if matches!(o.shoes, Shoes::Slides | Shoes::Strapped | Shoes::Huaraches) {
            self.open_shoes(out, &section, self.slab(&section, f.g(0.0036), sole));
            return;
        }
        if matches!(o.shoes, Shoes::Sandals | Shoes::Flops) {
            // The straps part between the toes and run over the foot to both sides.
            let on = |t: f64, k: f64| {
                let ring = section(t, f.g(0.0026), None, false);
                let (i, k) = (k.floor().rem_euclid(18.0) as usize, k - k.floor());
                ring[i].lerp(ring[(i + 1) % 18], k)
            };
            let from = on(0.845, 5.3);
            let mut m = cord(&[from, v(from.x, sole, from.z)], |_| f.g(0.0030));
            let flops = o.shoes == Shoes::Flops;
            for to in [-0.9, 9.9] {
                let path: Vec<Vec3> = (0..=14).map(|i| { let q = f64::from(i) / 14.0; on(mix(0.845, 0.46, q), mix(5.3, to, q.raised(1.25))) }).collect();
                m.append(&cord(&path, |q| f.g(mix(0.0034, 0.0046, q))));
            }
            let mut m = m.both_sides();
            self.weigh_foot(&mut m);
            out.push(Piece { name: "straps", mesh: m, image: Image::flat(o.boot_straps.unwrap_or(beside(c))), double_sided: false });
            out.push(Piece { name: "soles", mesh: if flops { self.slab(&section, f.g(0.0036), sole) } else { build(f.g(0.0040), Some([0.0, sole]), false) }, image: if flops {
                // A lighter line all round the upper side, and rows of small dents.
                let light = mix3(c, [1.0; 3], 0.45);
                Image::paint(512, 256, |u, w| { let over = w < 0.5; let p = if over { mix3(c, times(c, 0.90), 0.8 * edge((((u * 34.0).rem_euclid(1.0) - 0.5).abs().max((((w * 28.0).rem_euclid(1.0)) - 0.5).abs())) - 0.24, 0.10)) } else { mix3(times(c, 0.88), light, edge((w - 0.78).abs() - 0.07, 0.03)) }; p })
            } else { Image::flat(c) }, double_sided: false });
            return;
        }
        let upper = build(0.0, None, loafers);
        let (dark, ink, white) = (shade_of(c), times(c, 0.45), [0.97; 3]);
        // `u` runs heel to toe, `w` round the section from the outer side over the top.
        let image = Image::paint(512, 256, |u, w| {
            let top = 1.0 - (w - 0.25).abs() * 4.0;
            let mut p = c;
            match o.shoes {
                Shoes::Loafers => {
                    // Apron seam and strap.
                    let apron = (u - 0.56).max(0.0) / 0.40;
                    let seam = top - mix(0.42, 0.62, apron);
                    if u > 0.52 && u < 0.965 {
                        p = mix3(p, ink, 0.9 * edge(seam.abs() - 0.02, 0.03));
                    }
                    if (0.545..0.625).contains(&u) && top > -0.05 {
                        p = mix3(times(c, 0.86), ink, edge(((u - 0.585).abs() - 0.034).abs() - 0.003, 0.005));
                        p = mix3(p, times(c, 0.3), edge(oval([u, top], [0.585, 1.0], [0.016, 0.32], 0.0), 0.02));
                    }
                }
                Shoes::Sneakers => {
                    if u > 0.80 { p = mix3(white, dark, 0.8 * edge((u - 0.805).abs() - 0.004, 0.004)); }
                    if u < 0.13 { p = mix3(white, dark, 0.5); }
                    // Tongue and laces.
                    if (0.42..0.78).contains(&u) && top > 0.62 {
                        p = mix3(times(c, 0.80), white, edge((((u - 0.42) * 14.0).fract() - 0.5).abs() - 0.22, 0.08));
                    }
                    // Two stripes on each side.
                    for k in [0.40, 0.48] {
                        let d = (u - k + 0.10 * (top - 0.2)).abs() - 0.014;
                        if top < 0.50 { p = mix3(p, white, edge(d, 0.008)); }
                    }
                }
                Shoes::Espadrilles => {
                    // Striped canvas, bound at the edge, with a seam over the toes.
                    p = mix3(p, o.boot_straps.unwrap_or(ink), edge(((u * 17.0).rem_euclid(1.0) - 0.5).abs() - 0.24, 0.05));
                    p = mix3(p, times(c, 0.80), 0.8 * edge((u - 0.60 - 0.03 * (1.0 - top)).abs() - 0.004, 0.005));
                }
                Shoes::Water => {
                    // Bands that hold it, a rubber cap over the toes and round the heel.
                    let t = o.boot_straps.unwrap_or(ink);
                    for k in [0.60, 0.72] { p = mix3(p, t, edge((u - k - 0.05 * (1.0 - top)).abs() - 0.016, 0.006)) }
                    if top < -0.35 + 0.55 * ramp(0.80, 0.97, u) + 0.45 * ramp(0.16, 0.03, u) { p = times(t, 0.80) }
                }
                Shoes::None | Shoes::Sandals | Shoes::Flops | Shoes::Slides | Shoes::Strapped | Shoes::Huaraches => {}
                Shoes::Rubber => {
                    // The rim above the sole and the cap over the heel.
                    p = mix3(p, ink, 0.85 * edge((top + 0.50).abs() - 0.012, 0.022));
                    p = mix3(p, ink, 0.7 * edge((u - 0.17 - 0.03 * top).abs() - 0.003, 0.005) * ramp(-0.52, -0.48, top));
                }
                Shoes::Turnshoes => {
                    // Seams of the leather, a strap over the instep with a button.
                    p = mix3(p, ink, 0.7 * edge((u - 0.30 - 0.05 * top).abs() - 0.003, 0.005));
                    p = mix3(p, ink, 0.7 * edge((top - 0.98).abs() - 0.010, 0.02) * ramp(0.62, 0.66, u));
                    if (0.46..0.545).contains(&u) && top > -0.35 {
                        p = mix3(times(c, 0.84), ink, edge(((u - 0.5025).abs() - 0.036).abs() - 0.003, 0.004));
                        p = mix3(p, hex(0xd9b45b), edge(oval([u, w], [0.5025, 0.085], [0.013, 0.026], 0.0), 0.006));
                    }
                }
                Shoes::Riding => {
                    p = mix3(p, ink, 0.7 * edge((u - 0.30 - 0.05 * top).abs() - 0.003, 0.005));
                    p = mix3(p, ink, 0.6 * edge((top - 0.98).abs() - 0.010, 0.02) * ramp(0.60, 0.64, u));
                    // Creases where the foot bends.
                    for k in [0.40, 0.47, 0.54] {
                        p = mix3(p, ink, 0.45 * edge((u - k - 0.03 * (1.0 - top)).abs() - 0.003, 0.006) * ramp(0.15, 0.6, top));
                    }
                }
                Shoes::Boots if strapped => {}
                Shoes::Boots => {
                    p = mix3(p, ink, 0.8 * edge((u - 0.74 - 0.05 * top).abs() - 0.004, 0.006));
                    if (0.42..0.72).contains(&u) && top > 0.60 {
                        p = mix3(times(c, 0.75), mix3(c, white, 0.35), edge((((u - 0.42) * 15.0).fract() - 0.5).abs() - 0.16, 0.08));
                    }
                }
            }
            p
        });
        out.push(Piece { name: "shoes", mesh: upper, image, double_sided: false });
        let slab = if matches!(o.shoes, Shoes::Espadrilles | Shoes::Water) { self.slab(&section, f.g(0.0026), sole) } else { build(f.g(0.0022), Some([0.0, sole]), false) };
        let sole_color = if rubber { o.sole_color } else if strapped { hex(0x7d5538) } else if sneakers { white } else { times(c, 0.42) };
        let image = match o.shoes {
            // Twisted straw, wound round.
            Shoes::Espadrilles => { let j = hex(0xd9bd8a); Image::paint(1024, 128, |u, w| mix3(j, times(j, 0.70), 0.85 * edge(0.30 - (((u * 62.0 + (w * 14.0).fract() * 1.0).rem_euclid(1.0)) - 0.5).abs(), 0.12).max(edge(0.44 - (((w * 14.0).rem_euclid(1.0)) - 0.5).abs(), 0.06)))) }
            Shoes::Water => Image::flat(times(o.boot_straps.unwrap_or(c), 0.70)),
            _ => Image::flat(sole_color),
        };
        out.push(Piece { name: "soles", mesh: slab, image, double_sided: false });
        if o.shoes == Shoes::Water {
            // A tab at the heel to pull it on.
            let at = section(0.0, 0.0010, None, true)[4];
            let p: Vec<Vec3> = (0..=6).map(|i| { let a = PI * f64::from(i) / 6.0; at + v(0.0, f.g(0.0090) * a.sin(), -f.g(0.0055) * (1.0 - a.cos()) * 0.5) }).collect();
            let mut m = cord(&p, |_| f.g(0.0016)).both_sides();
            self.weigh_foot(&mut m);
            out.push(Piece { name: "straps", mesh: m, image: Image::flat(hex(0xffca52)), double_sided: false });
        }
        if loafers {
            return;
        }
        // The opening: a collar round the ankle, or the shaft of a boot.
        // Boots with straps rise to a point in front.
        let peak = |k: f64| if strapped { 0.030 * (1.0 - ((k * 360.0 / LIMB as f64 - 54.0 + 180.0).rem_euclid(360.0) - 180.0).abs() / 62.0).max(0.0) } else { 0.0 };
        let high = if riding { 0.318 } else if strapped { 0.280 } else if rubber { 0.138 } else if boots { 0.255 } else { 0.0 };
        let mut m = Mesh::default();
        let shares: Vec<(f64, f64)> = if riding {
            // Soft leather that gathers a little at the ankle, with its top turned down.
            vec![(0.030, 0.006), (0.055, 0.0060), (0.070, 0.0078), (0.084, 0.0056), (0.098, 0.0074), (0.114, 0.0056), (0.150, 0.0062), (0.195, 0.0066), (0.235, 0.0070), (high - 0.056, 0.0076), (high - 0.055, 0.0124), (high - 0.030, 0.0136), (high, 0.0120), (high + 0.001, 0.0090), (high - 0.03, 0.0048)]
        } else if rubber {
            // Stiff and wide: it stands off the leg and ends in a thick rim.
            vec![(0.030, 0.0080), (0.048, 0.0105), (0.062, 0.0095), (0.095, 0.0105), (0.120, 0.0125), (high - 0.011, 0.0140), (high - 0.0095, 0.0165), (high - 0.001, 0.0165), (high, 0.0150), (high - 0.001, 0.0110), (high - 0.030, 0.0070)]
        } else if boots {
            vec![(0.030, 0.006), (0.055, 0.0050), (0.080, 0.0045), (0.120, 0.0050), (0.170, 0.0052), (0.215, 0.0056), (high - 0.018, 0.0060), (high - 0.016, 0.0090), (high, 0.0095), (high - 0.001, 0.0050), (high - 0.03, 0.0035)]
        } else {
            vec![(0.034, 0.0040), (0.046, 0.0046), (0.0485, 0.0036), (0.045, 0.0022)]
        };
        let mut low: Option<Vec<u32>> = None;
        for (s, grow) in shares.iter().filter(|s| s.0 < 0.13 || o.bottom != Bottom::Pants) {
            let row: Vec<u32> = (0..LIMB)
                .map(|k| {
                    let slack = if strapped { 0.0040 * (-((*s - 0.066) / 0.016).powi(2)).exp() } else { 0.0 };
                    let s = s + peak(k as f64) * ramp(high - 0.08, high - 0.02, *s);
                    let mut p = f.stocking(f.y(s), k as f64, *grow + fat * 0.4 + slack);
                    // On its own side, or it would hang on both legs.
                    p.x = p.x.max(f.g(0.0004));
                    // Each boot has its own half of the picture.
                    m.vert(p, [(0.5 * k as f64 / LIMB as f64) as f32, (s / 0.34) as f32])
                })
                .collect();
            if let Some(l) = low {
                m.stitch(&l, &row, true);
            }
            low = Some(row);
        }
        let mut m = m.both_sides();
        self.weigh(&mut m);
        let shaft = Image::paint(if strapped { 1024 } else if rubber { 512 } else { 128 }, if strapped || rubber { 1024 } else { 256 }, |u, w| {
            let s = w * 0.34;
            let front = (u.min(1.0 - u) * 2.0 - 0.15).abs();
            let mut p = c;
            if strapped {
                let k = u.min(1.0 - u) * 2.0 * LIMB as f64;
                return mix3(p, hex(0xeee6da), edge((s - high + 0.030 - peak(k)).abs() - 0.0022, 0.0015) * edge(0.0004 - peak(k), 0.002));
            }
            if riding {
                if s > high - 0.0555 {
                    // The turned-down top shows the lighter inside of the leather.
                    return mix3(mix3(c, [1.0, 0.93, 0.80], 0.30), ink, 0.8 * edge((s - high + 0.047).abs() - 0.0008, 0.001));
                }
                p = mix3(p, ink, 0.5 * edge((front - 0.62).abs() - 0.010, 0.02));
                for k in [0.077, 0.106] {
                    p = mix3(p, times(c, 0.72), 0.8 * edge((s - k - 0.004 * (u * 19.0).sin()).abs() - 0.0016, 0.003));
                }
            } else if rubber {
                // Stitches below the rim, and the seam of the side panel.
                p = mix3(p, ink, 0.8 * edge((s - high + 0.0165).abs() - 0.0005, 0.0009) * edge(((u * 44.0).fract() - 0.5).abs() - 0.30, 0.1));
                // on both sides, and a strip up the back between two more.
                let k = u.min(1.0 - u) * 2.0;
                for side in [0.40, 0.90] {
                    let d = (k - side + 0.5).rem_euclid(1.0) - 0.5;
                    let far = (d / 0.105).hypot((s - 0.062).max(0.0) / 0.042);
                    p = mix3(p, ink, 0.75 * edge((far - 1.0).abs() - 0.020, 0.040));
                }
                p = mix3(p, ink, 0.75 * edge(((k - 0.65).abs() - 0.035).abs() - 0.002, 0.004) * edge(s - high + 0.018, 0.001));
            } else if boots {
                if s > high - 0.017 { return times(c, 0.84); }
                if front < 0.05 {
                    p = mix3(times(c, 0.75), mix3(c, white, 0.35), edge(((s * 62.0).fract() - 0.5).abs() - 0.16, 0.08));
                }
            }
            p
        });
        out.push(Piece { name: "shoe_tops", mesh: m, image: shaft, double_sided: true });
        if let Some(c) = o.boot_straps.filter(|_| strapped) {
            self.straps(out, c);
        }
    }

    /// A sole with a round outline: its upper side in the lower half of the picture, its edge in the
    /// upper one.
    #[allow(clippy::type_complexity)]
    fn slab(&self, section: &dyn Fn(f64, f64, Option<[f64; 2]>, bool) -> Vec<Vec3>, grow: f64, tall: f64) -> Mesh {
        const N: usize = 40;
        // Closer together where it turns.
        let line = |side: usize| -> Vec<Vec3> { (0..=N).map(|i| { let t = 0.5 - 0.5 * (PI * i as f64 / N as f64).cos(); section(t, grow, Some([0.0, tall]), false)[side] }).collect() };
        let (mut a, mut b) = (line(0), line(9));
        for _ in 0..5 {
            for l in [&mut a, &mut b] {
                let old = l.clone();
                for i in 1..N { l[i] = old[i] * 0.4 + (old[i - 1] + old[i + 1]) * 0.3 }
            }
            // Both ends are round, not cut off.
            for i in [0, N] { let (m, k) = ((a[i] + b[i]) * 0.5, if i == 0 { 1 } else { N - 1 }); let half = (a[k] - b[k]) * 0.32; a[i] = v((m + half).x, a[i].y, a[i].z); b[i] = v((m - half).x, b[i].y, b[i].z); }
        }
        let mut m = Mesh::default();
        let top: Vec<Vec<Vec3>> = (0..=6).map(|j| (0..=N).map(|i| { let p = a[i].lerp(b[i], f64::from(j) / 6.0); v(p.x, tall, p.z) }).collect()).collect();
        let mut face = Mesh::grid(&top, |j, i| [i as f32 / N as f32, 0.02 + 0.45 * j as f32 / 6.0]);
        let up = |g: &Mesh| { let q = g.quads[N * 3 + N / 2].map(|i| g.pos[i as usize]); (q[1] - q[0]).cross(q[3] - q[0]).y };
        if up(&face) < 0.0 { face.quads.iter_mut().for_each(|q| q.reverse()) }
        m.append(&face);
        let mut under = face.mapped(|p| v(p.x, 0.0, p.z));
        under.quads.iter_mut().for_each(|q| q.reverse());
        under.uv.iter_mut().for_each(|u| u[1] = 0.55);
        m.append(&under);
        let round: Vec<Vec3> = a.iter().copied().chain(b.iter().rev().copied()).collect();
        let n = round.len();
        let wall: Vec<Vec<Vec3>> = [0.0, 0.12, 0.88, 1.0].iter().map(|h| (0..=n).map(|i| { let p = round[i % n]; let mid = v(0.5 * (a[N / 2].x + b[N / 2].x), 0.0, p.z.clamp(b[6].z, b[N - 6].z)); let d = (v(p.x, 0.0, p.z) - mid).normalized(); let q = p + d * if (0.05..0.95).contains(h) { 0.0008 } else { 0.0 }; v(q.x, tall * h, q.z) }).collect()).collect();
        let mut side = Mesh::grid(&wall, |j, i| [i as f32 / n as f32, 0.56 + 0.42 * j as f32 / 3.0]);
        let q = side.quads[n + N / 2].map(|i| side.pos[i as usize]);
        if (q[1] - q[0]).cross(q[3] - q[0]).dot(a[N / 2] - b[N / 2]) < 0.0 { side.quads.iter_mut().for_each(|q| q.reverse()) }
        m.append(&side);
        let half = m.clone();
        m.append(&half.mirrored());
        m.smooth_normals();
        self.weigh_foot(&mut m);
        m
    }

    /// Shoes that are a sole and what holds it: `section` is the outside of the foot from heel to toe.
    #[allow(clippy::type_complexity)]
    fn open_shoes(&self, out: &mut Vec<Piece>, section: &dyn Fn(f64, f64, Option<[f64; 2]>, bool) -> Vec<Vec3>, sole: Mesh) {
        let (f, o) = (self.fig, self.outfit);
        let c = o.shoe_color;
        let strap = o.boot_straps.unwrap_or(beside(c));
        let on = |t: f64, k: f64, grow: f64| {
            let ring = section(t, f.g(grow), None, false);
            let (i, k) = (k.floor().rem_euclid(18.0) as usize, k - k.floor());
            ring[i].lerp(ring[(i + 1) % 18], k)
        };
        let push = |out: &mut Vec<Piece>, name: &'static str, m: Mesh, image: Image| {
            let mut m = m.both_sides();
            m.smooth_normals();
            self.weigh_foot(&mut m);
            out.push(Piece { name, mesh: m, image, double_sided: true });
        };
        // A band across the foot from one edge of the sole to the other, between two places along it.
        let band = |from: [f64; 2], to: [f64; 2], grow: f64, thick: f64| {
            let rows: Vec<Vec<Vec3>> = (0..=6).map(|j| { let q = f64::from(j) / 6.0; (0..=26).map(|i| { let x = f64::from(i) / 26.0; let bow = (PI * x).sin(); on(mix(mix(from[0], from[1], bow), mix(to[0], to[1], bow), q), mix(-1.15, 10.15, x), grow + 0.0007 * (PI * q).sin()) }).collect() }).collect();
            let mut m = Mesh::grid(&rows, |j, i| [i as f32 / 26.0, j as f32 / 6.0]);
            let q = m.quads[3 * 26 + 13].map(|i| m.pos[i as usize]);
            if (q[1] - q[0]).cross(q[3] - q[0]).y < 0.0 { m.quads.iter_mut().for_each(|q| q.reverse()) }
            m.thicken(thick);
            m
        };
        let edged = |c: Rgb| Image::paint(256, 64, move |u, w| mix3(c, times(c, 0.70), 0.75 * edge(((w - 0.10).abs()).min((w - 0.90).abs()) - 0.012, 0.02) * edge((((u * 46.0).fract()) - 0.5).abs() - 0.30, 0.1)));
        let bed = match o.shoes {
            Shoes::Slides => {
                let light = [0.97; 3];
                push(out, "straps", band([0.52, 0.545], [0.79, 0.77], 0.0036, 0.0032), Image::paint(256, 128, |_, w| [0.40, 0.62].iter().fold(c, |p, k| mix3(p, strap, edge((w - k).abs() - 0.055, 0.01))).map(|v| v.min(light[0]))));
                Image::paint(256, 256, |u, w| if w < 0.5 { mix3(c, times(c, 0.80), 0.8 * edge(((u * 40.0).fract() - 0.5).abs().min(((w * 26.0).fract() - 0.5).abs()) - 0.10, 0.08)) } else { times(c, 0.85) })
            }
            Shoes::Strapped => {
                push(out, "straps", band([0.655, 0.690], [0.765, 0.800], 0.0030, 0.0024), edged(strap));
                push(out, "straps", band([0.470, 0.505], [0.580, 0.615], 0.0030, 0.0024), edged(strap));
                // Round the ankle.
                let rows: Vec<Vec<Vec3>> = [0.0430, 0.0465, 0.0500, 0.0535].iter().map(|s| (0..=LIMB).map(|k| { let mut p = f.stocking(f.y(*s), (k % LIMB) as f64, 0.0062); p.x = p.x.max(f.g(0.0006)); p }).collect()).collect();
                let mut m = Mesh::grid(&rows, |j, i| [i as f32 / LIMB as f32, j as f32 / 3.0]);
                let q = m.quads[LIMB].map(|i| m.pos[i as usize]);
                let mid = rows[0].iter().fold(Vec3::ZERO, |a, p| a + *p) / rows[0].len() as f64;
                if (q[1] - q[0]).cross(q[3] - q[0]).dot(q[0] - mid) < 0.0 { m.quads.iter_mut().for_each(|q| q.reverse()) }
                m.thicken(0.0022);
                push(out, "straps", m, edged(strap));
                // A buckle at the outer side of each band.
                let mut all = Mesh::default();
                for (t, k) in [(0.722, 1.35), (0.540, 1.55)] {
                    let (at, a, b) = (on(t, k, 0.0052), on(t, k + 0.2, 0.0052), on(t + 0.02, k, 0.0052));
                    let (x, z) = ((a - at).normalized(), (b - at).normalized());
                    let n = z.cross(x);
                    let n = if n.x < 0.0 { n * -1.0 } else { n };
                    let ring: Vec<Vec3> = (0..=16).map(|i| { let (s, c) = (f64::from(i) / 16.0 * 2.0 * PI).sin_cos(); let soft = |v: f64| v.signum() * v.abs().raised(0.45); at + n * f.g(0.0010) + x * (f.g(0.0062) * soft(c)) + z * (f.g(0.0082) * soft(s)) }).collect();
                    all.append(&cord(&ring, |_| f.g(0.0012)));
                }
                push(out, "buckle", all, Image::flat(hex(0xd9b45a)));
                // Cork at the side, and a soft bed.
                Image::paint(512, 256, |u, w| if w < 0.49 { mix3(c, times(c, 0.88), 0.7 * edge(((u * 90.0 + w * 13.0).sin() * (w * 120.0 + u * 7.0).sin()) * -0.5 + 0.2, 0.3)) } else { let k = hex(0xb98a58); let q = [(u * 170.0).floor(), (w * 70.0).floor()]; mix3(k, times(k, 0.72), 0.8 * f64::from(u8::from(crate::paint::hash((q[0] as i64) * 31 + (q[1] as i64) * 517) > 0.72))) })
            }
            _ => {
                // Strands that run across and over each other, and one behind the heel.
                let mut m = Mesh::default();
                for i in 0..6 {
                    let t = 0.815 - 0.050 * f64::from(i);
                    for (a, b, high) in [(t, t - 0.085, 0.0024), (t - 0.085, t, 0.0040)] {
                        let path: Vec<Vec3> = (0..=18).map(|j| { let x = f64::from(j) / 18.0; let over = ((x * 5.0 + f64::from(i)) * PI).sin() * 0.0009 * if high > 0.004 { 1.0 } else { -1.0 }; on(mix(a, b, x), mix(-1.1, 10.1, x), high + over) }).collect();
                        m.append(&cord(&path, |_| f.g(0.0023)));
                    }
                }
                let back: Vec<Vec3> = (0..=16).map(|i| { let x = f64::from(i) / 16.0; let t = mix(0.53, 0.05, (PI * x).sin().max(0.0).raised(0.55)).max(0.0); let p = on(t, mix(0.6, 8.4, x), 0.0020); v(p.x, p.y + f.g(0.004) * (PI * x).sin(), p.z) }).collect();
                let mut back = back;
                for _ in 0..4 { let old = back.clone(); for i in 1..back.len() - 1 { back[i] = old[i] * 0.4 + (old[i - 1] + old[i + 1]) * 0.3 } }
                m.append(&cord(&back, |_| f.g(0.0024)));
                push(out, "straps", m, Image::flat(strap));
                Image::paint(256, 128, |u, w| if w < 0.5 { mix3(c, times(c, 0.88), 0.5 * edge(0.04 - ((u - 0.5) / 0.47).hypot((w - 0.25) / 0.20).mul_add(-1.0, 1.0).abs(), 0.03)) } else { times(c, 0.55) })
            }
        };
        out.push(Piece { name: "soles", mesh: sole, image: bed, double_sided: false });
    }

    /// Middle of a shoe sideways, and the thickness of its sole.
    fn foot_x(&self) -> f64 {
        self.fig.g(FOOT_X + 0.0030) * mix(1.0, 1.06, self.fig.male) + self.fig.stance()
    }

    fn sole(&self) -> f64 {
        self.fig.g(match self.outfit.shoes { Shoes::Sneakers | Shoes::Rubber => 0.0145, Shoes::Sandals => 0.0130, Shoes::Flops => 0.0115, Shoes::Slides => 0.0140, Shoes::Strapped => 0.0150, Shoes::Espadrilles => 0.0115, _ => 0.0085 })
    }

    /// Puts the bare feet of a body into the shoes or the socks: as long, as wide and as high as
    /// there is room inside.
    pub fn into_shoes(&self, body: &mut Mesh) {
        if self.barefoot() {
            return;
        }
        let f = self.fig;
        let (low, high) = (f.y(0.052), f.y(0.090));
        let (k, sole, room) = (f.shape.feet, self.sole(), f.g(0.0012) + 0.0035);
        let deep = |t: f64| f.g(-0.022 + (lookup(&UPPER, t)[1] + 0.022) * k) + f.heel();
        let (heel, toe) = body.pos.iter().filter(|p| p.y < f.y(0.020)).fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.z), a.1.max(p.z)));
        let (from, to) = (deep(0.05).max(heel), deep(0.94).min(toe));
        let place = |p: Vec3| {
            let z = from + (p.z - heel) / (toe - heel) * (to - from);
            let (mut a, mut b) = (0.0, 1.0);
            for _ in 0..24 {
                let m = 0.5 * (a + b);
                if deep(m) < z { a = m } else { b = m }
            }
            let [_, _, w, h, dx] = lookup(&UPPER, a);
            let h = h * (1.0 - 0.30 * ramp(0.46, 0.62, a));
            let cx = self.foot_x() + f.g(dx * k);
            let wide = (f.g(w * k * mix(1.0, 1.12, f.male)) - room).max(0.002);
            let (lo, hi) = (sole * 0.7, f.g(h) + sole * 0.5);
            let mid = lo + (hi - lo) * 0.34;
            let d = [(p.x.abs() - cx) / wide, (p.y - mid) / if p.y > mid { (hi - mid - room).max(0.002) } else { (mid - lo - 0.001).max(0.002) }];
            let far = d[0].far(d[1]).max(1.0);
            v((cx + (p.x.abs() - cx) / far).copysign(p.x), mid + (p.y - mid) / far, z)
        };
        let id = |n: String| self.bones.iter().position(|b| b.name == n).expect("bone") as u8;
        for (p, w) in body.pos.iter_mut().zip(&mut body.skin).filter(|(p, _)| p.y < high) {
            let own = 1.0 - ramp(low, high, p.y);
            let side = if p.x < 0.0 { "right" } else { "left" };
            *p = p.lerp(place(*p), own);
            let toes = ramp(f.g(0.045), f.g(0.070), p.z);
            let all = w.iter().map(|e| (e.0, f64::from(e.1) * (1.0 - own))).chain([(id(format!("{side}Foot")), own * (1.0 - toes)), (id(format!("{side}Toes")), own * toes)]);
            let mut one: Vec<(u8, f64)> = Vec::new();
            for (b, s) in all {
                match one.iter_mut().find(|e| e.0 == b) {
                    Some(e) => e.1 += s,
                    None => one.push((b, s)),
                }
            }
            *w = crate::body::pack(one);
        }
        body.smooth_normals();
        if self.outfit.shoes == Shoes::Rubber {
            // Rubber is stiff: the ankle stays clear of it.
            for (p, n) in body.pos.iter_mut().zip(&body.nrm) {
                *p = *p - *n * (0.0055 * ramp(f.y(0.135), f.y(0.100), p.y));
            }
        }
    }

    /// The hem goes with the shin: a foot that turns does not wring it. And each leg of the trousers,
    /// the first half of the points and the second, goes with its own leg only, however near the other is.
    fn leg_by_leg(&self, m: &mut Mesh, crotch: f64) {
        let id = |n: &str| self.bones.iter().position(|b| b.name == n).expect("bone") as u8;
        let ids = ["left", "right"].map(|s| ["UpperLeg", "LowerLeg", "Foot", "Toes"].map(|b| id(&format!("{s}{b}"))));
        let half = m.pos.len() / 2;
        for (i, (w, p)) in m.skin.iter_mut().zip(&m.pos).enumerate() {
            let mut one: Vec<(u8, f64)> = Vec::new();
            for e in w.iter() {
                let b = ids.iter().enumerate().find_map(|(s, set)| set.iter().position(|b| *b == e.0).map(|k| (s, k)));
                let b = b.map_or(e.0, |(s, k)| ids[if p.y < crotch { usize::from(i >= half) } else { s }][k.min(1)]);
                match one.iter_mut().find(|o| o.0 == b) {
                    Some(o) => o.1 += f64::from(e.1),
                    None => one.push((b, f64::from(e.1))),
                }
            }
            *w = crate::body::pack(one);
        }
    }

    fn weigh_foot(&self, m: &mut Mesh) {
        let f = self.fig;
        let id = |n: String| self.bones.iter().position(|b| b.name == n).expect("bone") as u8;
        m.paint_skin(|p| {
            let side = if p.x < 0.0 { "right" } else { "left" };
            let toes = ramp(f.g(0.045), f.g(0.070), p.z);
            crate::body::pack(vec![(id(format!("{side}Foot")), 1.0 - toes), (id(format!("{side}Toes")), toes)])
        });
    }
}

/// A round cord along a path.
pub fn cord(path: &[Vec3], r: impl Fn(f64) -> f64) -> Mesh {
    let n = path.len();
    let rings: Vec<Vec<Vec3>> = (0..n)
        .map(|i| {
            let along = (path[(i + 1).min(n - 1)] - path[i.saturating_sub(1)]).normalized();
            let side = along.cross(if along.z.abs() > 0.8 { Vec3::Y } else { Vec3::Z }).normalized();
            let up = along.cross(side);
            let k = r(i as f64 / (n - 1) as f64);
            (0..8).map(|q| {
                let (s, c) = (f64::from(q) / 8.0 * 2.0 * PI).sin_cos();
                path[i] + side * (c * k) + up * (s * k)
            }).collect()
        })
        .collect();
    crate::mesh::tube(&rings, |_, _| [0.5, 0.5], true, true)
}

/// Two loops and a knot, facing `+Z`; `r` is the length of a loop.
pub fn bow(at: Vec3, r: f64) -> Mesh {
    // Along the loop: half height and half thickness.
    const LOOP: [[f64; 3]; 7] = [[0.0, 0.13, 0.10], [0.15, 0.20, 0.13], [0.40, 0.42, 0.20], [0.65, 0.56, 0.22], [0.85, 0.56, 0.17], [0.96, 0.48, 0.10], [1.0, 0.40, 0.04]];
    let mut half = Mesh::default();
    let ring = |t: f64, k: f64| -> Vec<Vec3> {
        let [_, h, d] = lookup(&LOOP, t);
        (0..14)
            .map(|q| {
                let (s, c) = (-f64::from(q) / 14.0 * 2.0 * PI).sin_cos();
                // Loops lift and turn back a little at the ends.
                let lift = 0.16 * t * t;
                let bulge = 0.10 * (1.0 - s * s) * ramp(0.8, 1.0, t);
                at + v(r * (t * k + bulge), r * (h * s + lift), r * (d * c - 0.22 * t * t))
            })
            .collect()
    };
    let rings: Vec<Vec<Vec3>> = (0..=12).map(|i| ring(f64::from(i) / 12.0, 1.0)).collect();
    half.append(&crate::mesh::tube(&rings, |u, j| [(0.5 + 0.5 * j as f64 / 12.0) as f32, (0.5 + 0.5 * (-u * 2.0 * PI).sin()) as f32], false, true));
    let mut m = half.clone();
    let mut other = half.mirrored();
    other.pos.iter_mut().for_each(|p| p.x += 2.0 * at.x);
    m.append(&other);
    let knot: Vec<Vec<Vec3>> = (0..=6)
        .map(|j| {
            let t = mix(-1.0, 1.0, f64::from(j) / 6.0);
            let k = (1.0 - 0.75 * t.powi(4)).max(0.05);
            (0..12)
                .map(|q| {
                    let (s, c) = (f64::from(q) / 12.0 * 2.0 * PI).sin_cos();
                    at + v(r * 0.17 * k * s, r * 0.21 * t, r * (0.05 + 0.18 * k * c))
                })
                .collect()
        })
        .collect();
    m.append(&crate::mesh::tube(&knot, |_, _| [0.05, 0.5], true, true));
    m
}
