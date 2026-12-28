//! What a character's file is like: its version, who made it and what others may do with it, and how
//! light it has to be.

use crate::parts::{Arg, Part};

/// Who may be the character.
pub const AVATAR: [&str; 3] = ["me", "licensed", "everyone"];
/// Who may earn money with it.
pub const TRADE: [&str; 3] = ["personal", "profit", "company"];
/// Whether it may be changed.
pub const CHANGE: [&str; 3] = ["no", "yes", "share"];

#[derive(Debug, Clone, PartialEq)]
pub struct FileOptions {
    /// VRM 0.x instead of 1.0.
    pub old: bool,
    pub title: Option<String>,
    pub edition: Option<String>,
    pub authors: Vec<String>,
    pub contact: Option<String>,
    pub references: Vec<String>,
    pub rights: Option<String>,
    /// Address of the licence, or of other terms.
    pub license: Option<String>,
    /// Numbers in [`AVATAR`], [`TRADE`] and [`CHANGE`].
    pub avatar: usize,
    pub trade: usize,
    pub change: usize,
    pub violence: bool,
    pub politics: bool,
    pub credit: bool,
    pub share: bool,
    /// Whether any of the above was asked for: else the file says what it always did.
    pub terms: bool,
    /// Rings and sides of the hair, 1 as usual.
    pub hair: f64,
    /// Most joints for swinging hair.
    pub bones: Option<usize>,
    /// Skin that no one sees is left out.
    pub hidden: bool,
    /// Side of the one picture everything is painted on, 0 for a picture for each piece.
    pub atlas: usize,
    /// Longest side of a picture, 0 for as it is.
    pub texture: usize,
    /// The 52 movements of face tracking.
    pub track: bool,
    pub thumbnail: bool,
    /// Normal, occlusion and displacement maps of clothes.
    pub maps: bool,
    /// Chains of bones in what hangs.
    pub swing: bool,
}

impl Default for FileOptions {
    fn default() -> Self {
        Self {
            old: false, title: None, edition: None, authors: Vec::new(), contact: None, references: Vec::new(), rights: None, license: None, avatar: 2, trade: 2, change: 2, violence: false, politics: false, credit: false, share: true,
            terms: false, hair: 1.0, bones: None, hidden: false, atlas: 0, texture: 0, track: true, thumbnail: false, maps: true, swing: true,
        }
    }
}

/// Keys of `file(...)`.
pub const KEYS: [&str; 26] = [
    "version", "title", "edition", "author", "contact", "reference", "rights", "license", "avatar", "trade", "change", "violence", "politics", "credit", "share", "hair", "bones", "hidden", "atlas", "texture", "track", "thumbnail", "materials", "polygons", "maps", "swing",
];

impl FileOptions {
    pub fn apply(&mut self, part: &Part) -> Result<(), String> {
        let text = |k: &str, a: &Arg, long: usize| match a {
            Arg::Text(t) if t.chars().count() <= long && !t.chars().any(char::is_control) => Ok(t.trim().to_string()),
            _ => Err(format!("{k}= takes a text of up to {long} characters")),
        };
        let one = |k: &str, a: &Arg, of: &[&str]| match a {
            Arg::Text(t) => of.iter().position(|o| o == t).ok_or_else(|| format!("{k}=\"{t}\" is not one of {}", of.join("|"))),
            _ => Err(format!("{k}= takes one of {}", of.join("|"))),
        };
        let side = |k: &str, a: &Arg| match a {
            Arg::Num(n) if [0.0, 256.0, 512.0, 1024.0, 2048.0, 4096.0].contains(n) => Ok(*n as usize),
            _ => Err(format!("{k}= takes 0, 256, 512, 1024, 2048 or 4096 pixels")),
        };
        for (k, a) in &part.args {
            let flag = || if let Arg::Flag(b) = a { Ok(*b) } else { Err(format!("{k}= takes true or false")) };
            match k.as_str() {
                "version" => self.old = match a { Arg::Num(n) if *n == 1.0 => false, Arg::Num(n) if *n == 0.0 => true, Arg::Text(t) if t.starts_with('1') => false, Arg::Text(t) if t.starts_with('0') => true, _ => return Err("version= takes \"1.0\" or \"0.0\"".into()) },
                "title" => self.title = Some(text(k, a, 80)?).filter(|t| !t.is_empty()),
                "edition" => self.edition = Some(text(k, a, 40)?),
                "author" => self.authors = text(k, a, 200)?.split(';').map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect(),
                "contact" => self.contact = Some(text(k, a, 200)?),
                "reference" => self.references = text(k, a, 600)?.split(';').map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect(),
                "rights" => self.rights = Some(text(k, a, 200)?),
                "license" => self.license = Some(text(k, a, 300)?).filter(|t| !t.is_empty()),
                "avatar" => self.avatar = one(k, a, &AVATAR)?,
                "trade" => self.trade = one(k, a, &TRADE)?,
                "change" => self.change = one(k, a, &CHANGE)?,
                "violence" => self.violence = flag()?,
                "politics" => self.politics = flag()?,
                "credit" => self.credit = flag()?,
                "share" => self.share = flag()?,
                "hair" | "polygons" => self.hair = match a { Arg::Num(n) if (0.2..=1.0).contains(n) => *n, _ => return Err(format!("{k}= takes a share of the usual detail from 0.2 to 1")) },
                "bones" => self.bones = Some(match a { Arg::Num(n) if (0.0..=184.0).contains(n) => *n as usize, _ => return Err("bones= takes the most joints of swinging hair, 0 to 184".into()) }),
                "hidden" => self.hidden = flag()?,
                "atlas" => self.atlas = side(k, a)?,
                "materials" => self.atlas = if flag()? { 2048 } else { 0 },
                "texture" => self.texture = side(k, a)?,
                "track" => self.track = flag()?,
                "maps" => self.maps = flag()?,
                "swing" => self.swing = flag()?,
                _ => self.thumbnail = flag()?,
            }
            self.terms |= matches!(k.as_str(), "title" | "edition" | "author" | "contact" | "reference" | "rights" | "license" | "avatar" | "trade" | "change" | "violence" | "politics" | "credit" | "share");
        }
        Ok(())
    }
}
