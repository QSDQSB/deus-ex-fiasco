//! The decisions of `specs/decisions.md` and what the build checks of them (D33,
//! D-proc-stable-decision-ids): unique ids, bilingual titles, references that
//! resolve, supersession that points back to an earlier decision, rule decisions
//! that say their basis and the rules they change, and verified rules reviewed
//! under them. Whether two decisions agree in meaning is not checkable here; that
//! stays with review and the owner.

use clocktower_domain::RuleStatus;
use clocktower_harness::{Authority, Suite};
use std::collections::BTreeSet;
use std::path::Path;

pub const FILE: &str = "specs/decisions.md";
/// Where decision references must resolve: the hand-written specs, registry, fixtures,
/// instructions and rules code, as the renumbering of D104-D108 had to touch them.
const SCANNED: [&str; 6] = [
    "specs",
    "tests",
    ".claude",
    "CLAUDE.md",
    "crates/rulesets/CLAUDE.md",
    "crates/rulesets/src",
];
/// Pinned sources, helpers' worktrees, and `decisions.md` itself (checked per decision).
const SKIPPED: [&str; 3] = ["sources", "worktrees", "decisions.md"];
/// The namespaces of a named id, `D-<namespace>-<slug>`: the kind of decision.
const KINDS: [&str; 3] = ["arch", "rule", "proc"];

#[derive(Debug, Default)]
pub struct Decision {
    pub id: String,
    /// For a rule decision: `official`, `derived` or `house`.
    pub basis: Option<String>,
    /// Registered rules whose required, permitted or forbidden behaviour this changes.
    pub rules: Vec<String>,
    pub supersedes: Vec<String>,
    pub refines: Vec<String>,
    pub body: String,
}

impl Decision {
    /// `arch`, `rule` or `proc` for a named id; `None` for a numbered one.
    fn kind(&self) -> Option<&str> {
        self.id.strip_prefix("D-")?.split('-').next()
    }
    fn links(&self) -> impl Iterator<Item = &String> {
        self.supersedes.iter().chain(&self.refines)
    }
}

fn word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Every decision reference in `text`, in order: `D12`, or `D-word-word…` in lower
/// case (so never a rule id). A `D` inside another word is not one; `D99-D103` is two.
pub fn refs(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let lower = |b: &u8| b.is_ascii_lowercase() || b.is_ascii_digit();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'D' || (i > 0 && word(bytes[i - 1])) {
            i += 1;
            continue;
        }
        let digits = bytes[i + 1..]
            .iter()
            .take_while(|b| b.is_ascii_digit())
            .count();
        let mut end = i + 1 + digits;
        let mut parts = usize::from(digits > 0);
        // `D-` and then words of lower case and digits joined by single hyphens.
        while digits == 0 && bytes.get(end) == Some(&b'-') && bytes.get(end + 1).is_some_and(lower)
        {
            end += 1;
            while bytes.get(end).is_some_and(lower) {
                end += 1;
            }
            parts += 1;
        }
        let token = digits > 0 || parts >= 2;
        if token && bytes.get(end).is_none_or(|b| !word(*b)) {
            out.push(text[i..end].to_string());
            i = end;
        } else {
            i += 1;
        }
    }
    out
}

/// The decisions of `decisions.md`, in order. A title is `**<id>. English / 中文**`;
/// a named decision's first line may hold `Basis: … · Rules: … · Supersedes: … ·
/// Refines: …`. Format problems are pushed.
pub fn parse(text: &str, problems: &mut Vec<String>) -> Vec<Decision> {
    let mut out: Vec<Decision> = Vec::new();
    let mut open = false;
    for line in text.lines() {
        if line.starts_with("## ") {
            open = false;
            continue;
        }
        let title = line
            .strip_prefix("**")
            .and_then(|rest| rest.strip_suffix("**"))
            .and_then(|inner| inner.split_once(". "))
            .filter(|(id, _)| refs(id) == [*id]);
        if let Some((id, title)) = title {
            if title.rsplit_once(" / ").is_none() {
                problems.push(format!("{FILE} {id}: the title has no Chinese"));
            }
            out.push(Decision {
                id: id.to_string(),
                ..Decision::default()
            });
            open = true;
            continue;
        }
        let Some(d) = out.last_mut().filter(|_| open) else {
            continue;
        };
        let first = d.body.trim().is_empty();
        let key = line.split_once(": ").map(|(key, _)| key);
        if first && matches!(key, Some("Basis" | "Rules" | "Supersedes" | "Refines")) {
            metadata(d, line, problems);
        } else {
            d.body.push_str(line);
            d.body.push('\n');
        }
    }
    out
}

fn metadata(d: &mut Decision, line: &str, problems: &mut Vec<String>) {
    let list = |value: &str| -> Vec<String> {
        value
            .split(',')
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(ToString::to_string)
            .collect()
    };
    for field in line.split(" · ") {
        match field.split_once(": ") {
            Some(("Basis", value)) => d.basis = Some(value.trim().to_string()),
            Some(("Rules", value)) => d.rules = list(value),
            Some(("Supersedes", value)) => d.supersedes = list(value),
            Some(("Refines", value)) => d.refines = list(value),
            _ => problems.push(format!("{FILE} {}: `{field}` is not a known field", d.id)),
        }
    }
}

fn names(text: &str, id: &str) -> bool {
    refs(text).iter().any(|r| r == id)
}

/// What the build refuses in the decisions, given the registry and the other files
/// (`(path, text)`) whose references must resolve.
pub fn check(decisions: &[Decision], suite: &Suite, files: &[(String, String)]) -> Vec<String> {
    let mut problems = Vec::new();
    let known: BTreeSet<&str> = decisions.iter().map(|d| d.id.as_str()).collect();
    let mut seen = BTreeSet::new();
    for d in decisions {
        if !seen.insert(d.id.as_str()) {
            problems.push(format!("{FILE}: {} is defined twice", d.id));
        }
    }
    let unknown = |at: &str, text: &str, problems: &mut Vec<String>| {
        for r in refs(text) {
            if !known.contains(r.as_str()) {
                problems.push(format!("{at}: names {r}, which is not a decision"));
            }
        }
    };
    for (path, text) in files {
        unknown(path, text, &mut problems);
    }
    for (i, d) in decisions.iter().enumerate() {
        let at = format!("{FILE} {}", d.id);
        unknown(&at, &d.body, &mut problems);
        let kind = d.kind();
        if kind.is_some_and(|k| !KINDS.contains(&k)) {
            problems.push(format!(
                "{at}: a named id is D-arch-…, D-rule-… or D-proc-…"
            ));
        }
        let rule = kind == Some("rule");
        if kind.is_none() && d.basis.is_none() && d.rules.is_empty() && d.links().count() == 0 {
            // A numbered decision without the line: written before it existed.
        } else if rule != matches!(d.basis.as_deref(), Some("official" | "derived" | "house")) {
            problems.push(format!(
                "{at}: a D-rule-… decision, and only one, says Basis: official, derived or house"
            ));
        }
        if !rule && !d.rules.is_empty() {
            problems.push(format!("{at}: only a D-rule-… decision lists Rules"));
        }
        // Links point back, so supersession can never go round in a circle.
        let earlier: BTreeSet<&str> = decisions[..i].iter().map(|d| d.id.as_str()).collect();
        for link in d.links() {
            if !earlier.contains(link.as_str()) {
                problems.push(format!("{at}: `{link}` is not an earlier decision"));
            }
        }
        for id in &d.rules {
            // A general rule is held once per script it applies to, and the
            // decision changes its one text in all of them
            // (D-arch-general-rules-per-script).
            let copies: Vec<_> = suite
                .rules
                .iter()
                .map(|(_, r)| r)
                .filter(|r| &r.id == id)
                .collect();
            if copies.is_empty() {
                problems.push(format!("{at}: {id} is not a registered rule"));
            }
            for r in copies {
                // Verified before this decision changed it: the claim no longer holds.
                if r.status == RuleStatus::VerifiedAgainstCases
                    && !r.review.as_ref().is_some_and(|v| names(&v.basis, &d.id))
                {
                    problems.push(format!(
                        "{}: verified, but its review does not name {}, which changes it; set it back to IMPLEMENTED_UNVERIFIED",
                        r.label(),
                        d.id
                    ));
                }
            }
        }
        if matches!(d.basis.as_deref(), Some("official" | "derived")) {
            let cited = suite.sources.sources.iter().any(|s| {
                matches!(s.authority, Authority::Official | Authority::Inferred)
                    && d.body.contains(&s.id)
            });
            if !cited {
                problems.push(format!(
                    "{at}: cites the pinned official or inferred source it rests on, by id"
                ));
            }
        }
        // A later decision that changes a rule an earlier one changed says how they relate.
        for e in &decisions[..i] {
            if let Some(shared) = d.rules.iter().find(|r| e.rules.contains(r))
                && !d.links().any(|l| l == &e.id)
            {
                problems.push(format!(
                    "{at}: changes {shared}, as {} does; say `Supersedes: {}` or `Refines: {}`",
                    e.id, e.id, e.id
                ));
            }
        }
    }
    problems
}

/// An independent fixture that names a decision a later one supersedes, and does not
/// name that later one: it may rest on what no longer holds. A fixture author
/// re-derives it; until then its rules are not implemented to or reviewed against it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stale {
    pub fixture: String,
    pub decision: String,
    pub rules: Vec<String>,
}

pub fn stale(decisions: &[Decision], suite: &Suite) -> Vec<Stale> {
    let mut out = Vec::new();
    for (_, f) in suite
        .fixtures
        .iter()
        .filter(|(_, f)| f.provenance.independent)
    {
        let named = refs(&format!(
            "{}\n{}",
            f.provenance.basis,
            f.assumptions.join("\n")
        ));
        for d in decisions {
            if d.supersedes.iter().any(|s| named.contains(s)) && !named.contains(&d.id) {
                out.push(Stale {
                    fixture: f.id.clone(),
                    decision: d.id.clone(),
                    rules: f.rules.clone(),
                });
            }
        }
    }
    out
}

/// The decisions of the repository at `root` and what the build refuses in them.
pub fn load(root: &Path, suite: &Suite) -> (Vec<Decision>, Vec<String>) {
    let mut problems = Vec::new();
    let text = std::fs::read_to_string(root.join(FILE)).unwrap_or_else(|e| {
        problems.push(format!("{FILE}: {e}"));
        String::new()
    });
    let decisions = parse(&text, &mut problems);
    let mut files = Vec::new();
    for path in SCANNED {
        collect(&root.join(path), path, &mut files);
    }
    problems.extend(check(&decisions, suite, &files));
    (decisions, problems)
}

fn collect(path: &Path, shown: &str, out: &mut Vec<(String, String)>) {
    if let Ok(entries) = std::fs::read_dir(path) {
        let mut entries: Vec<_> = entries.flatten().map(|e| e.path()).collect();
        entries.sort();
        for entry in entries {
            let name = entry.file_name().map(|n| n.to_string_lossy().into_owned());
            if !name.as_deref().is_some_and(|n| SKIPPED.contains(&n)) {
                let shown = format!("{shown}/{}", name.unwrap_or_default());
                collect(&entry, &shown, out);
            }
        }
    } else if let Ok(text) = std::fs::read_to_string(path) {
        out.push((shown.to_string(), text));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clocktower_harness::{SuiteLocation, load_suite};
    use std::path::PathBuf;

    fn root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// A verified rule `TB-A`, an unimplemented `TB-B`, one official source and two
    /// fixtures, without touching the disk.
    fn suite() -> Suite {
        let rule = |id: &str, status: &str, review: Option<&str>| {
            let mut json = serde_json::json!({"id": id, "ruleset": "tb", "title": "t",
                "source": {"ref": "en-wiki-x", "locator": "l"}, "status": status});
            if let Some(basis) = review {
                json["review"] =
                    serde_json::json!({"by": "agent", "reviewer": "r", "basis": basis});
            }
            (
                "f.yaml".to_string(),
                serde_json::from_value(json).expect("a rule"),
            )
        };
        let fixture = |id: &str, basis: &str| {
            let json = serde_json::json!({"id": id, "title": "t", "ruleset": "tb",
                "rules": ["TB-A"], "provenance": {"independent": true, "basis": basis},
                "players": [], "setup": {}, "steps": []});
            (
                "x.yaml".to_string(),
                serde_json::from_value(json).expect("a fixture"),
            )
        };
        let sources = serde_json::json!({"rulesetVersion": "v", "sources": [{"id": "en-wiki-x",
            "title": "X", "authority": "official", "language": "en", "version": "1",
            "retrieved": "d"}]});
        Suite {
            sources: serde_json::from_value(sources).expect("sources"),
            rules: vec![
                rule("TB-A", "VERIFIED_AGAINST_CASES", Some("read under D1")),
                rule("TB-B", "UNIMPLEMENTED", None),
            ],
            fixtures: vec![
                fixture("old", "derived under D1"),
                fixture("new", "derived under D1, as D-proc-s widens it"),
            ],
            problems: Vec::new(),
        }
    }

    fn problems(text: &str) -> Vec<String> {
        let mut problems = Vec::new();
        let decisions = parse(text, &mut problems);
        problems.extend(check(&decisions, &suite(), &[]));
        problems
    }

    const OLD: &str = "**D1. One / 一**\nText.\n\n";
    const RULE_B: &str = "**D-rule-b. B / 乙**\nBasis: derived · Rules: TB-B\nFrom en-wiki-x.\n";

    #[test]
    fn references_are_whole_tokens_never_rule_ids() {
        assert_eq!(
            refs("D1, D99-D103 and D-rule-ybd-x. Not 3D1, AD12, TB-DRUNK, D-TB-X or D-numbers."),
            ["D1", "D99", "D103", "D-rule-ybd-x"]
        );
        assert_eq!(refs("(D-proc-x)。D108。"), ["D-proc-x", "D108"]);
    }

    #[test]
    fn the_repository_decisions_hold() {
        let suite = load_suite(&SuiteLocation {
            registry_dir: root().join("specs/ruleset-registry"),
            fixtures_dir: root().join("tests/fixtures"),
            root: root(),
        });
        let (decisions, problems) = load(&root(), &suite);
        assert!(problems.is_empty(), "{problems:#?}");
        assert!(decisions.len() > 108);
        assert!(
            decisions
                .iter()
                .any(|d| d.id == "D-proc-stable-decision-ids")
        );
        assert!(stale(&decisions, &suite).is_empty());
    }

    #[test]
    fn a_title_without_chinese_is_refused() {
        assert_eq!(
            problems("**D1. One**\n"),
            ["specs/decisions.md D1: the title has no Chinese"]
        );
    }

    #[test]
    fn a_duplicate_id_is_refused_in_either_form() {
        let x = "**D-proc-x. A / 甲**\nText.\n";
        assert_eq!(
            problems(&format!("{OLD}{OLD}{x}{x}")),
            [
                "specs/decisions.md: D1 is defined twice",
                "specs/decisions.md: D-proc-x is defined twice"
            ]
        );
    }

    #[test]
    fn a_named_id_has_a_kind_and_a_rule_decision_its_basis() {
        assert_eq!(
            problems("**D-law-x. A / 甲**\nText.\n"),
            ["specs/decisions.md D-law-x: a named id is D-arch-…, D-rule-… or D-proc-…"]
        );
        assert_eq!(
            problems("**D-rule-x. A / 甲**\nText.\n"),
            [
                "specs/decisions.md D-rule-x: a D-rule-… decision, and only one, says Basis: official, derived or house"
            ]
        );
        assert_eq!(
            problems("**D-proc-x. A / 甲**\nBasis: house · Rules: TB-B · Colour: red\n"),
            [
                "specs/decisions.md D-proc-x: `Colour: red` is not a known field",
                "specs/decisions.md D-proc-x: a D-rule-… decision, and only one, says Basis: official, derived or house",
                "specs/decisions.md D-proc-x: only a D-rule-… decision lists Rules"
            ]
        );
        assert!(problems(RULE_B).is_empty());
    }

    #[test]
    fn an_unknown_reference_is_refused_wherever_it_is() {
        let mut problems = Vec::new();
        let decisions = parse(
            &format!("{OLD}**D-proc-x. A / 甲**\nSupersedes: D7\nAs D2 said.\n"),
            &mut problems,
        );
        let files = [(
            "tests/fixtures/a.yaml".to_string(),
            "under D-rule-gone".to_string(),
        )];
        assert_eq!(
            check(&decisions, &suite(), &files),
            [
                "tests/fixtures/a.yaml: names D-rule-gone, which is not a decision",
                "specs/decisions.md D-proc-x: names D2, which is not a decision",
                "specs/decisions.md D-proc-x: `D7` is not an earlier decision"
            ]
        );
    }

    #[test]
    fn a_link_points_back_so_there_is_no_cycle() {
        let text = "**D-proc-x. A / 甲**\nSupersedes: D-proc-y\n\
                    **D-proc-y. B / 乙**\nRefines: D-proc-x\n";
        assert_eq!(
            problems(text),
            ["specs/decisions.md D-proc-x: `D-proc-y` is not an earlier decision"]
        );
    }

    #[test]
    fn a_rule_decision_names_registered_rules_and_its_source() {
        assert_eq!(
            problems("**D-rule-x. A / 甲**\nBasis: official · Rules: TB-Z\nNo source.\n"),
            [
                "specs/decisions.md D-rule-x: TB-Z is not a registered rule",
                "specs/decisions.md D-rule-x: cites the pinned official or inferred source it rests on, by id"
            ]
        );
        // A house rule rests on no official text.
        assert!(problems("**D-rule-x. A / 甲**\nBasis: house\nLocal.\n").is_empty());
    }

    #[test]
    fn a_verified_rule_a_decision_changes_must_be_reviewed_under_it() {
        let text = "**D-rule-a. A / 甲**\nBasis: derived · Rules: TB-A\nen-wiki-x\n";
        assert_eq!(
            problems(text),
            [
                "TB-A: verified, but its review does not name D-rule-a, which changes it; set it back to IMPLEMENTED_UNVERIFIED"
            ]
        );
    }

    #[test]
    fn a_later_decision_on_the_same_rule_links_the_earlier() {
        let again = RULE_B.replace("rule-b. B", "rule-c. C");
        assert_eq!(
            problems(&format!("{RULE_B}{again}")),
            [
                "specs/decisions.md D-rule-c: changes TB-B, as D-rule-b does; say `Supersedes: D-rule-b` or `Refines: D-rule-b`"
            ]
        );
        let linked = again.replace("Rules: TB-B", "Rules: TB-B · Refines: D-rule-b");
        assert!(problems(&format!("{RULE_B}{linked}")).is_empty());
    }

    #[test]
    fn a_fixture_naming_a_superseded_decision_alone_is_stale() {
        let mut ignored = Vec::new();
        let decisions = parse(
            &format!("{OLD}**D-proc-s. A / 甲**\nSupersedes: D1\n"),
            &mut ignored,
        );
        assert_eq!(
            stale(&decisions, &suite()),
            [Stale {
                fixture: "old".into(),
                decision: "D-proc-s".into(),
                rules: vec!["TB-A".into()]
            }]
        );
    }
}
