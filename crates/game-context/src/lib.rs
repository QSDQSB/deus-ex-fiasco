//! Read-only contexts over real games (Phase II, stage P2.2): the adapters
//! that let a proposition be evaluated against a game the engine ran.
//!
//! An adapter implements [`SemanticContext`](clocktower_propositions::SemanticContext)
//! for one snapshot of one game (`specs/phase2/integration-contract.md`). It
//! reads the ruleset's view and public tables and nothing else: it appends
//! nothing to a history, answers no decision, and computes no rule. What it
//! was not given it says it does not hold; it never fills a gap with a value
//! that happens to be at hand.
//!
//! No crate of the engine depends on this one.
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

pub mod tb;

pub use tb::TbContext;
