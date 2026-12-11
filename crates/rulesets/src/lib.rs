//! Rule implementations for the real scripts, one module per script.
//!
//! Empty until the official sources are pinned (milestone M0): rule behaviour
//! enters this crate only through a registry entry that cites a pinned source.
//! See `CLAUDE.md` in this directory.
#![no_std]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::todo,
    clippy::unimplemented,
    clippy::unreachable,
    clippy::indexing_slicing,
    clippy::wildcard_enum_match_arm
)]

extern crate alloc;

use alloc::boxed::Box;
use alloc::vec::Vec;
use clocktower_runtime::Playable;

/// Every ruleset the runtime can play.
pub fn all() -> Vec<Box<dyn Playable>> {
    Vec::new()
}
