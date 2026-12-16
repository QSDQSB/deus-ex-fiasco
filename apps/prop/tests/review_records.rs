//! The review records (`specs/phase2/testing.md`, "Review of the evaluation
//! fixtures"): the build checks that each is well formed, and these tests,
//! the implementer's, check how the ledger reads a record. They verify no
//! fixture.

use clocktower_prop::fixtures::{CaseReport, Run, run_dir};
use clocktower_prop::ledger::{self, Status, check, fnv, load_reviews, stamp};
use clocktower_propositions::Limits;
use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn every_review_record_is_well_formed() {
    let root = root();
    let run = run_dir(&root.join("tests/propositions"), &Limits::default());
    let reviews = match load_reviews(&root.join("tests/proposition-reviews")) {
        Ok(reviews) => reviews,
        Err(errors) => panic!("{}", errors.join("\n")),
    };
    let errors = check(&reviews, &run, &root);
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

/// A scratch directory holding one fixture-like file, and a run with two
/// cases: one uses `seatOf`, one fails.
fn world(name: &str) -> (PathBuf, Run) {
    let dir = std::env::temp_dir().join(format!("prop-ledger-{name}-{}", std::process::id()));
    fs::create_dir_all(&dir).expect("scratch directory");
    fs::write(dir.join("f.yaml"), "id: prop.f\ncases: []\n").expect("scratch file");
    fs::write(dir.join("spec.md"), "the specification\n").expect("scratch file");
    let tree = r#"{"op":"compare","cmp":"eq","left":{"op":"seatOf","player":{"op":"player","id":"p1"}},"right":{"op":"int","value":1}}"#;
    let report = |case: &str, failures: Vec<String>| CaseReport {
        fixture: String::from("prop.f"),
        case: String::from(case),
        independent: true,
        failures,
        rendered: Some((
            String::from(tree),
            clocktower_propositions::Bilingual {
                en: String::new(),
                zh: String::new(),
            },
        )),
    };
    let run = Run {
        files: 1,
        reports: vec![
            report("passes", Vec::new()),
            report("fails", vec![String::from("x")]),
        ],
        errors: Vec::new(),
    };
    (dir, run)
}

fn record(subject: &str, verdict: &str, case: &str, finding: &str) -> String {
    format!(
        "id: review.t\nreviewer: {{ kind: agent, name: proposition-reviewer }}\ndate: 2026-12-15\n\
         documents:\n  - {{ path: spec.md, fnv: null }}\nfiles:\n  - path: f.yaml\n    fnv: null\n\
         findings: [{finding}]\n\
         subjects:\n  - subject: {subject}\n    verdict: {verdict}\n    cases: [{case}]\n    note: n\n"
    )
}

fn status(dir: &Path, run: &Run, text: &str, subject: &str) -> Status {
    let review = serde_saphyr::from_str(text).expect("a record");
    ledger::ledger(&[review], run, dir)
        .into_iter()
        .find(|line| line.subject == subject)
        .map(|line| line.status)
        .expect("the subject")
}

#[test]
fn stamping_records_each_digest_and_agreement_then_verifies() {
    let (dir, run) = world("stamp");
    let text = record("op.seatOf", "agrees", "prop.f/passes", "");
    assert_eq!(status(&dir, &run, &text, "op.seatOf"), Status::Unreviewed);
    let stamped = stamp(&text, &dir).expect("stamped");
    assert!(stamped.contains(&fnv(b"the specification\n")));
    assert!(stamped.contains(&fnv(b"id: prop.f\ncases: []\n")));
    assert_eq!(status(&dir, &run, &stamped, "op.seatOf"), Status::Verified);
    assert_eq!(status(&dir, &run, &stamped, "op.count"), Status::Untested);
    let review = serde_saphyr::from_str(&stamped).expect("a record");
    assert!(check(&[review], &run, &dir).is_empty());
    // A file read changes: the agreement no longer holds.
    fs::write(dir.join("f.yaml"), "id: prop.f\ncases: [changed]\n").expect("scratch file");
    assert_eq!(status(&dir, &run, &stamped, "op.seatOf"), Status::Stale);
}

#[test]
fn a_failing_or_unknown_case_never_verifies() {
    let (dir, run) = world("failing");
    let stamped = stamp(&record("op.seatOf", "agrees", "prop.f/fails", ""), &dir).expect("stamped");
    assert_eq!(
        status(&dir, &run, &stamped, "op.seatOf"),
        Status::Unreviewed
    );
    let unknown =
        stamp(&record("section.5.4", "agrees", "prop.f/nowhere", ""), &dir).expect("stamped");
    let review = serde_saphyr::from_str(&unknown).expect("a record");
    assert!(!check(&[review], &run, &dir).is_empty());
}

#[test]
fn a_dispute_outranks_agreement() {
    let (dir, run) = world("dispute");
    let finding = "{ case: prop.f/passes, kind: wrong, note: n }";
    let stamped = stamp(
        &record("op.seatOf", "agrees", "prop.f/passes", finding),
        &dir,
    )
    .expect("stamped");
    assert_eq!(status(&dir, &run, &stamped, "op.seatOf"), Status::Disputed);
    let stamped = stamp(
        &record("section.5.4", "disagrees", "prop.f/passes", ""),
        &dir,
    )
    .expect("stamped");
    assert_eq!(
        status(&dir, &run, &stamped, "section.5.4"),
        Status::Disputed
    );
}

#[test]
fn an_unstamped_record_is_refused_by_the_build() {
    let (dir, run) = world("unstamped");
    let review = serde_saphyr::from_str(&record("op.seatOf", "agrees", "prop.f/passes", ""))
        .expect("a record");
    assert!(
        check(&[review], &run, &dir)
            .iter()
            .any(|error| error.contains("not stamped"))
    );
}

#[test]
fn a_changed_progress_record_leaves_a_review_standing() {
    let (dir, run) = world("progress");
    fs::create_dir_all(dir.join("specs/phase2")).expect("scratch directory");
    fs::write(dir.join("specs/phase2/status.md"), "before\n").expect("scratch file");
    let text = record("op.seatOf", "agrees", "prop.f/passes", "").replace(
        "documents:\n",
        "documents:\n  - { path: specs/phase2/status.md, fnv: null }\n",
    );
    let stamped = stamp(&text, &dir).expect("stamped");
    fs::write(dir.join("specs/phase2/status.md"), "after\n").expect("scratch file");
    assert_eq!(status(&dir, &run, &stamped, "op.seatOf"), Status::Verified);
    fs::write(dir.join("spec.md"), "the specification, amended\n").expect("scratch file");
    assert_eq!(status(&dir, &run, &stamped, "op.seatOf"), Status::Stale);
}

#[test]
fn a_changed_fixture_makes_stale_only_what_rests_on_it() {
    let (dir, run) = world("partial");
    fs::write(dir.join("g.yaml"), "id: prop.g\ncases: []\n").expect("scratch file");
    let text = record("op.seatOf", "agrees", "prop.f/passes", "")
        .replace("files:\n", "files:\n  - { path: g.yaml, fnv: null }\n");
    let stamped = stamp(&text, &dir).expect("stamped");
    fs::write(dir.join("g.yaml"), "id: prop.g\ncases: [changed]\n").expect("scratch file");
    assert_eq!(status(&dir, &run, &stamped, "op.seatOf"), Status::Verified);
}

#[test]
fn a_record_whose_files_changed_may_cite_a_case_that_is_gone() {
    let (dir, run) = world("renamed");
    let stamped =
        stamp(&record("op.seatOf", "agrees", "prop.f/passes", ""), &dir).expect("stamped");
    let renamed = Run {
        reports: Vec::new(),
        ..run
    };
    let review: clocktower_prop::ledger::Review =
        serde_saphyr::from_str(&stamped).expect("a record");
    assert!(!check(std::slice::from_ref(&review), &renamed, &dir).is_empty());
    fs::write(dir.join("f.yaml"), "id: prop.f\ncases: [renamed]\n").expect("scratch file");
    assert!(check(&[review], &renamed, &dir).is_empty());
}
