//! The words Bad Moon Rising speaks at its boundary, one file per character
//! with the shared types in `common.rs` (D46, D-arch-bmr-ruleset). Types only,
//! no logic.
//!
//! The words of the general rules mean the same in every script, so they are
//! named once and re-exported from Trouble Brewing's vocabulary, never copied
//! (`general.rs`). What differs by script (the setup, the view, the script's
//! `Event`, `Prompt` and `Answer`, the overrides) is this script's own.
//!
//! Fixtures are written in exactly these names and fields, so these files, and
//! the Trouble Brewing files `general.rs` names, are the one part of the
//! ruleset a fixture author may read.

mod common;
mod fool;
mod general;
mod innkeeper;
mod overrides;
mod pukka;
mod zombuul;

pub use common::*;
pub use fool::*;
pub use general::*;
pub use innkeeper::*;
pub use overrides::*;
pub use pukka::*;
pub use zombuul::*;
