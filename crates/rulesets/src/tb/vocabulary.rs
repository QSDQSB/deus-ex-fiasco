//! The words Trouble Brewing speaks at its boundary, one file per character
//! with the shared types in `common.rs` (D46). Types only, no logic.
//!
//! Fixtures are written in exactly these names and fields, so these files are
//! the one part of the ruleset a fixture author may read. The script's own
//! `Event`, `Prompt` and `Answer` are assembled from them with the `Ruleset`.

mod chef;
mod common;
mod death;
mod drunk;
mod empath;
mod investigator;
mod librarian;
mod poisoner;
mod spy;
mod washerwoman;

pub use chef::*;
pub use common::*;
pub use death::*;
pub use drunk::*;
pub use empath::*;
pub use investigator::*;
pub use librarian::*;
pub use poisoner::*;
pub use spy::*;
pub use washerwoman::*;
