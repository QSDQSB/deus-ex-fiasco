//! Runs every fixture under `tests/fixtures` against the real rulesets and
//! holds `specs/ruleset-registry` to its claims.

use clocktower_harness::{SuiteLocation, assert_conformance};
use std::path::PathBuf;

#[test]
fn the_registry_the_fixtures_and_the_code_agree() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let location = SuiteLocation {
        registry_dir: root.join("specs/ruleset-registry"),
        fixtures_dir: root.join("tests/fixtures"),
        root,
    };
    assert_conformance(&location, &clocktower_rulesets::all());
}
