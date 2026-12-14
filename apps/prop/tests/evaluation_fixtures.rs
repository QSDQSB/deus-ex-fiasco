//! Gates the build on the evaluation fixtures (`specs/phase2/testing.md`):
//! every case meets its expectation and every invariant.

use clocktower_prop::fixtures::run_dir;
use clocktower_propositions::Limits;
use std::path::Path;

#[test]
fn every_evaluation_fixture_holds() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/propositions");
    let run = run_dir(&dir, &Limits::default());
    let mut problems: Vec<String> = run.errors.clone();
    for report in run.failed() {
        for failure in &report.failures {
            problems.push(format!("{} / {}: {failure}", report.fixture, report.case));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    assert!(!run.reports.is_empty(), "no evaluation fixture was found");
}
