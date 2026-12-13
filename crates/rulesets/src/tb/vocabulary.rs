//! The words Trouble Brewing speaks at its boundary, one file per character
//! with the shared types in `common.rs` (D46). Types only, no logic.
//!
//! Fixtures are written in exactly these names and fields, so these files are
//! the one part of the ruleset a fixture author may read. The script's own
//! `Event`, `Prompt` and `Answer` are assembled from them with the `Ruleset`.

mod abilities;
mod butler;
mod character_types;
mod chef;
mod common;
mod death;
mod drunk;
mod empath;
mod executions;
mod fortuneteller;
mod game_end;
mod imp;
mod investigator;
mod librarian;
mod mayor;
mod monk;
mod nominations;
mod overrides;
mod phases;
mod poisoner;
mod ravenkeeper;
mod recluse;
mod saint;
mod scarletwoman;
mod slayer;
mod spy;
mod undertaker;
mod virgin;
mod voting;
mod washerwoman;

pub use abilities::*;
pub use butler::*;
pub use character_types::*;
pub use chef::*;
pub use common::*;
pub use death::*;
pub use drunk::*;
pub use empath::*;
pub use executions::*;
pub use fortuneteller::*;
pub use game_end::*;
pub use imp::*;
pub use investigator::*;
pub use librarian::*;
pub use mayor::*;
pub use monk::*;
pub use nominations::*;
pub use overrides::*;
pub use phases::*;
pub use poisoner::*;
pub use ravenkeeper::*;
pub use recluse::*;
pub use saint::*;
pub use scarletwoman::*;
pub use slayer::*;
pub use spy::*;
pub use undertaker::*;
pub use virgin::*;
pub use voting::*;
pub use washerwoman::*;
