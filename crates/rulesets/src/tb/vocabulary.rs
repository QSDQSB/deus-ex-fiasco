//! The words Trouble Brewing speaks at its boundary, one file per character
//! with the shared types in `common.rs` (D46). Types only, no logic.
//!
//! Fixtures are written in exactly these names and fields, so these files are
//! the one part of the ruleset a fixture author may read. The script's own
//! `Event`, `Prompt` and `Answer` are assembled from them with the `Ruleset`.

mod common;
mod death;
mod drunk;
mod empath;
mod fortuneteller;
mod poisoner;
mod ravenkeeper;
mod spy;
mod undertaker;

pub use common::*;
pub use death::*;
pub use drunk::*;
pub use empath::*;
pub use fortuneteller::*;
pub use poisoner::*;
pub use ravenkeeper::*;
pub use spy::*;
pub use undertaker::*;
