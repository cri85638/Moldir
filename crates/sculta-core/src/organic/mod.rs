//! Organic modelling: people, animals and other soft shapes sculpted in one pass.
//!
//! A figure is a list of [`Clay`] pieces (masses, tapered limbs, rounded blocks, plus carving and
//! painting). [`field::Field`] fuses them into a single implicit surface and [`mesher::sculpt`]
//! turns that surface into one watertight mesh whose cells shrink where the clay is thin, so
//! fingers and eyelids get detail while the back stays light. Nothing is re-meshed between
//! pieces, which is what erodes limbs when `smooth_boolean` is chained.
//!
//! [`human::Human`], [`quadruped::Quadruped`], [`bird::Bird`] and [`fish::Fish`] lay out ready-made
//! clay that callers can add to.
//!
//! Figures stand on `z = 0`, face `-Y` and have their left side at `+X`.

pub mod bird;
pub mod field;
pub mod fish;
pub mod human;
pub mod mesher;
pub mod quadruped;
pub mod rig;

pub use bird::Bird;
pub use field::{Clay, Field, Prim, Role};
pub use fish::Fish;
pub use human::Human;
pub use mesher::{sculpt, SculptOptions, Sculpted};
pub use quadruped::Quadruped;
pub use rig::Figure;
