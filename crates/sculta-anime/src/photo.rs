//! The studio a picture is taken in: what is behind the character, where the light comes from, and
//! what the lens adds. Files know nothing of it.

use crate::light::{Mood, MOODS};
use crate::mesh::{ramp, Far};
use crate::paint::{hex, mix3, Rgb};

#[derive(Debug, Clone, PartialEq)]
pub struct Photo {
    /// Two flat tones, as a plain anime viewer shows them, instead of the light of a studio.
    pub flat: bool,
    /// Colours that tell how tightly clothes are held, instead of their own.
    pub tension: bool,
    /// Which of [`MOODS`] the lamps are set up for.
    pub mood: usize,
    /// Colours at the top and at the bottom, or none for a picture that is clear behind the figure.
    pub behind: Option<[Rgb; 2]>,
    /// Whether they are the ones that come with the mood.
    pub own_wall: bool,
    /// How dark shadows are, how soft the edges of shadows, how far light goes in
    /// skin, how much things shine, and light along the edge: all 1 as usual.
    pub shadow: f64,
    pub soft: f64,
    pub skin: f64,
    pub shine: f64,
    pub rim: f64,
    /// How much light narrow places lose, and how high threads and seams stand, 1 as usual.
    pub occlusion: f64,
    pub relief: f64,
    /// Whether a figure seen whole throws a shadow on the floor.
    pub floor: bool,
    /// Degrees the key light stands to the viewer's right and above.
    pub light: Option<[f64; 2]>,
    pub light_color: Rgb,
    /// How bright the lit side is and how much light reaches the shade, 1 as usual.
    pub strength: f64,
    pub fill: f64,
    /// Glow around what is brighter than `bloom_from`.
    pub bloom: f64,
    pub bloom_from: f64,
    pub bloom_color: Rgb,
    /// Angle of view in degrees, 0 for a picture without perspective.
    pub lens: f64,
}

impl Default for Photo {
    fn default() -> Self {
        Self { flat: false, tension: false, mood: 0, own_wall: true, shadow: 1.0, soft: 1.0, skin: 1.0, shine: 1.0, rim: 1.0, occlusion: 1.0, relief: 1.0, floor: true, behind: Some([[0.945, 0.957, 0.980], [0.850, 0.880, 0.930]]), light: None, light_color: [1.0; 3], strength: 1.0, fill: 1.0, bloom: 0.0, bloom_from: 0.75, bloom_color: [1.0; 3], lens: 0.0 }
    }
}

impl Photo {
    /// `"clear"`, one colour, or two of them from top to bottom, such as `"#a0c8ff #ffffff"`.
    pub fn backdrop(text: &str) -> Result<Option<[Rgb; 2]>, String> {
        if text == "clear" {
            return Ok(None);
        }
        let one = |t: &str| t.strip_prefix('#').filter(|t| t.len() == 6).and_then(|t| u32::from_str_radix(t, 16).ok()).map(hex);
        let all: Vec<Rgb> = text.split_whitespace().map(|t| one(t).ok_or_else(|| "background= takes \"clear\", a colour such as \"#a0c8ff\", or two of them from top to bottom".to_string())).collect::<Result<_, _>>()?;
        match all[..] {
            [a] => Ok(Some([a, a])),
            [a, b] => Ok(Some([a, b])),
            _ => Err("background= takes one colour or two".into()),
        }
    }

    pub fn mood(&self) -> &'static Mood {
        &MOODS[self.mood.min(MOODS.len() - 1)]
    }

    /// Whether nothing is behind the figure.
    pub fn clear(&self) -> bool {
        self.behind.is_none()
    }

    /// What is behind the figure at a place of the picture, from the left and from the top. The wall
    /// of a mood is lit in the middle; one of a colour of its own is that colour everywhere.
    pub fn backdrop_at(&self, mood: &Mood, x: f64, y: f64) -> Rgb {
        if !self.own_wall {
            return self.wall(y);
        }
        let c = mix3(mood.behind[0], mood.behind[1], ramp(0.0, 1.0, y));
        let far = (0.9 * (x - 0.5)).far(0.75 * (y - 0.42));
        let lit = ramp(0.62, 0.05, far);
        mix3(c.map(|v| v * (0.955 + 0.045 * lit)), [1.0; 3], 0.16 * lit * (0.35 + 0.65 * (c[0] + c[1] + c[2]) / 3.0))
    }

    /// The light on a colour that is lit, or in shade.
    pub fn cast(&self, c: Rgb, lit: f64) -> Rgb {
        let k = self.fill + (self.strength - self.fill) * lit;
        [0, 1, 2].map(|i| (c[i] * k * (1.0 + (self.light_color[i] - 1.0) * (0.35 + 0.65 * lit))).min(1.0))
    }

    pub fn usual_light(&self) -> bool {
        let u = Self::default();
        self.light.is_none() && self.light_color == u.light_color && self.strength == 1.0 && self.fill == 1.0
    }

    /// Adds the glow of the bright places to a picture.
    pub fn glow(&self, px: &mut [Rgb], w: usize, h: usize) {
        if self.bloom <= 0.0 {
            return;
        }
        let mut soft: Vec<Rgb> = px.iter().map(|c| { let l = 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2]; let k = ((l - self.bloom_from) / (1.0 - self.bloom_from).max(0.05)).clamp(0.0, 1.0); c.map(|v| v * k) }).collect();
        let mut sum = vec![[0.0; 3]; px.len()];
        for r in [h / 90 + 1, h / 30 + 2] {
            for _ in 0..2 {
                for (many, step, lines, jump) in [(w, 1, h, w), (h, w, w, 1)] {
                    let old = soft.clone();
                    for l in 0..lines {
                        let at = |k: isize| old[l * jump + k.clamp(0, many as isize - 1) as usize * step];
                        let mut now = (-(r as isize)..=r as isize).fold([0.0; 3], |a, k| { let c = at(k); [a[0] + c[0], a[1] + c[1], a[2] + c[2]] });
                        for k in 0..many as isize {
                            soft[l * jump + k as usize * step] = now.map(|v| v / (2 * r + 1) as f64);
                            let (go, come) = (at(k - r as isize), at(k + r as isize + 1));
                            (0..3).for_each(|i| now[i] += come[i] - go[i]);
                        }
                    }
                }
            }
            sum.iter_mut().zip(&soft).for_each(|(s, c)| (0..3).for_each(|i| s[i] += c[i]));
        }
        for (c, s) in px.iter_mut().zip(&sum) {
            let add = [0, 1, 2].map(|i| (s[i] * 0.6 * self.bloom * self.bloom_color[i]).clamp(0.0, 1.0));
            *c = [0, 1, 2].map(|i| c[i] + add[i] - c[i] * add[i]);
        }
    }

    pub fn wall(&self, y: f64) -> Rgb {
        let [a, b] = self.behind.unwrap_or([[1.0; 3]; 2]);
        mix3(a, b, y)
    }
}
