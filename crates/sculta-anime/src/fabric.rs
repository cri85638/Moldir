//! What clothes are made of. A fabric says how its surface is raised, thread by thread, what light
//! does on it, and how it feels in the hand: the first goes into the picture of heights that every
//! garment has beside its colours, the second to the lamps, and the third to the cloth that falls.

use crate::paint::{raised, Rgb};
use crate::sim::Feel;
use crate::stuff::Stuff;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fabric {
    Cotton,
    Linen,
    Denim,
    Twill,
    Wool,
    Knit,
    Corduroy,
    Fleece,
    Silk,
    Satin,
    Velvet,
    Leather,
    Jersey,
    Sweat,
    Tweed,
    Suede,
    Lycra,
    Neoprene,
    Terry,
    Crochet,
}

pub const FABRICS: [(&str, Fabric); 20] = [
    ("cotton", Fabric::Cotton),
    ("linen", Fabric::Linen),
    ("denim", Fabric::Denim),
    ("twill", Fabric::Twill),
    ("wool", Fabric::Wool),
    ("knit", Fabric::Knit),
    ("corduroy", Fabric::Corduroy),
    ("fleece", Fabric::Fleece),
    ("silk", Fabric::Silk),
    ("satin", Fabric::Satin),
    ("velvet", Fabric::Velvet),
    ("leather", Fabric::Leather),
    ("jersey", Fabric::Jersey),
    ("sweat", Fabric::Sweat),
    ("tweed", Fabric::Tweed),
    ("suede", Fabric::Suede),
    ("lycra", Fabric::Lycra),
    ("neoprene", Fabric::Neoprene),
    ("terry", Fabric::Terry),
    ("crochet", Fabric::Crochet),
];

pub const NAMES: [&str; FABRICS.len()] = {
    let mut out = [""; FABRICS.len()];
    let mut i = 0;
    while i < out.len() {
        out[i] = FABRICS[i].0;
        i += 1;
    }
    out
};

/// How much more blue a picture of heights has where it shows threads.
pub const MARK: f64 = 0.25;

impl Fabric {
    pub fn name(self) -> &'static str {
        FABRICS.iter().find(|f| f.1 == self).map_or("cotton", |f| f.0)
    }

    /// The scan of it.
    pub fn tile(self) -> Option<&'static crate::weave::Tile> {
        // Those without a scan of their own show the threads of what comes nearest.
        crate::weave::tile(match self { Fabric::Neoprene => "jersey", Fabric::Terry => "fleece", Fabric::Crochet => "knit", f => f.name() })
    }

    /// How much of the light and dark of the threads of its scan shows in its colour: scans of dyed cloth
    /// have more of it than plain cloth of another colour would.
    pub fn grain(self) -> f64 {
        match self {
            Fabric::Knit => 0.34,
            Fabric::Corduroy | Fabric::Suede => 0.6,
            Fabric::Sweat => 0.5,
            Fabric::Twill => 0.7,
            _ => 1.0,
        }
    }

    /// A colour of this cloth. Its threads are not painted: they are drawn, or go into a file, as finely as
    /// can be seen there. A picture of heights is marked where they show.
    pub fn on(self, p: Rgb) -> Rgb {
        if raised() { [p[0], p[1], p[2] + MARK] } else { p }
    }

    /// What light does on it.
    pub fn stuff(self) -> Stuff {
        let s = Stuff::CLOTH;
        match self {
            Fabric::Cotton => s,
            Fabric::Linen => Stuff { sheen: 0.05, edge: 0.26, ..s },
            Fabric::Denim => Stuff { sheen: 0.04, edge: 0.22, form: 0.20, shine: 0.0, ..s },
            Fabric::Twill => Stuff { sheen: 0.07, shine: 0.03, ..s },
            Fabric::Wool => Stuff { sheen: 0.20, edge: 0.30, shine: 0.0, ..s },
            Fabric::Knit => Stuff { sheen: 0.18, edge: 0.32, shine: 0.0, ..s },
            Fabric::Corduroy => Stuff { sheen: 0.22, edge: 0.26, ..s },
            Fabric::Fleece => Stuff { sheen: 0.24, edge: 0.34, shine: 0.0, ..s },
            Fabric::Silk => Stuff { sheen: 0.10, edge: 0.20, form: 0.20, shine: 0.30, tight: 16.0, metal: 0.45, ..s },
            Fabric::Satin => Stuff { sheen: 0.06, edge: 0.16, form: 0.24, shine: 0.55, tight: 26.0, metal: 0.55, ..s },
            Fabric::Velvet => Stuff { sheen: 0.62, edge: 0.24, form: -0.06, deep: 1.35, shine: 0.0, ..s },
            Fabric::Leather => Stuff { sheen: 0.02, edge: 0.18, form: 0.22, shine: 0.42, tight: 34.0, metal: 0.10, ..s },
            Fabric::Jersey => Stuff { sheen: 0.08, edge: 0.26, shine: 0.0, ..s },
            Fabric::Sweat => Stuff { sheen: 0.14, edge: 0.30, shine: 0.0, ..s },
            Fabric::Tweed => Stuff { sheen: 0.16, edge: 0.28, shine: 0.0, ..s },
            Fabric::Suede => Stuff { sheen: 0.34, edge: 0.28, shine: 0.0, ..s },
            Fabric::Neoprene => Stuff { sheen: 0.08, edge: 0.20, form: 0.16, shine: 0.10, tight: 9.0, metal: 0.05, ..s },
            Fabric::Terry => Stuff { sheen: 0.22, edge: 0.36, shine: 0.0, ..s },
            Fabric::Crochet => Stuff { sheen: 0.10, edge: 0.28, shine: 0.0, ..s },
            Fabric::Lycra => Stuff { sheen: 0.05, edge: 0.18, form: 0.20, shine: 0.26, tight: 18.0, metal: 0.25, ..s },
        }
    }

    /// How it falls. Denim, jersey, rib, sweatshirt, ponte, plain cotton, thin polyester and swimwear were
    /// measured by Wang, O'Brien and Ramamoorthi ("Data-driven elastic models for cloth", 2011, as told in
    /// the material files of ARCSim); those marked with a star go by them and by what such cloth weighs.
    pub fn feel(self) -> Feel {
        let f = |weight, [weft, warp, slant]: [f32; 3], bend, thick, rub, mold, full| Feel { weight, weft, warp, slant, bend, thick, rub, air: 3.0, mold, full };
        match self {
            Fabric::Cotton => f(0.130, [1900.0, 2000.0, 45.0], 5.0, 0.00026, 0.35, 0.20, [0.115, 0.034]),
            Fabric::Linen => f(0.190, [1900.0, 1900.0, 50.0], 13.0, 0.00040, 0.35, 0.20, [0.140, 0.044]), // *
            Fabric::Denim => f(0.324, [230.0, 1050.0, 62.0], 15.0, 0.00070, 0.45, 0.30, [0.125, 0.026]),
            Fabric::Twill => f(0.240, [1200.0, 1800.0, 50.0], 11.0, 0.00045, 0.35, 0.25, [0.130, 0.034]), // *
            Fabric::Wool => f(0.380, [500.0, 700.0, 45.0], 26.0, 0.00160, 0.50, 0.60, [0.060, 0.012]), // *
            Fabric::Knit => f(0.276, [50.0, 180.0, 40.0], 7.0, 0.00200, 0.55, 0.12, [0.130, 0.036]),
            Fabric::Corduroy => f(0.320, [700.0, 1100.0, 50.0], 18.0, 0.00130, 0.45, 0.30, [0.115, 0.026]), // *
            Fabric::Fleece => f(0.250, [60.0, 200.0, 25.0], 9.0, 0.00250, 0.50, 0.25, [0.110, 0.034]), // *
            Fabric::Silk => f(0.070, [1900.0, 2000.0, 14.0], 1.3, 0.00012, 0.18, 0.05, [0.150, 0.050]), // *
            Fabric::Satin => f(0.128, [2050.0, 2050.0, 22.0], 4.0, 0.00025, 0.18, 0.08, [0.140, 0.045]),
            Fabric::Velvet => f(0.300, [300.0, 500.0, 30.0], 8.0, 0.00170, 0.40, 0.20, [0.115, 0.034]), // *
            Fabric::Leather => f(0.750, [3000.0, 3000.0, 700.0], 90.0, 0.00100, 0.50, 0.70, [0.070, 0.008]), // *
            Fabric::Jersey => f(0.187, [47.0, 230.0, 24.0], 4.0, 0.00060, 0.40, 0.08, [0.130, 0.040]),
            Fabric::Sweat => f(0.224, [45.0, 210.0, 20.0], 7.0, 0.00180, 0.50, 0.15, [0.130, 0.040]),
            Fabric::Tweed => f(0.360, [600.0, 800.0, 45.0], 22.0, 0.00140, 0.50, 0.50, [0.070, 0.014]), // *
            Fabric::Suede => f(0.500, [2000.0, 2000.0, 400.0], 45.0, 0.00090, 0.55, 0.60, [0.060, 0.008]), // *
            Fabric::Neoprene => f(0.620, [90.0, 160.0, 60.0], 60.0, 0.00300, 0.50, 0.30, [0.0, 0.0]), // *
            Fabric::Terry => f(0.420, [400.0, 600.0, 40.0], 20.0, 0.00300, 0.60, 0.30, [0.090, 0.022]), // *
            Fabric::Crochet => f(0.240, [40.0, 120.0, 18.0], 4.0, 0.00250, 0.50, 0.10, [0.130, 0.040]), // *
            Fabric::Lycra => f(0.204, [44.0, 150.0, 30.0], 10.0, 0.00060, 0.35, 0.05, [0.0, 0.0]),
        }
    }
}
