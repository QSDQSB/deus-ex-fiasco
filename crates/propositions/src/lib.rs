//! Propositions: statements about a game, as typed trees, and their
//! deterministic evaluation against a read-only context (Phase II).
//!
//! The language, its validation, its rendering and its semantics are defined
//! in `specs/phase2/proposition-language.md`; this crate follows that file.
//! It reads a game only through [`SemanticContext`], names no ruleset, and has
//! no way to change a game, run an ability or make a decision. It does not
//! know how a proposition was obtained: one from a mapper is as untrusted as
//! one typed by hand until [`validate`] has passed it.
//!
//! The engine does not depend on this crate, and this crate depends on the
//! engine only for the ids and the player record of `clocktower-domain`.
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

pub mod ast;
pub mod context;
pub mod eval;
pub mod render;
pub mod scenario;
pub mod validate;
pub mod vocabulary;

pub use ast::{
    Alignment, ArithFn, Basis, CharacterId, CharacterType, Cmp, DeterminationId, Expr, LifeBasis,
    TimeRef,
};
pub use context::{
    ExternalFact, ExternalGroup, Lookup, MomentLookup, SemanticContext, SnapshotRef,
};
pub use eval::{
    Aspect, Evaluation, Issue, IssueCode, Kind, ResolvedMoment, Shown, Source, SourceKind, Trace,
    Verdict, evaluate,
};
pub use render::{render, render_both};
pub use scenario::Scenario;
pub use validate::{
    Diagnostic, DiagnosticCode, Limits, Sort, is_name, parse, parse_value, validate,
};
pub use vocabulary::{Bilingual, Determination, Language, PublicVocabulary, Script, Vocabulary};
