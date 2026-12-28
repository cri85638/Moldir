//! What clothes are made of. A fabric says how its surface is raised, thread by thread, what light
//! does on it, and how it feels in the hand: the first goes into the picture of heights that every
//! garment has beside its colours, the second to the lamps, and the third to the cloth that falls.

use crate::mesh::{mix, ramp, Far};
use crate::paint::{hash, mix3, noise, raised, Rgb};
use crate::sim::Feel;
use crate::stuff::Stuff;
use std::f64::consts::TAU;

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
}

pub const FABRICS: [(&str, Fabric); 12] = [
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

/// Uneven spots of one size, from -1 to 1, without a direction.
fn spots(x: f64, y: f64, seed: i64) -> f64 {
    let (i, j) = (x.floor(), y.floor());
    let (f, g) = (crate::mesh::smooth(x - i), crate::mesh::smooth(y - j));
    let at = |a: f64, b: f64| hash((i + a) as i64 * 7919 + (j + b) as i64 * 104_729 + seed * 15_485_863);
    2.0 * mix(mix(at(0.0, 0.0), at(1.0, 0.0), f), mix(at(0.0, 1.0), at(1.0, 1.0), f), g) - 1.0
}

/// How far a place is from the edge between the two nearest of the points strewn over a plane, in
/// cells: nothing on the furrows between the grains of leather.
fn furrow(x: f64, y: f64) -> f64 {
    let (i, j) = (x.floor(), y.floor());
    let (mut one, mut two) = (9.0_f64, 9.0_f64);
    for (a, b) in (-1..=1).flat_map(|a| (-1..=1).map(move |b| (f64::from(a), f64::from(b)))) {
        let id = (i + a) as i64 * 7919 + (j + b) as i64 * 104_729;
        let d = (i + a + hash(id) - x).far(j + b + hash(id + 31) - y);
        if d < one { (one, two) = (d, one) } else if d < two { two = d }
    }
    two - one
}

impl Fabric {
    /// How high its surface lies at a place on it, `[across, along]` in metres: around nothing, in the
    /// measure of the picture of heights, where 1 is [`crate::maps::DEEP`].
    pub fn surface(self, [x, y]: [f64; 2]) -> f64 {
        match self {
            Fabric::Cotton => 0.012 * spots(x / 0.0016, y / 0.0016, 1),
            Fabric::Linen => {
                // Threads of uneven strength, now thick, now thin.
                let slub = |a: f64, b: f64, k: i64| (2.0 * noise(a / 0.0021 + 40.0, k) - 1.0) * (0.55 + 0.45 * spots(a / 0.0042, b / 0.030, k));
                0.030 * slub(x, y, 3) + 0.036 * slub(y, x, 5)
            }
            Fabric::Denim => 0.034 * ((x + 1.6 * y) / 0.0030 * TAU).sin() + 0.022 * spots(x / 0.0018, y / 0.0052, 7),
            Fabric::Twill => 0.018 * ((x + 1.2 * y) / 0.0030 * TAU).sin(),
            Fabric::Wool => 0.014 * ((x + 0.8 * y) / 0.0034 * TAU).sin() + 0.030 * spots(x / 0.0030, y / 0.0030, 9) + 0.015 * spots(x / 0.0013, y / 0.0013, 10),
            Fabric::Knit => {
                // Two legs of a stitch lean against each other, row over row.
                let (u, v) = (x / 0.0066, y / 0.0050);
                let side = (u.rem_euclid(1.0) - 0.5).abs();
                let leg = ((v + 1.25 * side) * TAU).sin();
                0.070 * (0.5 + 0.5 * leg) * ramp(0.02, 0.16, side) * ramp(0.50, 0.38, side) - 0.075 * ramp(0.10, 0.0, side) - 0.050 * ramp(0.42, 0.5, side)
            }
            Fabric::Corduroy => {
                let wale = (x / 0.0046).rem_euclid(1.0) - 0.5;
                0.13 * (1.0 - (2.0 * wale).powi(2)).max(0.0).sqrt() - 0.085 + 0.010 * spots(x / 0.0012, y / 0.0024, 11)
            }
            Fabric::Fleece => 0.030 * spots(x / 0.0042, y / 0.0042, 13) + 0.026 * spots(x / 0.0019, y / 0.0019, 14),
            Fabric::Silk | Fabric::Satin => 0.004 * spots(x / 0.012, y / 0.004, 15),
            Fabric::Velvet => 0.020 * spots(x / 0.0014, y / 0.0014, 17) + 0.018 * spots(x / 0.021, y / 0.034, 18),
            Fabric::Leather => 0.060 * ramp(0.0, 0.26, furrow(x / 0.0044, y / 0.0044)) - 0.045 + 0.018 * spots(x / 0.030, y / 0.030, 19),
        }
    }

    /// A colour with its threads on it, or in a picture of heights its surface.
    pub fn on(self, p: Rgb, at: [f64; 2]) -> Rgb {
        let h = self.surface(at);
        if raised() {
            return p.map(|v| (v + h).clamp(0.0, 1.0));
        }
        // What lies deeper has a little less light in its colour; that is all that is painted.
        let k = match self { Fabric::Denim => 1.1, Fabric::Linen | Fabric::Wool | Fabric::Knit => 0.9, Fabric::Corduroy => 0.6, Fabric::Leather => 0.5, _ => return p };
        // In a few steps, or files would be full of what no one can see.
        let h = (h * k * 40.0).round() / 40.0;
        let p = p.map(|v| (v * (1.0 + h)).clamp(0.0, 1.0));
        if self == Fabric::Denim {
            // The pale thread that crosses the blue one looks out here and there.
            return mix3(p, [0.93, 0.94, 0.95], (3.0 * ramp(0.20, 0.95, spots(at[0] / 0.0012, at[1] / 0.0030, 21))).round() * 0.036);
        }
        p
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
        }
    }

    /// How it falls.
    pub fn feel(self) -> Feel {
        let f = Feel::COTTON;
        match self {
            Fabric::Cotton => f,
            Fabric::Linen => Feel { fold: 1.0e4, full: [0.070, 0.022], ..f },
            Fabric::Denim => Feel { fold: 2.4e4, shear: 2.0e5, weight: 1.35, form: 0.6, full: [0.085, 0.014], ..f },
            Fabric::Twill => Feel { fold: 9.0e3, weight: 1.1, form: 0.25, full: [0.090, 0.018], ..f },
            Fabric::Wool => Feel { fold: 2.6e4, weight: 1.25, form: 1.6, full: [0.035, 0.006], ..f },
            Fabric::Knit => Feel { thread: 6.0e5, shear: 3.0e4, fold: 1.4e4, weight: 1.2, form: 0.4, full: [0.080, 0.022], ..f },
            Fabric::Corduroy => Feel { fold: 1.8e4, weight: 1.2, form: 0.5, full: [0.075, 0.014], ..f },
            Fabric::Fleece => Feel { thread: 8.0e5, fold: 1.8e4, weight: 1.15, form: 0.5, full: [0.080, 0.024], ..f },
            Fabric::Silk => Feel { fold: 1.6e3, shear: 2.0e4, weight: 0.8, air: 4.0, form: 0.2, full: [0.080, 0.030], ..f },
            Fabric::Satin => Feel { fold: 3.0e3, shear: 3.0e4, weight: 1.05, form: 0.3, full: [0.080, 0.026], ..f },
            Fabric::Velvet => Feel { fold: 9.0e3, weight: 1.35, form: 0.4, full: [0.070, 0.020], ..f },
            Fabric::Leather => Feel { fold: 7.0e4, shear: 4.0e5, weight: 1.5, form: 1.6, full: [0.040, 0.004], ..f },
        }
    }
}
