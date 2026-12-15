//! Regression cases for the mapper boundary, written by the implementer:
//! what a mapper returns is untrusted, and the reference mapper never guesses.

use clocktower_mapper::{
    Checked, MapOutcome, MapRequest, Mapper, Phrase, PhrasebookMapper, check, normalise,
};
use clocktower_propositions::{DiagnosticCode, Language, Limits, PublicVocabulary};
use serde_json::json;

fn vocabulary() -> PublicVocabulary {
    serde_json::from_value(json!({
        "players": [{ "id": "p1", "seat": 1, "name": "Ann" }, { "id": "p2", "seat": 2, "name": "Bo" }],
        "script": { "id": "mock", "characters": { "baker": "Townsfolk", "fiend": "Demon" } }
    }))
    .expect("vocabulary")
}

fn request(text: &str) -> MapRequest {
    MapRequest {
        language: Language::En,
        text: String::from(text),
        vocabulary: vocabulary(),
        names: Default::default(),
        facts: Vec::new(),
        groups: Vec::new(),
        determinations: Vec::new(),
        now: None,
    }
}

fn alive(player: &str) -> serde_json::Value {
    json!({ "op": "alive", "player": { "op": "player", "id": player }, "basis": "actual", "at": "now" })
}

#[test]
fn a_returned_tree_that_names_an_unknown_player_is_invalid_not_a_reading() {
    let checked = check(
        MapOutcome::Mapped {
            proposition: alive("p9"),
        },
        &request("Player 9 is alive."),
        &Limits::default(),
    );
    let Checked::Invalid { diagnostics } = checked else {
        panic!("expected an invalid answer, got {checked:?}");
    };
    assert_eq!(
        diagnostics.first().map(|d| d.code),
        Some(DiagnosticCode::UnknownPlayer)
    );
}

#[test]
fn a_mapper_cannot_name_a_determination_it_was_not_given() {
    let tree = json!({ "op": "compare", "cmp": "eq",
        "left": { "op": "alignmentOf", "player": { "op": "player", "id": "p1" },
                  "basis": { "registered": { "for": "seer-n2" } } },
        "right": { "op": "alignment", "value": "Evil" } });
    let checked = check(
        MapOutcome::Mapped { proposition: tree },
        &request("x"),
        &Limits::default(),
    );
    let Checked::Invalid { diagnostics } = checked else {
        panic!("expected an invalid answer, got {checked:?}");
    };
    assert_eq!(
        diagnostics.first().map(|d| d.code),
        Some(DiagnosticCode::UnknownDetermination)
    );
}

#[test]
fn an_ambiguous_answer_with_one_reading_is_invalid() {
    let checked = check(
        MapOutcome::Ambiguous {
            readings: vec![alive("p1")],
        },
        &request("x"),
        &Limits::default(),
    );
    assert!(matches!(checked, Checked::Invalid { .. }));
}

#[test]
fn a_valid_reading_comes_back_with_both_renderings() {
    let checked = check(
        MapOutcome::Mapped {
            proposition: alive("p1"),
        },
        &request("Player 1 is alive."),
        &Limits::default(),
    );
    let Checked::Mapped { candidate } = checked else {
        panic!("expected a reading, got {checked:?}");
    };
    assert_eq!(candidate.rendering.en, "player p1 is actually alive now");
    assert_eq!(candidate.rendering.zh, "玩家 p1 当前实际存活");
}

#[test]
fn the_phrasebook_declines_what_it_was_not_built_from() {
    let mapper = PhrasebookMapper::new(vec![Phrase {
        language: Language::En,
        text: String::from("Player 1 is alive."),
        vocabulary: vocabulary(),
        outcome: MapOutcome::Mapped {
            proposition: alive("p1"),
        },
    }]);
    assert!(matches!(
        mapper.map(&request("  player 1   is ALIVE ")),
        Ok(MapOutcome::Mapped { .. })
    ));
    assert!(matches!(
        mapper.map(&request("Player 2 is alive.")),
        Ok(MapOutcome::Unsupported { .. })
    ));
    let mut other_table = request("Player 1 is alive.");
    other_table.vocabulary.players.pop();
    assert!(matches!(
        mapper.map(&other_table),
        Ok(MapOutcome::Unsupported { .. })
    ));
    assert_eq!(normalise("3号玩家是恶魔。"), "3号玩家是恶魔");
}
