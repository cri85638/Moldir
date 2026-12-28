//! What stands out of a garment and what lies deeper: threads, seams, ribs and creases of what is
//! tied. None of it is painted as light and shade. A garment is painted twice, once in its colours
//! and once in heights (see [`crate::paint::raised`]); light, or whoever opens the file, makes shade
//! of the second. The folds of the cloth itself are in neither: they come from the way it falls.

use super::Spot;
use crate::fabric::Fabric;
use crate::mesh::{mix, ramp};
use crate::paint::{in_shade, mix3, raised, tint, Rgb};

/// The surface of a top: trunk and sleeves.
#[derive(Debug, Clone, Copy)]
pub struct Relief {
    pub fabric: Fabric,
    /// Metres that a share of the height of the figure is.
    pub metre: f64,
}

impl Relief {
    /// A colour with the threads of the cloth on it.
    pub(super) fn on(&self, p: Rgb, s: Spot) -> Rgb {
        let at = match s {
            Spot::Torso(a, y) => [a * 0.09, y],
            // Threads run along the arm.
            Spot::Sleeve(t, _, k) => [k * 0.16, t * 0.30],
            Spot::Lining => return p,
        };
        self.fabric.on(p, at.map(|v| v * self.metre))
    }
}

/// The surface of cloth that is laid out flat, `size` metres of it to a whole picture: legs, skirts,
/// aprons, capes and the lower half of coats.
#[derive(Debug, Clone, Copy)]
pub struct Flat {
    pub fabric: Fabric,
    pub size: [f64; 2],
}

impl Flat {
    pub(super) fn on(&self, p: Rgb, u: f64, w: f64) -> Rgb {
        self.fabric.on(p, [u * self.size[0], w * self.size[1]])
    }
}

/// What becomes of a colour in shade, and where something is modelled on it.
#[derive(Debug, Clone, Copy)]
pub struct Shades {
    dark: Rgb,
}

impl Shades {
    /// For cloth of this colour: light cloth takes a thinner shade than dark cloth.
    pub fn of(c: Rgb) -> Self {
        let bright = (0.30 * c[0] + 0.59 * c[1] + 0.11 * c[2]).clamp(0.0, 1.0);
        let k = mix(0.72, 0.40, ramp(0.45, 0.95, bright));
        // White and grey cloth takes its shade from the sky.
        let plain = 0.85 * ramp(0.14, 0.02, c.iter().copied().fold(0.0, f64::max) - c.iter().copied().fold(1.0, f64::min));
        Self { dark: mix3(in_shade(c, k), mix3([1.0; 3], [0.50, 0.47, 0.76], k), plain) }
    }

    /// What cloth of this colour is multiplied by where the light of a viewer does not reach it.
    pub fn shade(&self) -> Rgb {
        mix3([1.0; 3], self.dark, 0.92)
    }

    /// Creases of what is tied, wound or knitted in ribs: how deep and how high. They are heights, and
    /// colours stay as they are.
    pub fn on(&self, p: Rgb, [deep, high]: [f64; 2]) -> Rgb {
        if raised() { p.map(|v| (v - 0.17 * deep + 0.08 * high).clamp(0.0, 1.0)) } else { p }
    }
}

/// A line that lies deeper than the cloth beside it: what is left of it in the colours is faint.
pub fn furrow(c: Rgb) -> Rgb {
    if raised() { c.map(|v| (v - 0.16).max(0.0)) } else { tint(c, [0.90, 0.885, 0.92]) }
}
