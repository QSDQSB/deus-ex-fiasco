//! The kernel: a small event-sourced runtime that knows the input protocol
//! (architecture §5, §7) and nothing about any particular game.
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

mod kernel;
mod ruleset;

pub use kernel::{Act, Entry, Game, ReplayFailure, STEP_LIMIT, Transition, replay};
pub use ruleset::{Ruleset, Step};
