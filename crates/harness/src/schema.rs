//! The shapes of the files the harness reads: pinned sources, rule entries and
//! fixtures. Unknown fields are refused, so a misspelt key is an error and not
//! a silently ignored expectation.

use clocktower_domain::{DiagnosticCode, Player, RuleStatus, Seq, Status};
use serde::Deserialize;
use serde_json::Value;

/// How much weight a pinned source carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Authority {
    /// States the rules. Rule entries cite these.
    Official,
    /// Advice on running the game. Pinned for context; it never justifies a rule.
    Guidance,
    /// An unofficial copy of official text, pinned to be compared with it. It never justifies a rule.
    Crosscheck,
    /// An English counterpart of official Chinese text, written by this
    /// project where the English text is silent. A rule may cite it only
    /// beside the Chinese passage it renders.
    Inferred,
}

/// The language a pinned source is written in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    En,
    Zh,
}

/// One pinned source.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceDoc {
    pub id: String,
    pub title: String,
    pub authority: Authority,
    pub language: Language,
    /// Edition, revision or app version: whatever identifies the text that was read.
    pub version: String,
    pub retrieved: String,
    pub url: Option<String>,
    /// Repository path of the committed text of the pinned version. Comes with `sha256`.
    pub file: Option<String>,
    /// Hash of the bytes of `file`.
    pub sha256: Option<String>,
    /// For an inferred text: the id of the official Chinese source it renders.
    #[serde(rename = "inferredFrom")]
    pub inferred_from: Option<String>,
    pub notes: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SourcesFile {
    /// Null until the official sources are pinned. No rule may be registered before that.
    pub ruleset_version: Option<String>,
    pub sources: Vec<SourceDoc>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Citation {
    /// An id from `sources.yaml`.
    pub r#ref: String,
    pub locator: String,
    pub quote: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct HouseRule {
    /// Name and version of the local ruling.
    pub house_rule: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub enum RuleSource {
    Cited(Citation),
    /// An explicitly versioned local ruling. Never to be presented as official.
    Local(HouseRule),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReviewerKind {
    Human,
    Agent,
}

/// Who checked a rule's fixtures against its source, and what they checked.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Review {
    pub by: ReviewerKind,
    pub reviewer: String,
    pub basis: String,
}

/// Why a ruleset cannot reach a rule's situation (D-proc-out-of-reach-rules).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReachKind {
    /// The pinned rules of the script leave no way for it to arise.
    Script,
    /// The engine refuses the way in, because what it needs is not built: a
    /// gap, shown to the Storyteller at its entry point.
    Refused,
}

/// A claim that a rule's situation cannot arise in its ruleset. Never evidence
/// for the rule: its evidence stays as its fixtures make it, and it may have none.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OutOfReach {
    pub kind: ReachKind,
    /// How the situation is closed off.
    pub because: String,
    /// The registered, implemented rules that close it off.
    pub closed_by: Vec<String>,
    /// Independent, gating, passing fixtures that show the refusal. Required for `refused`.
    #[serde(default)]
    pub witnesses: Vec<String>,
}

/// One entry of the rule registry (architecture §6).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub id: String,
    pub ruleset: String,
    pub title: String,
    /// The English passage, or a local ruling. Where the official English text
    /// is silent, this is the English counterpart inferred from the Chinese
    /// passage, and `source_zh` is then required.
    pub source: RuleSource,
    /// The Chinese passage: added once it has been compared with the English
    /// one, and always present beside an inferred English text.
    #[serde(rename = "sourceZh")]
    pub source_zh: Option<Citation>,
    /// Preconditions, triggering context and timing.
    pub timing: Option<String>,
    #[serde(default)]
    pub required: Vec<String>,
    #[serde(default)]
    pub permitted: Vec<String>,
    #[serde(default)]
    pub forbidden: Vec<String>,
    #[serde(default)]
    pub adjudication: Vec<String>,
    #[serde(default)]
    pub interactions: Vec<String>,
    pub status: RuleStatus,
    /// Repository path of the implementing file. Required once the status claims an implementation.
    pub implementation: Option<String>,
    /// What is unresolved and why. Required for `UNRESOLVED_RULING`.
    pub unresolved: Option<String>,
    /// Required for `VERIFIED_AGAINST_CASES`.
    pub review: Option<Review>,
    /// The ruleset cannot reach the rule's situation (D-proc-out-of-reach-rules).
    #[serde(rename = "outOfReach")]
    pub out_of_reach: Option<OutOfReach>,
    /// A general rule's evidence in the other scripts it applies to, each kept
    /// apart (D-arch-general-rules-per-script). The fields above hold its
    /// evidence in `ruleset`.
    #[serde(rename = "alsoIn", default)]
    pub also_in: Vec<ScriptEvidence>,
    /// Set on the copy of a general rule that [`Rule::per_script`] makes for
    /// a script of `alsoIn`; never read from the registry.
    #[serde(skip)]
    pub also: bool,
}

/// A general rule's status and evidence in one more script it applies to
/// (D-arch-general-rules-per-script): the same fields as the rule's own, for
/// that script alone.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScriptEvidence {
    pub ruleset: String,
    pub status: RuleStatus,
    pub implementation: Option<String>,
    pub unresolved: Option<String>,
    pub review: Option<Review>,
    #[serde(rename = "outOfReach")]
    pub out_of_reach: Option<OutOfReach>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Provenance {
    /// True only if the expected outcomes were derived from the sources
    /// without consulting the implementation.
    pub independent: bool,
    /// Where the expected outcomes came from: citation and reasoning.
    pub basis: String,
    pub author: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FixtureInput {
    /// Selects the one pending decision this matches.
    pub decision: Option<Value>,
    /// A literal decision id, for cases about ids that are not pending.
    pub decision_id: Option<Seq>,
    pub answer: Value,
    /// Overrides the current state version, for cases about stale inputs.
    pub state_version: Option<Seq>,
}

/// A manual override the Storyteller makes at this step (D38, D54, D93).
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FixtureOverride {
    pub reason: String,
    /// The registry rules whose outcome it replaced.
    #[serde(default)]
    pub replaces: Vec<String>,
    /// In the ruleset's own words.
    pub change: Value,
    /// Overrides the current state version, for cases about stale overrides.
    pub state_version: Option<Seq>,
}

fn accepted_by_default() -> bool {
    true
}

/// What a step must produce. Values are matched as described in [`crate::mismatches`].
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Expect {
    #[serde(default = "accepted_by_default")]
    pub accepted: bool,
    /// Exactly the codes of the diagnostics a rejection must carry.
    pub diagnostics: Option<Vec<DiagnosticCode>>,
    pub status: Option<Status>,
    pub outcome: Option<Value>,
    /// Every event this transition commits, in order.
    pub events: Option<Vec<Value>>,
    /// Every decision pending afterwards, in order.
    pub pending: Option<Vec<Value>>,
    /// Compared with the ruleset's view.
    pub view: Option<Value>,
    /// The engine stops here (BLOCKED) at a gap citing this rule. Without it a
    /// stop makes the fixture UNSUPPORTED. A fixture is never evidence for a rule
    /// it expects a stop on (D-arch-storyteller-rulings-recorded).
    pub stop: Option<ExpectedStop>,
}

/// A stop a fixture step expects: the rule the engine's UNSUPPORTED diagnostic cites.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExpectedStop {
    pub rule: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FixtureStep {
    pub note: Option<String>,
    pub input: Option<FixtureInput>,
    /// In place of `input`: a manual override.
    #[serde(rename = "override")]
    pub manual: Option<FixtureOverride>,
    pub expect: Expect,
}

/// One machine-readable test case (architecture §11).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fixture {
    pub id: String,
    pub title: String,
    pub ruleset: String,
    /// The registry rules this case is evidence for.
    pub rules: Vec<String>,
    pub provenance: Provenance,
    #[serde(default)]
    pub assumptions: Vec<String>,
    pub players: Vec<Player>,
    pub setup: Value,
    /// The first step is the opening advance and takes no input; every later step takes one.
    pub steps: Vec<FixtureStep>,
}

fn is_rule_id(id: &str) -> bool {
    let mut parts = id.split('-');
    let well_formed = |part: &str| {
        !part.is_empty()
            && part
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
    };
    parts.next().is_some_and(|first| {
        well_formed(first) && first.starts_with(|c: char| c.is_ascii_uppercase())
    }) && parts.clone().count() > 0
        && parts.all(well_formed)
}

fn is_fixture_id(id: &str) -> bool {
    !id.is_empty()
        && id.split(['.', '-']).all(|part| {
            !part.is_empty()
                && part
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        })
}

impl Rule {
    /// What is wrong with the entry beyond its shape.
    pub fn problems(&self) -> Vec<String> {
        let mut found = Vec::new();
        if !is_rule_id(&self.id) {
            found.push(format!(
                "\"{}\" is not a rule id; they look like TB-POISONER-1",
                self.id
            ));
        }
        found
    }

    /// The rule once for each script it applies to: itself, then a copy for
    /// each script of `alsoIn`, with that script's status and evidence in place
    /// of its own and `also` set (D-arch-general-rules-per-script). The copies
    /// share the rule's id and text.
    pub fn per_script(self) -> Vec<Rule> {
        let mut copies: Vec<Rule> = self
            .also_in
            .iter()
            .map(|script| Rule {
                ruleset: script.ruleset.clone(),
                status: script.status,
                implementation: script.implementation.clone(),
                unresolved: script.unresolved.clone(),
                review: script.review.clone(),
                out_of_reach: script.out_of_reach.clone(),
                also_in: Vec::new(),
                also: true,
                ..self.clone()
            })
            .collect();
        copies.insert(0, self);
        copies
    }

    /// The rule's name in a message: its id, and the script too for a copy of
    /// a general rule made for one more script.
    pub fn label(&self) -> String {
        if self.also {
            format!("{} in {}", self.id, self.ruleset)
        } else {
            self.id.clone()
        }
    }
}

impl Fixture {
    /// What is wrong with the fixture beyond its shape.
    pub fn problems(&self) -> Vec<String> {
        let mut found = Vec::new();
        if !is_fixture_id(&self.id) {
            found.push(format!(
                "\"{}\" is not a fixture id; they look like tb.poisoner.first-night",
                self.id
            ));
        }
        if self.rules.is_empty() {
            found.push(String::from(
                "a fixture must name the rules it is evidence for",
            ));
        }
        if self.steps.is_empty() {
            found.push(String::from("a fixture needs at least one step"));
        }
        for (index, step) in self.steps.iter().enumerate() {
            let at = format!("steps[{index}]");
            let acts = usize::from(step.input.is_some()) + usize::from(step.manual.is_some());
            match (acts, index) {
                (1.., 0) => found.push(format!("{at}: the first step takes no input")),
                (0, 1..) => found.push(format!("{at}: this step needs an input or an override")),
                (2.., 1..) => found.push(format!(
                    "{at}: give one of \"input\" and \"override\", not both"
                )),
                (0, 0) | (1, 1..) => {}
            }
            if let Some(input) = &step.input {
                if input.decision.is_some() == input.decision_id.is_some() {
                    found.push(format!(
                        "{at}: give exactly one of \"decision\" and \"decisionId\""
                    ));
                }
                if input.decision.as_ref().is_some_and(|d| !d.is_object()) {
                    found.push(format!("{at}: \"decision\" must be a mapping"));
                }
            }
            let expect = &step.expect;
            if let Some(stop) = &expect.stop {
                if !expect.accepted {
                    found.push(format!(
                        "{at}: a rejected step changes nothing, so it cannot expect a stop"
                    ));
                }
                if expect
                    .status
                    .is_some_and(|status| status != clocktower_domain::Status::Blocked)
                {
                    found.push(format!("{at}: a step that expects a stop is BLOCKED"));
                }
                if self.rules.contains(&stop.rule) {
                    found.push(format!(
                        "{at}: the fixture cites {}, which it expects the engine to stop on; a stop is never evidence for its rule",
                        stop.rule
                    ));
                }
            }
            if expect.accepted {
                if expect.events.is_none() || expect.pending.is_none() {
                    found.push(format!(
                        "{at}: an accepted step must list all of its \"events\" and \"pending\" decisions"
                    ));
                }
                if expect.diagnostics.is_some() {
                    found.push(format!(
                        "{at}: \"diagnostics\" belongs only to a rejected step"
                    ));
                }
            } else {
                if expect.diagnostics.as_ref().is_none_or(Vec::is_empty) {
                    found.push(format!(
                        "{at}: a rejected step must name its \"diagnostics\""
                    ));
                }
                if expect.events.is_some()
                    || expect.pending.is_some()
                    || expect.status.is_some()
                    || expect.view.is_some()
                    || expect.outcome.is_some()
                {
                    found.push(format!(
                        "{at}: a rejected step changes nothing, so it can only expect \"diagnostics\""
                    ));
                }
            }
        }
        found
    }
}
