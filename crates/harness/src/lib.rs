//! The conformance harness: reads the rule registry and the fixtures, drives
//! each fixture through the runtime, and checks that every rule's status is
//! supported by its evidence (architecture §6 and §11).
//!
//! It knows no ruleset. Rulesets are handed to it as [`Playable`]s.
//!
//! [`Playable`]: clocktower_runtime::Playable

mod conformance;
mod load;
mod matching;
mod run;
mod schema;

pub use conformance::{
    Cites, ConformanceReport, FixtureReport, LedgerRow, assert_conformance, format_ledger,
    run_conformance,
};
pub use load::{Suite, SuiteLocation, load_suite};
pub use matching::mismatches;
pub use run::{FixtureRun, run_fixture};
pub use schema::{
    Authority, Citation, Expect, ExpectedStop, Fixture, FixtureInput, FixtureStep, HouseRule,
    Language, OutOfReach, Provenance, ReachKind, Review, ReviewerKind, Rule, RuleSource, SourceDoc,
    SourcesFile,
};
